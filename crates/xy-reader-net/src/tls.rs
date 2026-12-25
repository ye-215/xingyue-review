//! TLS 配置（1.0 仅 rustls；不引入 wreq/L1 指纹档、WebView、外部 solver）。
//! 默认严格校验证书；书源兼容模式可显式开启 `accept_invalid_certs`（对齐旧 `xy-net::HttpClient::permissive`）。

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TlsConfig {
    pub accept_invalid_certs: bool,
}

impl TlsConfig {
    pub fn strict() -> Self {
        Self {
            accept_invalid_certs: false,
        }
    }

    /// 旧书源抓取兼容模式（permissive）：接受自签/过期证书；不用于登录或敏感接口。
    pub fn source_compat() -> Self {
        Self {
            accept_invalid_certs: true,
        }
    }

    pub(crate) fn apply(&self, builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
        if self.accept_invalid_certs {
            builder.danger_accept_invalid_certs(true)
        } else {
            builder
        }
    }
}
