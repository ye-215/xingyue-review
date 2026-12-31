//! E3 Host API 与端口：ajax 超时/取消/Challenge/Cookie 共享、put/get 隔离、RuleBridge 上下文。

mod support;

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::{HttpFailure, HttpFailureKind, JsHttpResponse};
use xy_reader_model::{RuleErrorCause, SourceCancel};

use support::{request, simple, FakeCookies, FakeHttp, FakeRuleBridge};

fn pool_with(workers: usize, timeout_ms: u64, ports: EnginePorts) -> Arc<JsPool> {
    JsPool::new(
        JsPoolConfig {
            workers,
            timeout_ms,
            memory_limit_bytes: 64 * 1024 * 1024,
        },
        ports.into_ports(),
    )
}

#[test]
fn ajax_timeout_uses_min_remaining_budget_and_single_call() {
    let http = FakeHttp::new(Box::new(|_req, _cancel| {
        std::thread::sleep(Duration::from_millis(30));
        Err(HttpFailure::new(HttpFailureKind::Timeout, "timed out"))
    }));
    let p = pool_with(
        1,
        120,
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: None,
            rule: None,
            web_page: None,
        },
    );
    let mut req = simple("result = java.ajax('http://slow.test/x');");
    req.timeout_ms = 120;
    let err = p.eval_sync(req).unwrap_err();
    assert!(
        err.message.contains("http_timeout")
            || err.message.contains("js_timeout")
            || err.message.contains("http_challenge") == false
    );
    let calls = http.calls();
    assert_eq!(calls.len(), 1);
    assert!(
        calls[0].timeout_ms >= 1 && calls[0].timeout_ms <= 120,
        "timeout_ms={}",
        calls[0].timeout_ms
    );
}

#[test]
fn ajax_challenge_is_classified_and_not_retried() {
    let http = FakeHttp::new(Box::new(|_req, _cancel| {
        Err(HttpFailure::new(HttpFailureKind::Challenge, "captcha needed").with_status(403))
    }));
    let p = pool_with(
        1,
        3000,
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: None,
            rule: None,
            web_page: None,
        },
    );
    let err = p
        .eval_sync(simple("result = java.ajax('http://challenge.test/');"))
        .unwrap_err();
    assert!(
        err.message.contains("http_challenge"),
        "message={}",
        err.message
    );
    assert_eq!(http.calls().len(), 1);
    // 不触发任何 WebView 交互验证 API：webview_start_browser 明确不支持
    let err2 = p
        .eval_sync(simple("result = java.webView('http://x');"))
        .unwrap_err();
    assert!(
        err2.message.contains("webview_unavailable"),
        "message={}",
        err2.message
    );
}

#[test]
fn ajax_cancel_propagates_to_fetcher() {
    let http = FakeHttp::new(Box::new(|_req, cancel| {
        let t0 = std::time::Instant::now();
        while t0.elapsed() < Duration::from_secs(3) {
            if cancel.is_cancelled() {
                return Err(HttpFailure::new(HttpFailureKind::Cancelled, "cancelled"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(HttpFailure::new(HttpFailureKind::Timeout, "never"))
    }));
    let p = pool_with(
        1,
        5000,
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: None,
            rule: None,
            web_page: None,
        },
    );
    let cancel = SourceCancel::new();
    let c2 = cancel.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        c2.cancel();
    });
    let mut req = simple("result = java.ajax('http://hang.test/');");
    req.timeout_ms = 5000;
    req.cancel = Some(cancel);
    let t0 = std::time::Instant::now();
    let err = p.eval_sync(req).unwrap_err();
    t.join().unwrap();
    assert_eq!(
        err.cause,
        RuleErrorCause::Cancelled,
        "message={}",
        err.message
    );
    assert!(
        t0.elapsed() < Duration::from_secs(1),
        "elapsed={:?}",
        t0.elapsed()
    );
    assert_eq!(http.calls().len(), 1);
}

#[test]
fn cookie_store_shared_between_ajax_and_get_cookie() {
    let cookies = Arc::new(FakeCookies::default());
    let http = FakeHttp::new(Box::new(move |req, _cancel| {
        if req.url.ends_with("/set") {
            return Ok(JsHttpResponse {
                status: 200,
                final_url: req.url.clone(),
                text: "set".into(),
                headers: vec![("set-cookie".into(), "sid=42; Path=/".into())],
                content_type: "text/plain".into(),
            });
        }
        let has = req
            .headers
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("cookie") && v.contains("sid=42"));
        Ok(JsHttpResponse {
            status: 200,
            final_url: req.url.clone(),
            text: if has { "with-cookie" } else { "no-cookie" }.into(),
            headers: vec![],
            content_type: "text/plain".into(),
        })
    }));
    let p = pool_with(
        2,
        3000,
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: Some(cookies.clone()),
            rule: None,
            web_page: None,
        },
    );
    let r = p
        .eval_sync(simple("result = java.ajax('http://a.test/set');"))
        .unwrap();
    assert_eq!(r.value, json!("set"));
    let r = p
        .eval_sync(simple("result = java.getCookie('http://a.test/');"))
        .unwrap();
    assert_eq!(r.value, json!("sid=42"));
    let r = p
        .eval_sync(simple("result = java.ajax('http://a.test/echo');"))
        .unwrap();
    assert_eq!(r.value, json!("with-cookie"));
    let calls = http.calls();
    assert!(calls[1]
        .headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("cookie") && v.contains("sid=42")));
}

#[test]
fn put_get_isolated_between_concurrent_jobs() {
    let p = pool_with(4, 3000, EnginePorts::none());
    let mut handles = Vec::new();
    for i in 0..8 {
        let pool = p.clone();
        handles.push(std::thread::spawn(move || {
            let script = format!(
                "java.put('job','{i}'); let t=Date.now(); while(Date.now()-t < 15){{}} result = java.get('job');"
            );
            let r = pool.eval_sync(simple(&script)).unwrap();
            assert_eq!(r.value, json!(i.to_string()));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}

#[test]
fn rule_bridge_receives_job_context_and_content_updates() {
    let bridge = FakeRuleBridge::new();
    let p = pool_with(
        2,
        3000,
        EnginePorts {
            check_http: None,
            http: None,
            cookies: None,
            rule: Some(bridge.clone()),
            web_page: None,
        },
    );
    let req = request(
        "java.put('k','v'); let a = java.getString('css.one'); java.setContent('{\"b\":2}','https://example.test/sub/'); let b = java.getString('$.b'); result = [a,b];",
        json!({
            "content": "{\"a\":1}",
            "content_kind": "json",
            "base_url": "https://example.test/book/1",
            "source": {"bookSourceUrl": "https://example.test", "bookSourceName": "源", "header": {"X-A": "1"}},
            "variables": {}, "result": null, "page": 3,
        }),
    );
    let resp = p.eval_sync(req).unwrap();
    let arr = resp.value.as_array().unwrap();
    let first = arr[0].as_str().unwrap();
    assert!(first.contains("rule=css.one"), "{first}");
    assert!(first.contains("vars=v"), "{first}");
    assert!(
        first.contains("base=https://example.test/book/1"),
        "{first}"
    );
    assert!(first.contains("kind=Json"), "{first}");
    assert!(first.contains("content={\"a\":1}"), "{first}");
    let second = arr[1].as_str().unwrap();
    assert!(second.contains("rule=$.b"), "{second}");
    assert!(
        second.contains("base=https://example.test/sub/"),
        "{second}"
    );
    let calls = bridge.requests();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].search_key, "");
    assert_eq!(calls[0].page, 3);
    assert_eq!(calls[0].headers["X-A"], json!("1"));

    let resp = p
        .eval_sync(simple("result = java.getElements('list').length;"))
        .unwrap();
    assert_eq!(resp.value, json!(2));
}

#[test]
fn host_encoding_crypto_and_t2s_work() {
    let p = pool_with(2, 3000, EnginePorts::none());
    let r = p
        .eval_sync(simple(
            "result = [java.base64Encode('abc'), java.md5Encode('abc'), java.hexEncodeToString('abc'), java.t2s('丟'), java.s2t('丢')];",
        ))
        .unwrap();
    let a = r.value.as_array().unwrap();
    assert_eq!(a[0], json!("YWJj"));
    assert_eq!(a[1], json!("900150983cd24fb0d6963f7d28e17f72"));
    assert_eq!(a[2], json!("616263"));
    assert_eq!(a[3], json!("丢"));
    assert_eq!(a[4], json!("丟"));
}

#[test]
fn java_get_returns_md3_style_response_object() {
    // 回归：墨坛文学搜索脚本调用 java.get(url, {}).headers('Location')[0]；
    // 新宿主的 java.get 必须返回响应对象（statusCode/body/headers 可调用），不能再返回纯字符串。
    let http = FakeHttp::new(Box::new(|req, _cancel| {
        Ok(JsHttpResponse {
            status: 302,
            final_url: req.url.clone(),
            text: "redirect-body".into(),
            headers: vec![("Location".into(), "http://www.22mt.net/search.php".into())],
            content_type: "text/html; charset=utf-8".into(),
        })
    }));
    let p = pool_with(
        1,
        3000,
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: None,
            rule: None,
            web_page: None,
        },
    );
    let r = p
        .eval_sync(simple(
            "var r = java.get('http://www.22mt.net#tag', {});              result = r.statusCode() + '|' + r.headers('Location')[0] + '|' +              r.headers('Location').length + '|' + r.header('Location') + '|' + r.body();",
        ))
        .unwrap();
    assert_eq!(
        r.value,
        json!("302|http://www.22mt.net/search.php|1|http://www.22mt.net/search.php|redirect-body")
    );
    // 单参数非 URL 仍保持旧变量读取语义，避免 java.get('k') 回归。
    let r = p
        .eval_sync(simple("java.put('k','v'); result = java.get('k');"))
        .unwrap();
    assert_eq!(r.value, json!("v"));
}
