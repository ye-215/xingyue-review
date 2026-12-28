//! 共享全局代理策略（XY-PLAN-023 Wave 4 / CHAIN-04）。
//! 所有生产 NetClient 共用同一 `ProxyHandle`；设置保存后下一请求立即生效，旧客户端缓存随代次清空。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::error::NetError;
use crate::request::NetConfig;

use xy_reader_model::{normalize_http_proxy_url, NetworkSettings, ProxyMode};

/// 生效代理策略：System 沿 reqwest 系统/环境代理；Direct 显式禁用；Manual 仅无凭据 http(s)。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProxyPolicy {
    #[default]
    System,
    Direct,
    Manual(String),
}

impl ProxyPolicy {
    /// 从已校验的网络设置生成策略；手动地址非法时安全回落 System（不直连、不泄露原文）。
    pub fn from_settings(settings: &NetworkSettings) -> Self {
        match settings.proxy_mode {
            ProxyMode::System => Self::System,
            ProxyMode::Direct => Self::Direct,
            ProxyMode::Manual => settings
                .manual_proxy_url
                .as_deref()
                .and_then(|raw| normalize_http_proxy_url(raw).ok())
                .map(Self::Manual)
                .unwrap_or(Self::System),
        }
    }

    /// 诊断用模式名，不包含代理 URL 或凭据。
    pub fn mode_label(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Direct => "direct",
            Self::Manual(_) => "manual",
        }
    }
}

struct HandleInner {
    policy: RwLock<ProxyPolicy>,
    generation: AtomicU64,
}

/// 线程安全共享代理句柄；`set` 递增代次，使所有 NetClient 的代理客户端缓存失效。
#[derive(Clone)]
pub struct ProxyHandle(Arc<HandleInner>);

impl Default for ProxyHandle {
    fn default() -> Self {
        Self::new(ProxyPolicy::System)
    }
}

impl ProxyHandle {
    pub fn new(policy: ProxyPolicy) -> Self {
        Self(Arc::new(HandleInner {
            policy: RwLock::new(sanitize_policy(policy)),
            generation: AtomicU64::new(1),
        }))
    }

    pub fn snapshot(&self) -> ProxyPolicy {
        self.0
            .policy
            .read()
            .map(|guard| guard.clone())
            .unwrap_or(ProxyPolicy::System)
    }

    pub fn set(&self, policy: ProxyPolicy) {
        if let Ok(mut guard) = self.0.policy.write() {
            *guard = sanitize_policy(policy);
            self.0.generation.fetch_add(1, Ordering::AcqRel);
        }
    }

    pub fn generation(&self) -> u64 {
        self.0.generation.load(Ordering::Acquire)
    }
}

impl std::fmt::Debug for ProxyHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyHandle")
            .field("mode", &self.snapshot().mode_label())
            .field("generation", &self.generation())
            .finish()
    }
}

/// 手动策略只接受规范化 http(s) 地址；非法/socks 回落 System，避免 reqwest 错误泄露原串。
fn sanitize_policy(policy: ProxyPolicy) -> ProxyPolicy {
    match policy {
        ProxyPolicy::Manual(raw) => normalize_http_proxy_url(&raw)
            .map(ProxyPolicy::Manual)
            .unwrap_or(ProxyPolicy::System),
        other => other,
    }
}

/// 构建请求客户端时的代理应用方式（System 保持 reqwest 默认系统代理）。
pub(crate) enum ProxyBuild<'a> {
    System,
    Direct,
    Manual(&'a str),
}

/// 统一的 reqwest Client 构建入口，供 NetClient 默认/代理缓存客户端复用。
pub(crate) fn build_client(
    config: &NetConfig,
    proxy: ProxyBuild<'_>,
) -> Result<reqwest::Client, NetError> {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .pool_max_idle_per_host(config.max_idle_per_host)
        .pool_idle_timeout(Duration::from_secs(30))
        .tcp_nodelay(true)
        .gzip(true)
        .brotli(true)
        .deflate(true);
    if config.connect_timeout_ms > 0 {
        builder = builder.connect_timeout(Duration::from_millis(config.connect_timeout_ms));
    }
    if config.http2_prior_knowledge {
        builder = builder.http2_prior_knowledge();
    }
    match proxy {
        ProxyBuild::System => {}
        ProxyBuild::Direct => {
            builder = builder.no_proxy();
        }
        ProxyBuild::Manual(proxy_url) => {
            let p = reqwest::Proxy::all(proxy_url)
                .map_err(|e| NetError::proxy(format!("proxy_config: {e}")))?;
            builder = builder.no_proxy().proxy(p);
        }
    }
    config
        .tls
        .apply(builder)
        .build()
        .map_err(|e| NetError::network(format!("http_client_init: {e}")))
}
