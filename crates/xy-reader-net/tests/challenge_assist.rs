//! XY-PLAN-023 Wave 5D：挑战求解器注入后用返回 Cookie 重放一次，且只重放一次。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use xy_reader_model::ports::{ChallengePage, ChallengePageSolver, ChallengeSolveError};
use xy_reader_model::SourceCancel;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, NetErrorKind, NetRequest};

struct CookieSolver {
    calls: Arc<AtomicUsize>,
    fail: bool,
}

impl ChallengePageSolver for CookieSolver {
    fn solve(
        &self,
        url: &str,
        _wait_ms: u64,
        _cancel: &SourceCancel,
    ) -> Result<ChallengePage, ChallengeSolveError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail {
            return Err(ChallengeSolveError::Unsupported("missing".into()));
        }
        Ok(ChallengePage {
            final_url: url.to_string(),
            body: "<html>solved</html>".into(),
            cookies: vec![("cf_clearance".into(), "token123".into())],
            user_agent: "TestWebView/1.0".into(),
        })
    }
}

fn serve(requests: Arc<AtomicUsize>, always_challenge: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let text = String::from_utf8_lossy(&buf[..n]).to_string();
            requests.fetch_add(1, Ordering::SeqCst);
            let has_cookie = text
                .to_ascii_lowercase()
                .contains("cookie: cf_clearance=token123");
            let resp = if always_challenge || !has_cookie {
                "HTTP/1.1 403 Forbidden\r\nContent-Length: 5\r\nConnection: close\r\n\r\nblocked"
                    .to_string()
            } else {
                let body = "ok-body";
                format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
            };
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    format!("http://{addr}/")
}

fn request(url: &str) -> NetRequest {
    let mut req = NetRequest::get(url);
    req.enabled_cookie_jar = true;
    req
}

fn client(solver: Arc<dyn ChallengePageSolver>) -> NetClient {
    let client = NetClient::new(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
    )
    .unwrap();
    client.with_challenge_solver(solver)
}

#[tokio::test]
async fn solver_cookie_is_replayed_once_and_succeeds() {
    let hits = Arc::new(AtomicUsize::new(0));
    let url = serve(hits.clone(), false);
    let calls = Arc::new(AtomicUsize::new(0));
    let solver = Arc::new(CookieSolver {
        calls: calls.clone(),
        fail: false,
    });
    let client = client(solver);
    let resp = client
        .fetch(&request(&url), &SourceCancel::new())
        .await
        .unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text, "ok-body");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(hits.load(Ordering::SeqCst), 2, "原请求被挑战 + 仅重放一次");
}

#[tokio::test]
async fn still_challenged_replays_only_once_and_keeps_challenge() {
    let hits = Arc::new(AtomicUsize::new(0));
    let url = serve(hits.clone(), true);
    let calls = Arc::new(AtomicUsize::new(0));
    let solver = Arc::new(CookieSolver {
        calls: calls.clone(),
        fail: false,
    });
    let client = client(solver);
    let err = client
        .fetch(&request(&url), &SourceCancel::new())
        .await
        .unwrap_err();
    assert!(matches!(err.kind, NetErrorKind::Challenge(_)));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(hits.load(Ordering::SeqCst), 2, "不循环求解/重放");
}

#[tokio::test]
async fn unsupported_solver_keeps_original_challenge_without_replay() {
    let hits = Arc::new(AtomicUsize::new(0));
    let url = serve(hits.clone(), false);
    let calls = Arc::new(AtomicUsize::new(0));
    let solver = Arc::new(CookieSolver {
        calls: calls.clone(),
        fail: true,
    });
    let client = client(solver);
    let err = client
        .fetch(&request(&url), &SourceCancel::new())
        .await
        .unwrap_err();
    assert!(matches!(err.kind, NetErrorKind::Challenge(_)));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "求解失败不重放");
}
