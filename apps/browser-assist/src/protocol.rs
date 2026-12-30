//! Sidecar stdin/stdout JSON 协议（XY-ARCH-013 §2）：跨平台纯逻辑，可在 Linux 单测。

use serde::{Deserialize, Serialize};

pub const MAX_INPUT_BYTES: usize = 64 * 1024;
pub const MAX_URL_LEN: usize = 2048;
pub const MAX_WAIT_MS: u64 = 30_000;
/// 给父进程 2 MiB stdout 上限预留 JSON 包装/转义空间。
pub const MAX_BODY_BYTES: usize = 1_200_000;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SidecarInput {
    pub url: String,
    #[serde(default)]
    pub wait_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SidecarOutput {
    pub final_url: String,
    pub body: String,
    pub cookies: Vec<(String, String)>,
    /// WebView 实际 User-Agent；旧版组件不返回时为空，父进程回退默认 UA。
    #[serde(default)]
    pub user_agent: String,
}

/// 校验并规范化输入：仅 http(s)、URL ≤2048、wait_ms 钳制到 [500, 30000]。
pub fn parse_input(bytes: &[u8]) -> Result<SidecarInput, String> {
    if bytes.is_empty() || bytes.len() > MAX_INPUT_BYTES {
        return Err("invalid_input_size".into());
    }
    let mut input: SidecarInput =
        serde_json::from_slice(bytes).map_err(|_| "invalid_input_json".to_string())?;
    input.url = input.url.trim().to_string();
    if input.url.is_empty() || input.url.len() > MAX_URL_LEN {
        return Err("invalid_url".into());
    }
    if !(input.url.starts_with("http://") || input.url.starts_with("https://")) {
        return Err("unsupported_scheme".into());
    }
    if input.url.contains('\r')
        || input.url.contains('\n')
        || input.url.chars().any(char::is_control)
    {
        return Err("invalid_url".into());
    }
    input.wait_ms = input.wait_ms.clamp(500, MAX_WAIT_MS);
    Ok(input)
}

/// 截断正文到 UTF-8 字符边界，保证 stdout 不超过父进程 2 MiB 上限。
pub fn truncate_body(body: &str) -> String {
    if body.len() <= MAX_BODY_BYTES {
        return body.to_string();
    }
    let mut end = MAX_BODY_BYTES;
    while !body.is_char_boundary(end) {
        end -= 1;
    }
    body[..end].to_string()
}

/// 过滤含 CR/LF/`;`/`=` 的 Cookie 名/值，避免协议注入与 Cookie 注入。
pub fn sanitize_cookies(cookies: Vec<(String, String)>) -> Vec<(String, String)> {
    cookies
        .into_iter()
        .filter(|(name, value)| {
            !name.is_empty()
                && !name.contains(['\r', '\n', ';', '='])
                && !value.contains(['\r', '\n', ';'])
        })
        .collect()
}

pub fn encode_output(
    final_url: &str,
    body: &str,
    cookies: Vec<(String, String)>,
    user_agent: &str,
) -> String {
    let output = SidecarOutput {
        final_url: final_url.to_string(),
        body: truncate_body(body),
        cookies: sanitize_cookies(cookies),
        user_agent: user_agent.to_string(),
    };
    serde_json::to_string(&output).unwrap_or_else(|_| "{}".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_validation_and_clamp() {
        let ok = parse_input(br#"{"url":" https://example.test/a ","wait_ms":0}"#).unwrap();
        assert_eq!(ok.url, "https://example.test/a");
        assert_eq!(ok.wait_ms, 500);
        assert!(parse_input(br#"{"url":"file:///etc/passwd"}"#).is_err());
        assert!(parse_input(br#"{"url":"https://a.test/\r\nX: y"}"#).is_err());
        assert!(parse_input(b"").is_err());
        let max = parse_input(br#"{"url":"http://a.test/","wait_ms":999999}"#).unwrap();
        assert_eq!(max.wait_ms, MAX_WAIT_MS);
    }

    #[test]
    fn body_truncates_on_utf8_boundary_and_cookies_filtered() {
        let body = "你".repeat(MAX_BODY_BYTES);
        let out = truncate_body(&body);
        assert!(out.len() <= MAX_BODY_BYTES);
        assert!(body.starts_with(&out));
        let cookies = sanitize_cookies(vec![
            ("sid".into(), "1".into()),
            ("bad\r\n".into(), "x".into()),
            ("k".into(), "v; Path=/".into()),
        ]);
        assert_eq!(cookies, vec![("sid".to_string(), "1".to_string())]);
        let json = encode_output("https://example.test/", "ok", cookies, "TestUA/1.0");
        let parsed: SidecarOutput = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.final_url, "https://example.test/");
        assert_eq!(parsed.body, "ok");
    }
}
