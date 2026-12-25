use serde_json::json;
use xy_domain::*;

#[test]
fn error_rule_snippet_truncated_and_roundtrips() {
    let body = "汉".repeat(3000);
    let err = XyError::rule(
        SourcePhase::Content,
        "ruleContent.content",
        "##广告##",
        "empty result",
        &body,
    );
    match &err {
        XyError::Rule {
            response_snippet, ..
        } => {
            assert_eq!(response_snippet.chars().count(), RESPONSE_SNIPPET_LIMIT);
        }
        _ => panic!("expected rule error"),
    }
    let s = err.to_diagnostic_json();
    let back: XyError = serde_json::from_str(&s).unwrap();
    assert_eq!(back, err);
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    assert_eq!(v["kind"], json!("rule"));
    assert_eq!(v["stage"], json!("content"));
}

#[test]
fn error_network_and_cancelled_serialize() {
    let e = XyError::network("https://example.com", Some(503), "busy", true);
    let back: XyError = serde_json::from_str(&e.to_diagnostic_json()).unwrap();
    assert_eq!(back, e);
    let c = XyError::Cancelled;
    assert!(c.is_cancelled());
    assert_eq!(serde_json::to_value(&c).unwrap()["kind"], "cancelled");
}

#[test]
fn anchor_clamp_and_length() {
    assert_eq!(char_len("星阅ab"), 4);
    assert_eq!(Anchor::new(2, 99).clamp(10), Anchor::new(2, 10));
    assert_eq!(Anchor::new(2, 3).clamp(10), Anchor::new(2, 3));
}

#[test]
fn excerpt_recovery_within_window() {
    let text = "第一章 开始。星阅是一款兼容 Legado 生态的阅读软件，用于测试。第二章 结束。";
    let excerpt = "兼容 Legado 生态";
    let hint = 15;
    let found = recover_offset(text, excerpt, hint, EXCERPT_RECOVERY_WINDOW).unwrap();
    let chars: Vec<char> = text.chars().collect();
    let got: String = chars[found..found + excerpt.chars().count()]
        .iter()
        .collect();
    assert_eq!(got, excerpt);
    // 超出窗口不命中
    assert_eq!(recover_offset(text, excerpt, 0, 0), None);
    assert_eq!(recover_offset(text, "不存在", 0, 200), None);
    assert_eq!(recover_offset(text, "", 0, 200), None);
}

#[test]
fn bookmark_gets_uuid_and_anchor() {
    let a = Anchor::new(1, 42);
    let bm = Bookmark::new(7, &a, "摘录", 1000);
    assert_eq!(bm.id.len(), 36);
    assert_eq!(bm.chapter_idx, 1);
    assert_eq!(bm.char_offset, 42);
    assert_eq!(bm.updated_at, 1000);
}

#[test]
fn cancel_registry_and_token() {
    let reg = CancelRegistry::default();
    let t1 = reg.register(1);
    let t2 = reg.register(2);
    assert!(!t1.is_cancelled());
    assert!(reg.cancel(1));
    assert!(t1.is_cancelled());
    assert!(!t2.is_cancelled());
    reg.finish(2);
    assert!(!reg.cancel(2));
    assert!(!reg.cancel(999));

    // 子令牌：父取消传导给子，子取消不反向影响父
    let parent = CancelToken::new();
    let child = parent.child();
    let sibling = parent.child();
    child.cancel();
    assert!(child.is_cancelled());
    assert!(!parent.is_cancelled());
    assert!(!sibling.is_cancelled());
    parent.cancel();
    assert!(sibling.is_cancelled());
}

#[test]
fn commands_and_events_serde_roundtrip() {
    let cmds = vec![
        Command::ImportSources {
            request_id: 1,
            json: "[]".into(),
        },
        Command::Search {
            request_id: 2,
            source_keys: vec!["a".into()],
            keyword: "诛仙".into(),
            page: 1,
        },
        Command::LoadDetail {
            request_id: 3,
            source_key: "a".into(),
            book_url: "u".into(),
        },
        Command::LoadToc {
            request_id: 4,
            source_key: "a".into(),
            book_url: "u".into(),
        },
        Command::LoadContent {
            request_id: 5,
            source_key: "a".into(),
            book_url: "u".into(),
            chapter_idx: 0,
        },
        Command::OpenLocalBook {
            request_id: 6,
            path: "/tmp/a.txt".into(),
        },
        Command::SaveProgress {
            request_id: 7,
            book_id: 1,
            anchor: Anchor::new(3, 9),
        },
        Command::Cancel { request_id: 8 },
    ];
    for c in cmds {
        let s = serde_json::to_string(&c).unwrap();
        let back: Command = serde_json::from_str(&s).unwrap();
        assert_eq!(back.request_id(), c.request_id());
        assert_eq!(
            serde_json::to_value(&back).unwrap(),
            serde_json::to_value(&c).unwrap()
        );
    }
    let ev = Event::Error {
        request_id: 9,
        phase: Some(SourcePhase::Search),
        error: XyError::Parse {
            message: "bad".into(),
        },
    };
    assert_eq!(ev.request_id(), 9);
    let back: Event = serde_json::from_str(&serde_json::to_string(&ev).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_value(&back).unwrap(),
        serde_json::to_value(&ev).unwrap()
    );
}

#[test]
fn book_source_defaults_and_raw_json() {
    let src = BookSource {
        url: "https://x".into(),
        name: "测试源".into(),
        raw_json: "{\"unknown\":1}".into(),
        ..Default::default()
    };
    assert!(src.enabled);
    assert_eq!(src.source_type, 0);
    let s = serde_json::to_string(&src).unwrap();
    let back: BookSource = serde_json::from_str(&s).unwrap();
    assert_eq!(back, src);
}
