//! HTTP 取回抽象（T14）：`SourceEngine` 默认使用 [`xy_net::HttpClient`]；
//! CLI 离线回放/测试可注入自定义实现，不改变各链路语义。

use xy_domain::XyError;
use xy_net::{HttpClient, HttpRequest, HttpResponse};

/// 同步 HTTP 取回接口（实现必须线程安全，供多源并发搜索共享）。
pub trait HttpFetcher: Send + Sync {
    fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError>;
}

impl HttpFetcher for HttpClient {
    fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError> {
        HttpClient::fetch(self, req)
    }
}
