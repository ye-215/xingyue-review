//! E3 过渡：进程内 Cookie 存储（与 `xy-reader-js` 的 `CookieStore` 端口实现互通）。
//! 仅内存、按主机名保存 `name=value`；E4 由 `xy-reader-net` 的 Cookie 实现替换/接管。

use std::collections::HashMap;
use std::sync::Mutex;

use xy_reader_model::ports::CookieStore;

#[derive(Default)]
pub struct SharedCookieStore {
    by_host: Mutex<HashMap<String, Vec<(String, String)>>>,
}

impl SharedCookieStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn host_of(url: &str) -> String {
        url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
            .unwrap_or_default()
    }

    fn domain_matches(host: &str, domain: &str) -> bool {
        let d = domain.trim_start_matches('.').to_lowercase();
        !d.is_empty() && (host == d || host.ends_with(&format!(".{d}")))
    }
}

impl CookieStore for SharedCookieStore {
    fn cookie_for(&self, url: &str) -> String {
        let host = Self::host_of(url);
        if host.is_empty() {
            return String::new();
        }
        let map = self.by_host.lock().unwrap_or_else(|e| e.into_inner());
        let mut parts = Vec::new();
        for (domain, pairs) in map.iter() {
            if Self::domain_matches(&host, domain) {
                for (k, v) in pairs {
                    parts.push(format!("{k}={v}"));
                }
            }
        }
        parts.join("; ")
    }

    fn set_cookie(&self, url: &str, value: &str) {
        let host = Self::host_of(url);
        if host.is_empty() {
            return;
        }
        let first = value.split(';').next().unwrap_or("").trim();
        let Some((name, val)) = first.split_once('=') else {
            return;
        };
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let low = value.to_lowercase();
        let expired = low.contains("max-age=0") || low.contains("max-age=-");
        let domain = value
            .split(';')
            .find_map(|p| {
                p.trim()
                    .strip_prefix("Domain=")
                    .or_else(|| p.trim().strip_prefix("domain="))
            })
            .map(|d| d.trim().to_lowercase())
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| host.clone());
        let mut map = self.by_host.lock().unwrap_or_else(|e| e.into_inner());
        if expired {
            for (d, v) in map.iter_mut() {
                if Self::domain_matches(&host, d) || Self::domain_matches(d, &domain) {
                    v.retain(|(k, _)| k != name);
                }
            }
            return;
        }
        let entry = map.entry(domain).or_default();
        entry.retain(|(k, _)| k != name);
        entry.push((name.to_string(), val.trim().to_string()));
    }

    fn remove_cookie(&self, url: &str) {
        let host = Self::host_of(url);
        if host.is_empty() {
            return;
        }
        let mut map = self.by_host.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|domain, _| !Self::domain_matches(&host, domain) && host != *domain);
    }
}
