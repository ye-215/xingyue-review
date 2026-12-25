//! 内存 CookieJar（`XY-PLAN-013 §5.3/§5.4`）：仅进程内、线程安全；不落盘、不进日志/备份/诊断。
//! 同时实现 `xy-reader-model::ports::CookieStore`，供 `NetClient`、JS `java.getCookie` 与 WebView 回注（后置）共用。
//! 支持 Domain/host-only、Path、Secure、Max-Age/Expires 与按 URL 删除；按源 `enabledCookieJar` 由请求层开关。

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use xy_reader_model::ports::CookieStore;

#[derive(Debug, Clone, PartialEq, Eq)]
struct CookieEntry {
    name: String,
    value: String,
    domain: String,
    host_only: bool,
    path: String,
    secure: bool,
    expires_at_ms: Option<i64>,
}

#[derive(Default)]
pub struct MemoryCookieStore {
    entries: Mutex<Vec<CookieEntry>>,
}

struct UrlParts {
    host: String,
    path: String,
    secure: bool,
}

impl MemoryCookieStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&self) {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn url_parts(url: &str) -> Option<UrlParts> {
        let u = url::Url::parse(url).ok()?;
        let host = u.host_str()?.to_ascii_lowercase();
        Some(UrlParts {
            host,
            path: if u.path().is_empty() {
                "/".into()
            } else {
                u.path().into()
            },
            secure: u.scheme().eq_ignore_ascii_case("https"),
        })
    }

    fn domain_matches(host: &str, domain: &str) -> bool {
        host == domain || host.ends_with(&format!(".{domain}"))
    }

    fn path_matches(req_path: &str, cookie_path: &str) -> bool {
        if req_path == cookie_path {
            return true;
        }
        if !req_path.starts_with(cookie_path) {
            return false;
        }
        cookie_path.ends_with('/') || req_path.as_bytes().get(cookie_path.len()) == Some(&b'/')
    }

    fn default_path(req_path: &str) -> String {
        if !req_path.starts_with('/') {
            return "/".into();
        }
        match req_path.rfind('/') {
            Some(0) | None => "/".into(),
            Some(pos) => req_path[..pos].to_string(),
        }
    }

    fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    fn applicable(&self, parts: &UrlParts, now: i64) -> Vec<CookieEntry> {
        let _ = now;
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|c| {
                let domain_ok = if c.host_only {
                    c.domain == parts.host
                } else {
                    Self::domain_matches(&parts.host, &c.domain)
                };
                domain_ok && Self::path_matches(&parts.path, &c.path) && (!c.secure || parts.secure)
            })
            .cloned()
            .collect()
    }
}

impl CookieStore for MemoryCookieStore {
    fn cookie_for(&self, url: &str) -> String {
        let Some(parts) = Self::url_parts(url) else {
            return String::new();
        };
        let now = Self::now_ms();
        let mut list: Vec<CookieEntry> = self
            .applicable(&parts, now)
            .into_iter()
            .filter(|c| c.expires_at_ms.map(|t| t > now).unwrap_or(true))
            .collect();
        list.sort_by_key(|c| std::cmp::Reverse(c.path.len()));
        list.iter()
            .map(|c| format!("{}={}", c.name, c.value))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn set_cookie(&self, url: &str, value: &str) {
        let Some(parts) = Self::url_parts(url) else {
            return;
        };
        let first = value.split(';').next().unwrap_or("").trim();
        let Some((raw_name, raw_val)) = first.split_once('=') else {
            return;
        };
        let name = raw_name.trim();
        if name.is_empty() {
            return;
        }
        let val = raw_val.trim();
        let mut domain = parts.host.clone();
        let mut host_only = true;
        let mut path = Self::default_path(&parts.path);
        let mut secure = false;
        let mut expires_at_ms: Option<i64> = None;
        let mut max_age: Option<i64> = None;
        let mut expires_raw: Option<i64> = None;

        for attr in value.split(';').skip(1) {
            let attr = attr.trim();
            let Some((k, v)) = attr.split_once('=') else {
                if attr.eq_ignore_ascii_case("secure") {
                    secure = true;
                }
                continue;
            };
            let k = k.trim().to_ascii_lowercase();
            let v = v.trim();
            match k.as_str() {
                "domain" => {
                    let d = v.trim_start_matches('.').to_ascii_lowercase();
                    if !d.is_empty() && Self::domain_matches(&parts.host, &d) {
                        domain = d;
                        host_only = false;
                    }
                }
                "path" => {
                    if v.starts_with('/') {
                        path = v.to_string();
                    }
                }
                "max-age" => {
                    if let Ok(secs) = v.parse::<i64>() {
                        max_age = Some(secs);
                    }
                }
                "expires" => {
                    if let Ok(t) = httpdate::parse_http_date(v) {
                        if let Ok(d) = t.duration_since(UNIX_EPOCH) {
                            expires_raw = Some(d.as_millis() as i64);
                        }
                    }
                }
                _ => {}
            }
        }
        let now = Self::now_ms();
        if let Some(secs) = max_age {
            if secs <= 0 {
                self.remove_named(&parts.host, name);
                return;
            }
            expires_at_ms = Some(now.saturating_add(secs.saturating_mul(1000)));
        } else if let Some(t) = expires_raw {
            if t <= now {
                self.remove_named(&parts.host, name);
                return;
            }
            expires_at_ms = Some(t);
        }
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|c| !(c.name == name && c.domain == domain && c.path == path));
        entries.push(CookieEntry {
            name: name.to_string(),
            value: val.to_string(),
            domain,
            host_only,
            path,
            secure,
            expires_at_ms,
        });
    }

    fn remove_cookie(&self, url: &str) {
        let Some(parts) = Self::url_parts(url) else {
            return;
        };
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|c| {
            let domain_ok = if c.host_only {
                c.domain == parts.host
            } else {
                Self::domain_matches(&parts.host, &c.domain)
            };
            !domain_ok
        });
    }
}

impl MemoryCookieStore {
    fn remove_named(&self, host: &str, name: &str) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|c| !(c.name == name && Self::domain_matches(host, &c.domain)));
    }
}
