//! XY-ADR-0021 `java.webView*`/`startBrowser*` 经 `EnginePorts.web_page` 执行；缺失端口/后置 API 显式失败。

mod support;

use std::sync::{Arc, Mutex};

use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::{WebPageError, WebPageFetcher, WebPageRequest, WebPageResponse};
use xy_reader_model::SourceCancel;

use support::simple;

struct FakePage {
    requests: Mutex<Vec<WebPageRequest>>,
}

impl WebPageFetcher for FakePage {
    fn fetch_page(
        &self,
        request: &WebPageRequest,
        cancel: &SourceCancel,
    ) -> Result<WebPageResponse, WebPageError> {
        if cancel.is_cancelled() {
            return Err(WebPageError::Cancelled);
        }
        self.requests.lock().unwrap().push(request.clone());
        let body = format!("<html><body>page:{}</body></html>", request.url);
        let script_result = (!request.script.trim().is_empty())
            .then(|| format!("script:{}", request.script.trim()));
        Ok(WebPageResponse {
            final_url: format!("{}/final", request.url),
            body,
            script_result,
            cookies: vec![],
            user_agent: "TestUA".into(),
        })
    }
}

fn pool(page: Option<Arc<dyn WebPageFetcher>>) -> Arc<JsPool> {
    JsPool::new(
        JsPoolConfig {
            workers: 1,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
        },
        EnginePorts {
            check_http: None,
            http: None,
            cookies: None,
            rule: None,
            web_page: page,
        }
        .into_ports(),
    )
}

#[test]
fn webview_apis_use_page_port_with_legado_and_compat_args() {
    let page = Arc::new(FakePage {
        requests: Mutex::new(Vec::new()),
    });
    let p = pool(Some(page.clone()));

    let r = p
        .eval_sync(simple("result = java.webView('http://page.test/a');"))
        .unwrap();
    assert_eq!(
        r.value.as_str().unwrap_or(""),
        "<html><body>page:http://page.test/a</body></html>"
    );

    let r = p
        .eval_sync(simple(
            "result = java.webView('', 'http://page.test/b', 'document.title');",
        ))
        .unwrap();
    assert_eq!(r.value.as_str().unwrap_or(""), "script:document.title");

    let r = p
        .eval_sync(simple(
            "result = java.webViewGetOverrideUrl('', 'http://page.test/c', '', '');",
        ))
        .unwrap();
    assert_eq!(r.value.as_str().unwrap_or(""), "http://page.test/c/final");

    let r = p
        .eval_sync(simple(
            "result = java.startBrowserAwait('http://page.test/d', '标题');",
        ))
        .unwrap();
    assert_eq!(
        r.value.as_str().unwrap_or(""),
        "<html><body>page:http://page.test/d</body></html>"
    );

    let reqs = page.requests.lock().unwrap();
    assert_eq!(reqs.len(), 4);
    assert_eq!(reqs[1].script, "document.title");
    assert_eq!(reqs[1].url, "http://page.test/b");
    assert_eq!(reqs[3].url, "http://page.test/d");
}

#[test]
fn webview_deferred_apis_and_missing_port_are_explicit() {
    let page = Arc::new(FakePage {
        requests: Mutex::new(Vec::new()),
    });
    let p = pool(Some(page));
    let err = p
        .eval_sync(simple(
            "result = java.getVerificationCode('http://page.test/cap');",
        ))
        .unwrap_err();
    assert!(err.message.contains("unsupported_api"), "{}", err.message);
    let err = p
        .eval_sync(simple(
            "result = java.webViewGetSource('', 'http://page.test/a', '', 'mp4');",
        ))
        .unwrap_err();
    assert!(
        err.message.contains("webview_source_regex_unsupported"),
        "{}",
        err.message
    );

    let no_port = pool(None);
    let err = no_port
        .eval_sync(simple("result = java.webView('http://page.test/a');"))
        .unwrap_err();
    assert!(
        err.message.contains("webview_unavailable"),
        "{}",
        err.message
    );
}
