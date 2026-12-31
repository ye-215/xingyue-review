use serde_json::json;
use xy_reader_net::{
    backoff_delay_ms, parse_retry_option, ConcurrentRate, NetConfig, NetRequest, RetryPolicy,
    UrlOptionsInput,
};

#[test]
fn concurrent_rate_parses_ratio_interval_empty_and_invalid() {
    assert_eq!(
        ConcurrentRate::parse("3/1000"),
        Some(ConcurrentRate::Ratio {
            concurrency: 3,
            interval_ms: 1000
        })
    );
    assert_eq!(
        ConcurrentRate::parse(" 2/500 "),
        Some(ConcurrentRate::Ratio {
            concurrency: 2,
            interval_ms: 500
        })
    );
    assert_eq!(
        ConcurrentRate::parse("500"),
        Some(ConcurrentRate::Interval { interval_ms: 500 })
    );
    assert_eq!(ConcurrentRate::parse(""), None);
    assert_eq!(ConcurrentRate::parse("   "), None);
    assert_eq!(ConcurrentRate::parse("0/1000"), None);
    assert_eq!(ConcurrentRate::parse("3/0"), None);
    assert_eq!(ConcurrentRate::parse("3/1/2"), None);
    assert_eq!(ConcurrentRate::parse("-1"), None);
    assert_eq!(ConcurrentRate::parse("abc"), None);
    let ratio = ConcurrentRate::parse("3/1000").unwrap();
    assert_eq!(ratio.concurrency(), 3);
    assert_eq!(ratio.interval_ms(), 1000);
    let interval = ConcurrentRate::parse("500").unwrap();
    assert_eq!(interval.concurrency(), 1);
    assert_eq!(interval.interval_ms(), 500);
}

#[test]
fn retry_option_parses_numbers_bool_and_rejects_invalid() {
    assert_eq!(parse_retry_option(&json!(0)), Ok(1));
    assert_eq!(parse_retry_option(&json!(2)), Ok(3));
    assert_eq!(parse_retry_option(&json!(9)), Ok(5));
    assert_eq!(parse_retry_option(&json!(true)), Ok(2));
    assert_eq!(parse_retry_option(&json!(false)), Ok(1));
    assert!(parse_retry_option(&json!(-1)).is_err());
    assert!(parse_retry_option(&json!("3")).is_err());
    assert!(parse_retry_option(&json!({})).is_err());
}

#[test]
fn backoff_uses_retry_after_then_exponential_cap() {
    let policy = RetryPolicy {
        max_attempts: 3,
        base_delay_ms: 350,
        max_delay_ms: 5_000,
    };
    assert_eq!(backoff_delay_ms(&policy, 0, None), 350);
    assert_eq!(backoff_delay_ms(&policy, 1, None), 700);
    assert_eq!(backoff_delay_ms(&policy, 10, None), 5_000);
    assert_eq!(backoff_delay_ms(&policy, 0, Some(1_200)), 1_200);
    assert_eq!(backoff_delay_ms(&policy, 0, Some(99_999)), 5_000);
}

#[test]
fn url_options_mapping_updates_charset_method_headers_body_and_retry() {
    let mut req = NetRequest::get("https://e.test/list");
    req = req.with_header("x-dup", "old");
    let issues = req.apply_url_options(&UrlOptionsInput {
        charset: Some("gbk".into()),
        method: Some("post".into()),
        headers: vec![
            ("X-Dup".into(), "new".into()),
            ("X-Extra".into(), "1".into()),
        ],
        body: Some("a=1&b=2".into()),
        retry: Some(json!(2)),
        proxy: None,
        req_type: None,
        web_view: false,
    });
    assert!(issues.is_empty(), "issues={issues:?}");
    assert_eq!(req.charset_hint.as_deref(), Some("gbk"));
    assert_eq!(req.method, "POST");
    assert_eq!(req.body.as_deref(), Some(&b"a=1&b=2"[..]));
    assert_eq!(req.headers.len(), 2);
    assert!(req.headers.iter().any(|(k, v)| k == "X-Dup" && v == "new"));
    assert!(!req.headers.iter().any(|(_, v)| v == "old"));
    assert_eq!(req.options.retry.expect("retry").max_attempts, 3);

    let mut invalid = NetRequest::get("https://e.test/");
    let issues = invalid.apply_url_options(&UrlOptionsInput {
        method: Some("TRACE".into()),
        retry: Some(json!("bad")),
        ..UrlOptionsInput::default()
    });
    assert_eq!(issues.len(), 2, "issues={issues:?}");
    assert_eq!(invalid.method, "GET");
    assert!(issues.iter().any(|i| i.option == "method"));
    assert!(issues.iter().any(|i| i.option == "retry"));

    let mut parsed_bool = NetRequest::get("https://e.test/");
    parsed_bool.apply_url_options(&UrlOptionsInput {
        retry: Some(json!(true)),
        ..UrlOptionsInput::default()
    });
    assert_eq!(parsed_bool.options.retry.expect("retry").max_attempts, 2);
}

#[test]
fn url_options_proxy_accepts_http_and_reports_type_webview() {
    let mut req = NetRequest::get("https://e.test/");
    let issues = req.apply_url_options(&UrlOptionsInput {
        proxy: Some("http://127.0.0.1:7890".into()),
        req_type: Some("json".into()),
        web_view: true,
        ..UrlOptionsInput::default()
    });
    assert_eq!(issues.len(), 2, "issues={issues:?}");
    assert_eq!(req.options.proxy.as_deref(), Some("http://127.0.0.1:7890"));
    assert!(issues.iter().all(|i| i.option != "proxy"));
    let req_type = issues.iter().find(|i| i.option == "type").expect("type");
    assert_eq!(req_type.value, "json");
    assert!(
        req_type.reason.contains("unsupported"),
        "{}",
        req_type.reason
    );
    let web_view = issues
        .iter()
        .find(|i| i.option == "webView")
        .expect("webView");
    assert_eq!(web_view.value, "true");
    assert!(
        web_view.reason.contains("WebPageFetcher"),
        "{}",
        web_view.reason
    );
    assert_eq!(req.method, "GET");

    let mut socks = NetRequest::get("https://e.test/");
    let issues = socks.apply_url_options(&UrlOptionsInput {
        proxy: Some("socks5://127.0.0.1:1080".into()),
        ..UrlOptionsInput::default()
    });
    assert!(
        issues.iter().all(|i| i.option != "proxy"),
        "issues={issues:?}"
    );
    assert_eq!(
        socks.options.proxy.as_deref(),
        Some("socks5://127.0.0.1:1080")
    );

    let mut socks4 = NetRequest::get("https://e.test/");
    let issues = socks4.apply_url_options(&UrlOptionsInput {
        proxy: Some("socks4://127.0.0.1:1080".into()),
        ..UrlOptionsInput::default()
    });
    let proxy = issues.iter().find(|i| i.option == "proxy").expect("proxy");
    assert!(proxy.reason.contains("socks4"), "{}", proxy.reason);
    assert_eq!(socks4.options.proxy, None);

    let mut invalid = NetRequest::get("https://e.test/");
    let issues = invalid.apply_url_options(&UrlOptionsInput {
        proxy: Some("not a proxy".into()),
        ..UrlOptionsInput::default()
    });
    assert_eq!(issues.len(), 1);
    assert!(
        issues[0].reason.contains("invalid proxy"),
        "{}",
        issues[0].reason
    );
    assert_eq!(invalid.options.proxy, None);
}

#[test]
fn default_config_is_strict_and_source_compat_relaxes_tls_only() {
    assert!(!NetConfig::default().tls.accept_invalid_certs);
    assert!(NetConfig::source_compat().tls.accept_invalid_certs);
    assert_eq!(NetConfig::default().max_redirects, 5);
    assert_eq!(NetConfig::default().connect_timeout_ms, 10_000);
    assert_eq!(NetConfig::source_compat().connect_timeout_ms, 10_000);
    assert_eq!(NetConfig::default().max_attempts, 3);
    let get_policy = NetConfig::default().retry_policy("GET");
    assert_eq!(get_policy.max_attempts, 3);
    let post_policy = NetConfig::default().retry_policy("POST");
    assert_eq!(post_policy.max_attempts, 1);
}
