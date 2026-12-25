//! E5 源引擎失败与调度：取消、失败归一化/健康度、20 源流式合批与超时。

mod harness;

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc;
use xy_reader_model::ports::{HttpFailure, HttpFailureKind, JsHttpResponse};
use xy_reader_model::{BookSource, SourceCancel, SourceErrorKind, SourceFailure};
use xy_reader_source::*;

use harness::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancel_propagates_and_does_not_count_as_health_failure() {
    let mock = MockFetcher::new(|_| {
        std::thread::sleep(Duration::from_millis(250));
        Ok(response(
            r#"<html><body><div class="book"><a href="/book/1"><h3>剑来</h3></a></div></body></html>"#,
        ))
    });
    let engine = engine_with(mock, EngineConfig::default().with_limits(1, 1), None);
    let s = source("甲", "http://mock.local");

    // 1) 调用前已取消：立即 Err(Cancelled)，不启动任务、不记录健康度。
    let pre = SourceCancel::new();
    pre.cancel();
    let err = engine
        .search_batch(&[s.clone()], "剑来", SearchBatchOptions::default(), &pre)
        .await
        .unwrap_err();
    assert_eq!(err.kind, SourceErrorKind::Cancelled);
    assert!(engine.health_all().is_empty());

    // 2) 运行中取消：收集器立即返回 Err(Cancelled)；后台任务返回后只记 cancelled。
    let cancel = SourceCancel::new();
    let engine2 = engine.clone();
    let sources = vec![s.clone()];
    let cancel2 = cancel.clone();
    let handle = tokio::spawn(async move {
        let started = Instant::now();
        let res = engine2
            .search_batch(&sources, "剑来", SearchBatchOptions::default(), &cancel2)
            .await;
        (res, started.elapsed())
    });
    tokio::time::sleep(Duration::from_millis(40)).await;
    cancel.cancel();
    let (res, elapsed) = handle.await.unwrap();
    assert_eq!(res.unwrap_err().kind, SourceErrorKind::Cancelled);
    assert!(
        elapsed < Duration::from_millis(300),
        "cancel response took {:?}",
        elapsed
    );
    tokio::time::sleep(Duration::from_millis(400)).await;
    let snap = engine
        .health_snapshot("http://mock.local")
        .expect("cancelled source entry");
    assert_eq!(snap.cancelled, 1);
    assert_eq!(snap.failures, 0);
    assert_eq!(snap.consecutive_failures, 0);

    // 3) AppScope 应用级取消同样生效。
    let scope_engine = engine_with(
        MockFetcher::new(|_| Ok(response("<html></html>"))),
        EngineConfig::default(),
        None,
    );
    scope_engine.scope().cancel();
    let err = scope_engine
        .search_batch(
            &[s],
            "剑来",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(err.kind, SourceErrorKind::Cancelled);
    assert!(scope_engine.health_all().is_empty());
}

fn status_mock(status: u16) -> Arc<MockFetcher> {
    MockFetcher::new(move |req| {
        Ok(JsHttpResponse {
            status,
            final_url: req.url.clone(),
            text: "SECRET_FAIL_SNIPPET".into(),
            headers: vec![],
            content_type: "text/html".into(),
        })
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failure_normalization_and_health_counting() {
    let s = source("失败源", "http://fail.local");
    let opts = SearchBatchOptions::default();

    // 500 → Network + failures+1；user_message 不泄漏响应摘要。
    let engine = engine_with(status_mock(500), EngineConfig::default(), None);
    let outcome = engine
        .search_batch(&[s.clone()], "x", opts.clone(), &SourceCancel::new())
        .await
        .unwrap();
    assert!(outcome.items.is_empty());
    let failure: &SourceFailure = &outcome.failures[0];
    assert_eq!(failure.kind, SourceErrorKind::Network);
    assert_eq!(failure.stage, "search");
    assert!(failure.user_message().contains("网络连接失败"));
    assert!(!failure.user_message().contains("SECRET_FAIL_SNIPPET"));
    assert!(failure.response_snippet.is_none());
    let snap = engine.health_snapshot("http://fail.local").unwrap();
    assert_eq!(snap.failures, 1);
    assert_eq!(snap.consecutive_failures, 1);
    assert_eq!(snap.challenges, 0);
    assert_eq!(snap.rate_limited, 0);

    // 403 → Challenge 独立计数，不记质量 failure。
    let engine = engine_with(status_mock(403), EngineConfig::default(), None);
    let outcome = engine
        .search_batch(&[s.clone()], "x", opts.clone(), &SourceCancel::new())
        .await
        .unwrap();
    assert_eq!(outcome.failures[0].kind, SourceErrorKind::Challenge);
    let snap = engine.health_snapshot("http://fail.local").unwrap();
    assert_eq!(snap.challenges, 1);
    assert_eq!(snap.failures, 0);

    // 429 → RateLimited 独立计数。
    let engine = engine_with(status_mock(429), EngineConfig::default(), None);
    let outcome = engine
        .search_batch(&[s.clone()], "x", opts.clone(), &SourceCancel::new())
        .await
        .unwrap();
    assert_eq!(outcome.failures[0].kind, SourceErrorKind::RateLimited);
    let snap = engine.health_snapshot("http://fail.local").unwrap();
    assert_eq!(snap.rate_limited, 1);
    assert_eq!(snap.failures, 0);

    // 离线/退后台：不计入失败与挑战。
    for offline in [true, false] {
        let engine = engine_with(status_mock(500), EngineConfig::default(), None);
        if offline {
            engine.scope().set_offline(true);
        } else {
            engine.scope().set_background(true);
        }
        let outcome = engine
            .search_batch(&[s.clone()], "x", opts.clone(), &SourceCancel::new())
            .await
            .unwrap();
        assert_eq!(outcome.failures[0].kind, SourceErrorKind::Network);
        let snap = engine.health_snapshot("http://fail.local").unwrap();
        assert_eq!(snap.failures, 0, "offline={offline}");
        assert_eq!(snap.exempted, 1, "offline={offline}");
    }

    // Transport 层错误归一化：Challenge/RateLimited/Cancelled/Timeout 保留分类。
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.contains("challenge") {
            Err(HttpFailure {
                kind: HttpFailureKind::Challenge,
                message: "cf".into(),
                status: Some(403),
            })
        } else if url.contains("rate") {
            Err(HttpFailure {
                kind: HttpFailureKind::RateLimited,
                message: "429".into(),
                status: Some(429),
            })
        } else if url.contains("cancel") {
            Err(HttpFailure {
                kind: HttpFailureKind::Cancelled,
                message: "c".into(),
                status: None,
            })
        } else {
            Err(HttpFailure {
                kind: HttpFailureKind::Timeout,
                message: "t".into(),
                status: None,
            })
        }
    });
    for (path, kind) in [
        ("challenge", SourceErrorKind::Challenge),
        ("rate", SourceErrorKind::RateLimited),
        ("cancel", SourceErrorKind::Cancelled),
        ("timeout", SourceErrorKind::Timeout),
    ] {
        let engine = engine_with(mock.clone(), EngineConfig::default(), None);
        let mut src = s.clone();
        src.source_url = format!("http://{path}.local");
        src.search_url = format!("http://{path}.local/s?q={{{{key}}}}&page={{{{page}}}}");
        let outcome = engine
            .search_batch(&[src], "x", opts.clone(), &SourceCancel::new())
            .await
            .unwrap();
        assert_eq!(outcome.failures[0].kind, kind, "path={path}");
    }
}

fn many_sources(n: usize, base: &str) -> Vec<BookSource> {
    (0..n)
        .map(|i| {
            let mut src = source(&format!("S{i:02}"), &format!("{base}/s{i}"));
            src.search_url =
                format!("http://mock.local/s{i}/search?q={{{{key}}}}&page={{{{page}}}}");
            src
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn twenty_source_streaming_batches_order_and_dedupe() {
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        let idx: usize = url
            .split("/s")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        // 越靠后的源越快返回，验证最终聚合按输入顺序而非完成顺序。
        std::thread::sleep(Duration::from_millis((19 - idx.min(19)) as u64 * 2));
        let book = if idx == 1 { 0 } else { idx };
        Ok(response(&format!(
            r#"<html><body><div class="book"><a href="/book/{book}"><h3 class="name">书名{idx:02}</h3></a><span class="author">作者{idx:02}</span></div></body></html>"#
        )))
    });
    let config = EngineConfig::default()
        .with_batch(30, 4)
        .with_max_inflight(8)
        .with_limits(2, 8);
    let engine = engine_with(mock, config, None);
    let sources = many_sources(20, "http://mock.local");
    let (tx, mut rx) = mpsc::unbounded_channel::<SearchBatchUpdate>();
    let outcome = engine
        .search_batch_with_updates(
            &sources,
            "剑",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
            Some(tx),
        )
        .await
        .unwrap();
    let mut updates = Vec::new();
    while let Some(u) = rx.recv().await {
        updates.push(u);
    }
    // 20 个唯一书 URL（idx=1 去重到 idx=0 的 /book/0）→ 19 条。
    assert_eq!(outcome.items.len(), 19, "dedupe should collapse /book/0");
    assert_eq!(outcome.failures.len(), 0);
    assert!(
        outcome.batches >= 2,
        "expected multiple batches, got {}",
        outcome.batches
    );
    assert_eq!(updates.len(), outcome.batches);
    assert!(updates.last().unwrap().final_batch);
    assert!(updates.iter().filter(|u| u.final_batch).count() <= 1);
    let streamed: usize = updates.iter().map(|u| u.items.len()).sum();
    assert_eq!(streamed, 19, "streamed items must equal final unique items");
    // 输入顺序：S00 书名00, S01 书名01 (dedup 到同一 book/0 但来源不同 → 仅第一条保留), S02...
    let names: Vec<&str> = outcome.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names[0], "书名00");
    assert_eq!(names[1], "书名02");
    assert_eq!(names[18], "书名19");
    // 健康度：20 源全部成功。
    assert_eq!(engine.health_all().len(), 20);
    assert!(engine
        .health_all()
        .iter()
        .all(|h| h.successes == 1 && h.failures == 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_timeout_maps_timeout_without_blocking_others() {
    let mock = MockFetcher::new(|_| {
        std::thread::sleep(Duration::from_millis(250));
        Ok(response(
            r#"<html><body><div class="book"><a href="/book/1"><h3>迟到的书</h3></a></div></body></html>"#,
        ))
    });
    let engine = engine_with(mock, EngineConfig::default().with_limits(1, 1), None);
    let s = source("慢源", "http://slow.local");
    let started = Instant::now();
    let outcome = engine
        .search_batch(
            &[s],
            "剑来",
            SearchBatchOptions {
                timeout_ms: Some(60),
                ..Default::default()
            },
            &SourceCancel::new(),
        )
        .await
        .unwrap();
    assert!(outcome.items.is_empty());
    let failure = &outcome.failures[0];
    assert_eq!(failure.kind, SourceErrorKind::Timeout);
    assert!(failure.timed_out);
    assert!(outcome.runs[0].timed_out);
    assert!(
        started.elapsed() < Duration::from_millis(220),
        "timeout took {:?}",
        started.elapsed()
    );
    assert!(failure.user_message().contains("请求超时"));
}
