//! `HttpFetcher` 同步端口适配：内部独立网络线程 + 多线程 tokio Runtime 执行异步 `NetClient::fetch`，
//! 调用线程用 std mpsc 等待（不在 tokio worker 上阻塞、不使用 `block_on`）；异步上下文误调用会显式 `Unsupported`。

use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;

use xy_reader_model::ports::{
    BoxFuture, CookieStore, HttpFailure, HttpFailureKind, HttpFetcher, JsHttpRequest,
    JsHttpResponse,
};
use xy_reader_model::SourceCancel;

use crate::client::NetClient;
use crate::error::NetError;
use crate::request::NetRequest;
use crate::response::NetResponse;
use crate::retry::RetryPolicy;

pub struct NetHttpFetcher {
    client: NetClient,
    handle: tokio::runtime::Handle,
    shutdown: Option<SyncSender<()>>,
    join: Option<JoinHandle<()>>,
}

impl NetHttpFetcher {
    pub fn new(client: NetClient) -> Result<Self, NetError> {
        let (handle_tx, handle_rx) = sync_channel::<Result<tokio::runtime::Handle, String>>(1);
        let (shutdown_tx, shutdown_rx) = sync_channel::<()>(1);
        let join = std::thread::Builder::new()
            .name("xy-reader-net-runtime".into())
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .thread_name("xy-reader-net-io")
                    .build();
                match runtime {
                    Ok(rt) => {
                        let _ = handle_tx.send(Ok(rt.handle().clone()));
                        let _ = shutdown_rx.recv();
                        drop(rt);
                    }
                    Err(err) => {
                        let _ = handle_tx.send(Err(format!("net runtime init: {err}")));
                    }
                }
            })
            .map_err(|e| NetError::network(format!("net runtime thread: {e}")))?;
        let handle = match handle_rx.recv() {
            Ok(Ok(handle)) => handle,
            Ok(Err(message)) => {
                let _ = join.join();
                return Err(NetError::network(message));
            }
            Err(_) => return Err(NetError::network("net runtime thread exited")),
        };
        Ok(Self {
            client,
            handle,
            shutdown: Some(shutdown_tx),
            join: Some(join),
        })
    }

    pub fn cookies(&self) -> Arc<dyn CookieStore> {
        self.client.cookies()
    }

    /// 通用同步执行单次 `NetRequest`（供订阅抓取等需要自定义 max_bytes/重试策略的端口复用）。
    pub fn fetch_net(
        &self,
        request: &NetRequest,
        cancel: &SourceCancel,
    ) -> Result<NetResponse, NetError> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(NetError::unsupported(
                "sync NetHttpFetcher::fetch_net called from tokio worker; use async NetClient::fetch",
            ));
        }
        if cancel.is_cancelled() {
            return Err(NetError::cancelled("cancelled before request"));
        }
        let (tx, rx) = sync_channel::<Result<_, NetError>>(1);
        let client = self.client.clone();
        let request = request.clone();
        let cancel = cancel.clone();
        self.handle.spawn(async move {
            let result = client.fetch(&request, &cancel).await;
            let _ = tx.send(result);
        });
        rx.recv()
            .unwrap_or_else(|_| Err(NetError::cancelled("network runtime closed")))
    }
}

impl Drop for NetHttpFetcher {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        // 关闭信号发出后由网络线程自行退出 runtime；不 join，避免在任意调用线程（含 tokio worker）阻塞。
        self.join.take();
    }
}

fn to_net_request(request: &JsHttpRequest) -> NetRequest {
    let mut net = NetRequest::new(request.method.clone(), request.url.clone());
    net.headers = request.headers.clone();
    net.body = request.body.clone();
    net.timeout_ms = request.timeout_ms;
    net.charset_hint = request.charset_hint.clone();
    net.enabled_cookie_jar = request.enabled_cookie_jar;
    // `HttpFetcher` 端口契约：每个 `java.ajax` 只发一次请求，重试由上层/E5 决定。
    net.options.retry = Some(RetryPolicy::single());
    net
}

impl HttpFetcher for NetHttpFetcher {
    // P6-01 方案 B：异步管线直接 await 此实现，使用独立网络 runtime 的异步任务 + oneshot，不占阻塞线程；
    // 同步 `fetch` 仍保留给 JS `java.ajax`/词典等只能在 OS 线程内同步调用的适配层。
    fn fetch_async<'a>(
        &'a self,
        request: &'a JsHttpRequest,
        cancel: &'a SourceCancel,
    ) -> BoxFuture<'a, Result<JsHttpResponse, HttpFailure>> {
        let client = self.client.clone();
        let handle = self.handle.clone();
        let net_request = to_net_request(request);
        let cancel = cancel.clone();
        Box::pin(async move {
            if cancel.is_cancelled() {
                return Err(HttpFailure::new(
                    HttpFailureKind::Cancelled,
                    "cancelled before request",
                ));
            }
            let (tx, rx) = tokio::sync::oneshot::channel();
            handle.spawn(async move {
                let result = client.fetch(&net_request, &cancel).await;
                let _ = tx.send(result);
            });
            match rx.await {
                Ok(Ok(resp)) => Ok(JsHttpResponse {
                    status: resp.status,
                    final_url: resp.final_url,
                    text: resp.text,
                    headers: resp.headers,
                    content_type: resp.content_type,
                }),
                Ok(Err(err)) => Err(err.into()),
                Err(_) => Err(HttpFailure::new(
                    HttpFailureKind::Cancelled,
                    "network runtime closed",
                )),
            }
        })
    }

    fn fetch(
        &self,
        request: &JsHttpRequest,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, HttpFailure> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(HttpFailure::new(
                HttpFailureKind::Unsupported,
                "sync HttpFetcher::fetch called from tokio worker; use async NetClient::fetch",
            ));
        }
        if cancel.is_cancelled() {
            return Err(HttpFailure::new(
                HttpFailureKind::Cancelled,
                "cancelled before request",
            ));
        }
        let net_request = to_net_request(request);
        let (tx, rx) = sync_channel::<Result<_, NetError>>(1);
        let client = self.client.clone();
        let cancel = cancel.clone();
        self.handle.spawn(async move {
            let result = client.fetch(&net_request, &cancel).await;
            let _ = tx.send(result);
        });
        match rx.recv() {
            Ok(Ok(resp)) => Ok(JsHttpResponse {
                status: resp.status,
                final_url: resp.final_url,
                text: resp.text,
                headers: resp.headers,
                content_type: resp.content_type,
            }),
            Ok(Err(err)) => Err(err.into()),
            Err(_) => Err(HttpFailure::new(
                HttpFailureKind::Cancelled,
                "network runtime closed",
            )),
        }
    }
}
