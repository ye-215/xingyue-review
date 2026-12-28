//! 网络代理设置（XY-PLAN-023 Wave 4 / CHAIN-04）：独立持久化于 `app_settings["network.settings"]`。
//! 支持无账号密码的 http/https 与 socks5/socks5h 手动代理（Wave 5C）。

use serde::{Deserialize, Serialize};

use crate::ReadingError;

pub const NETWORK_SETTINGS_VERSION: u32 = 1;
const MAX_PROXY_URL_LEN: usize = 2048;

fn default_version() -> u32 {
    NETWORK_SETTINGS_VERSION
}

/// 代理模式：默认跟随系统；`Direct` 显式禁用代理；`Manual` 使用规范化的 http(s)/socks5(h) 地址。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    #[default]
    System,
    Direct,
    Manual,
}

impl ProxyMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "跟随系统",
            Self::Direct => "直连",
            Self::Manual => "手动代理",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkSettings {
    pub version: u32,
    pub proxy_mode: ProxyMode,
    pub manual_proxy_url: Option<String>,
    /// Wave 5D：可选浏览器验证组件开关（默认关闭；仅影响挑战/显式 WebView 能力，不影响代理）。
    #[serde(default)]
    pub browser_assist_enabled: bool,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            version: default_version(),
            proxy_mode: ProxyMode::System,
            manual_proxy_url: None,
            browser_assist_enabled: false,
        }
    }
}

impl NetworkSettings {
    /// 校验并规范化：Manual 必须为无凭据、带显式端口的 http/https/socks5/socks5h 地址；
    /// System/Direct 清理遗留 URL，不把旧值带入新配置。
    pub fn validated(self) -> Result<Self, ReadingError> {
        if self.version != NETWORK_SETTINGS_VERSION {
            return Err(ReadingError::InvalidInput(format!(
                "不支持的网络设置版本：{}",
                self.version
            )));
        }
        let manual_proxy_url = match self.proxy_mode {
            ProxyMode::System | ProxyMode::Direct => None,
            ProxyMode::Manual => {
                let raw = self
                    .manual_proxy_url
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| {
                        ReadingError::InvalidInput(
                            "手动代理地址不能为空，请输入如 http://127.0.0.1:7890".into(),
                        )
                    })?;
                Some(normalize_http_proxy_url(raw)?)
            }
        };
        Ok(Self {
            version: NETWORK_SETTINGS_VERSION,
            proxy_mode: self.proxy_mode,
            manual_proxy_url,
            browser_assist_enabled: self.browser_assist_enabled,
        })
    }

    pub fn from_json(raw: &str) -> Result<Self, ReadingError> {
        let parsed = serde_json::from_str::<Self>(raw)
            .map_err(|error| ReadingError::InvalidInput(format!("网络设置 JSON 无效：{error}")))?;
        parsed.validated()
    }

    pub fn to_json(&self) -> Result<String, ReadingError> {
        let validated = self.clone().validated()?;
        serde_json::to_string(&validated)
            .map_err(|error| ReadingError::Storage(format!("序列化网络设置失败：{error}")))
    }

    /// 当前生效摘要：手动模式只显示 scheme://host:port（设置本身已拒绝 userinfo）。
    pub fn summary_text(&self) -> String {
        match self.proxy_mode {
            ProxyMode::System => "当前：跟随系统代理".to_string(),
            ProxyMode::Direct => "当前：直连（不使用代理）".to_string(),
            ProxyMode::Manual => format!(
                "当前：手动代理 {}",
                self.manual_proxy_url.as_deref().unwrap_or("—")
            ),
        }
    }
}

/// 校验并规范化手动代理或 URL options 代理：仅 http/https、必须显式端口、
/// 禁止 userinfo/路径/查询/片段；不引入 url crate，保持 model 依赖面不变。
/// 规范化手动代理地址（http/https/socks5/socks5h）；`normalize_http_proxy_url` 保留兼容别名。
pub fn normalize_proxy_url(raw: &str) -> Result<String, ReadingError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(ReadingError::InvalidInput("代理地址不能为空".into()));
    }
    if text.len() > MAX_PROXY_URL_LEN {
        return Err(ReadingError::InvalidInput(
            "代理地址过长（上限 2048 字符）".into(),
        ));
    }
    if text.chars().any(char::is_whitespace) {
        return Err(ReadingError::InvalidInput(
            "代理地址不能包含空白字符".into(),
        ));
    }
    let Some((scheme_raw, rest)) = text.split_once("://") else {
        return Err(ReadingError::InvalidInput(
            "代理地址格式应为 http://主机:端口、https://主机:端口、socks5://主机:端口 或 socks5h://主机:端口".into(),
        ));
    };
    let scheme = scheme_raw.to_ascii_lowercase();
    if !matches!(scheme.as_str(), "http" | "https" | "socks5" | "socks5h") {
        return Err(ReadingError::InvalidInput(
            "仅支持 http://、https://、socks5:// 或 socks5h:// 代理地址".into(),
        ));
    }
    if rest.contains('@') {
        return Err(ReadingError::InvalidInput(
            "代理地址暂不支持账号或密码".into(),
        ));
    }
    if rest.contains('/') || rest.contains('?') || rest.contains('#') {
        return Err(ReadingError::InvalidInput(
            "代理地址不能包含路径、查询或片段".into(),
        ));
    }
    let (host, port_text) = if let Some(after_bracket) = rest.strip_prefix('[') {
        let Some((host, tail)) = after_bracket.split_once(']') else {
            return Err(ReadingError::InvalidInput(
                "代理地址的 IPv6 主机格式无效".into(),
            ));
        };
        let Some(port) = tail.strip_prefix(':') else {
            return Err(ReadingError::InvalidInput(
                "代理地址必须包含端口，例如 http://127.0.0.1:7890".into(),
            ));
        };
        (host, port)
    } else {
        let Some((host, port)) = rest.rsplit_once(':') else {
            return Err(ReadingError::InvalidInput(
                "代理地址必须包含端口，例如 http://127.0.0.1:7890".into(),
            ));
        };
        if host.contains(':') {
            return Err(ReadingError::InvalidInput(
                "IPv6 代理主机需使用方括号，例如 http://[::1]:7890".into(),
            ));
        }
        (host, port)
    };
    if host.is_empty()
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
    {
        return Err(ReadingError::InvalidInput("代理地址的主机名无效".into()));
    }
    if port_text.is_empty() || !port_text.chars().all(|c| c.is_ascii_digit()) {
        return Err(ReadingError::InvalidInput(
            "代理端口必须为 1–65535 的数字".into(),
        ));
    }
    let port: u16 = port_text
        .parse()
        .ok()
        .filter(|port| *port > 0)
        .ok_or_else(|| ReadingError::InvalidInput("代理端口必须为 1–65535 的数字".into()))?;
    let host = if host.contains(':') {
        format!("[{}]", host.to_ascii_lowercase())
    } else {
        host.to_ascii_lowercase()
    };
    Ok(format!("{scheme}://{host}:{port}"))
}

/// 兼容旧调用点：现在遵循统一代理规则（含 socks5/socks5h）。
pub fn normalize_http_proxy_url(raw: &str) -> Result<String, ReadingError> {
    normalize_proxy_url(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_roundtrip() {
        let defaults = NetworkSettings::default();
        assert_eq!(defaults.version, 1);
        assert_eq!(defaults.proxy_mode, ProxyMode::System);
        assert!(defaults.manual_proxy_url.is_none());
        let manual = NetworkSettings {
            version: 1,
            proxy_mode: ProxyMode::Manual,
            manual_proxy_url: Some("HTTP://127.0.0.1:7890".into()),
            ..NetworkSettings::default()
        };
        let normalized = manual.validated().unwrap();
        assert_eq!(
            normalized.manual_proxy_url.as_deref(),
            Some("http://127.0.0.1:7890")
        );
        let json = normalized.to_json().unwrap();
        assert_eq!(NetworkSettings::from_json(&json).unwrap(), normalized);
    }

    #[test]
    fn rejects_invalid_proxy_urls_without_leaking_credentials() {
        let socks = NetworkSettings {
            proxy_mode: ProxyMode::Manual,
            manual_proxy_url: Some("SOCKS5://127.0.0.1:1080".into()),
            ..NetworkSettings::default()
        }
        .validated()
        .unwrap();
        assert_eq!(
            socks.manual_proxy_url.as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
        for raw in [
            "socks4://127.0.0.1:1080",
            "http://127.0.0.1",
            "http://user:secret@127.0.0.1:7890",
            "http://127.0.0.1:7890/path",
            "http://127.0.0.1:7890?x=1",
            "http://127.0.0.1:0",
            "http://127.0.0.1:70000",
            "not a proxy",
        ] {
            let settings = NetworkSettings {
                proxy_mode: ProxyMode::Manual,
                manual_proxy_url: Some(raw.into()),
                ..NetworkSettings::default()
            };
            let error = settings.validated().expect_err(raw).to_string();
            assert!(!error.contains("secret"), "{error}");
        }
    }

    #[test]
    fn system_and_direct_clear_stale_url_and_reject_unknown_version() {
        let direct = NetworkSettings {
            proxy_mode: ProxyMode::Direct,
            manual_proxy_url: Some("http://127.0.0.1:7890".into()),
            ..NetworkSettings::default()
        }
        .validated()
        .unwrap();
        assert!(direct.manual_proxy_url.is_none());
        let bad = NetworkSettings {
            version: 2,
            ..NetworkSettings::default()
        };
        assert!(matches!(
            bad.validated(),
            Err(ReadingError::InvalidInput(_))
        ));
        assert!(NetworkSettings::from_json(r#"{"proxy_mode":"manual"}"#).is_err());
    }
}
