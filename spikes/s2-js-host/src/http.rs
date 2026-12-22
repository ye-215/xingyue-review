use encoding_rs::{Encoding, GB18030};
use std::io::Read;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

#[derive(Debug)]
struct NoVerify(Arc<rustls::crypto::CryptoProvider>);

impl rustls::client::danger::ServerCertVerifier for NoVerify {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

/// 书源站点常见自签/过期/域名不匹配证书；S2 harness 以“尽量能抓取”为原则跳过证书校验。
pub fn permissive_tls() -> Arc<rustls::ClientConfig> {
    static CFG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CFG.get_or_init(|| {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("tls versions")
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(NoVerify(provider)))
            .with_no_client_auth();
        Arc::new(cfg)
    })
    .clone()
}

pub const DEFAULT_UA: &str = "Mozilla/5.0 (Linux; Android 12; Pixel 6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";
const MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub final_url: String,
    pub text: String,
    pub bytes: usize,
    pub charset: String,
    pub content_type: String,
    pub headers: Vec<(String, String)>,
}

pub struct FetchSpec<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub body: Option<&'a [u8]>,
    pub charset_hint: Option<&'a str>,
    pub timeout_secs: u64,
}

fn charset_from_content_type(ct: &str) -> Option<String> {
    let low = ct.to_lowercase();
    let idx = low.find("charset=")?;
    let rest = &ct[idx + 8..];
    let end = rest.find(|c| c == ';' || c == ' ').unwrap_or(rest.len());
    Some(rest[..end].trim_matches(|c| c == '"' || c == '\'').to_string())
}

fn charset_from_meta(bytes: &[u8]) -> Option<String> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_lowercase();
    let idx = head.find("charset=")?;
    let rest = &head[idx + 8..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(rest[..end].trim_matches(|c| c == '"' || c == '\'').to_string())
    }
}

fn encoding_for(label: &str) -> Option<&'static Encoding> {
    let l = label.trim().to_lowercase();
    if l.is_empty() {
        return None;
    }
    if l == "gbk" || l == "gb2312" || l == "gb18030" || l == "x-gbk" {
        return Some(GB18030);
    }
    Encoding::for_label(l.as_bytes())
}

fn decode_bytes(bytes: &[u8], declared: Option<&str>, hint: Option<&str>) -> (String, String) {
    // 优先显式声明（响应头 > meta > 请求 hint）
    let declared_label = declared.map(|s| s.to_string()).or_else(|| hint.map(|s| s.to_string()));
    if let Some(ref lab) = declared_label {
        if let Some(enc) = encoding_for(lab) {
            let (cow, _, _) = enc.decode(bytes);
            return (cow.into_owned(), enc.name().to_lowercase());
        }
    }
    // UTF-8 严格校验
    if let Ok(s) = std::str::from_utf8(bytes) {
        return (s.to_string(), "utf-8".to_string());
    }
    // 非法 UTF-8：回退 GB18030（中文站点常见）
    let (cow, _, _) = GB18030.decode(bytes);
    (cow.into_owned(), "gb18030".to_string())
}

pub fn fetch(spec: &FetchSpec) -> Result<HttpResponse, String> {
    let mut last_err = String::new();
    let max_attempts: usize = std::env::var("S2_HTTP_ATTEMPTS").ok().and_then(|v| v.parse().ok()).filter(|n| *n >= 1 && *n <= 5).unwrap_or(3);
    for attempt in 0..max_attempts {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(spec.timeout_secs))
            .redirects(5)
            .tls_config(permissive_tls())
            .user_agent(DEFAULT_UA)
            .build();
        let mut req = agent.request(spec.method, spec.url);
        let mut has_ua = false;
        let mut has_accept = false;
        for (k, v) in spec.headers {
            let kl = k.to_lowercase();
            if kl == "user-agent" {
                has_ua = true;
            }
            if kl == "accept" {
                has_accept = true;
            }
            req = req.set(k, v);
        }
        if !has_accept {
            req = req.set("Accept", "*/*");
        }
        if !has_ua {
            req = req.set("User-Agent", DEFAULT_UA);
        }
        let resp = match spec.body {
            Some(b) => req.send_bytes(b),
            None => req.call(),
        };
        match resp {
            Ok(r) => {
                let st = r.status();
                return read_response(r, st, spec.charset_hint);
            }
            Err(ureq::Error::Status(code, r)) => {
                // 503（上游连接失败/瞬断）重试；其它非 2xx 直接读取响应体交给上层判定
                if code == 503 && attempt + 1 < max_attempts {
                    last_err = format!("http_status_503");
                    std::thread::sleep(Duration::from_millis(400));
                    continue;
                }
                return read_response(r, code, spec.charset_hint);
            }
            Err(e) => {
                last_err = format!("http_error: {e}");
                if attempt + 1 < max_attempts {
                    std::thread::sleep(Duration::from_millis(350));
                    continue;
                }
            }
        }
    }
    Err(last_err)
}

fn read_response(resp: ureq::Response, status: u16, hint: Option<&str>) -> Result<HttpResponse, String> {
    let final_url = resp.get_url().to_string();
    let content_type = resp.header("content-type").unwrap_or("").to_string();
    let headers: Vec<(String, String)> = resp
        .headers_names()
        .into_iter()
        .filter_map(|k| resp.header(&k).map(|v| (k.clone(), v.to_string())))
        .collect();
    let mut buf: Vec<u8> = Vec::new();
    let mut reader = resp.into_reader().take(MAX_BYTES as u64);
    reader
        .read_to_end(&mut buf)
        .map_err(|e| format!("read_error: {e}"))?;
    let header_cs = charset_from_content_type(&content_type);
    let meta_cs = charset_from_meta(&buf);
    let (text, charset) = decode_bytes(&buf, header_cs.as_deref().or(meta_cs.as_deref()), hint);
    Ok(HttpResponse {
        status,
        final_url,
        text,
        bytes: buf.len(),
        charset,
        content_type,
        headers,
    })
}

pub fn resolve_url(base: &str, href: &str) -> String {
    let h = href.trim();
    if h.starts_with("http://") || h.starts_with("https://") {
        return h.to_string();
    }
    if let Ok(b) = url::Url::parse(base) {
        if let Ok(j) = b.join(h) {
            return j.to_string();
        }
    }
    h.to_string()
}