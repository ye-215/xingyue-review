//! 书源导入输入读取与网络抓取（XY-ARCH-007 ARCH-BINDER-001 / XY-PLAN-037）。
//! 文件选择后的文本读取与 http(s) 抓取都在此完成，Binder 只接收安全结果/错误文案。

use std::path::Path;
use std::sync::Arc;

use crate::composition::{pick_text_file, read_text_limited, MAX_TEXT_FILE_BYTES};

/// 解析书源导入输入：本地文件只读取文本；网络抓取走 15s/10MiB/http(s) 并注入共享代理。
pub(crate) fn resolve_import_input_with_proxy(
    raw: &str,
    proxy: &xy_reader_net::ProxyHandle,
) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("请先选择文件、粘贴书源 JSON 或输入网络地址".into());
    }
    if text.starts_with("http://") || text.starts_with("https://") {
        return fetch_import_text(text, proxy);
    }
    let path_text = if let Some(rest) = text.strip_prefix("file://") {
        // 兼容 file:///C:/... 与 file:///path；解码失败时按原路径处理。
        let decoded = url::Url::parse(text)
            .ok()
            .and_then(|url| url.to_file_path().ok())
            .map(|path| path.to_string_lossy().into_owned());
        decoded.unwrap_or_else(|| rest.to_string())
    } else {
        text.to_string()
    };
    let looks_path = path_text.starts_with('/')
        || path_text.starts_with("\\\\")
        || (path_text.len() >= 3
            && path_text.as_bytes()[1] == b':'
            && path_text.as_bytes()[2] == b'\\');
    if looks_path {
        return read_text_limited(Path::new(&path_text), MAX_TEXT_FILE_BYTES);
    }
    Ok(raw.to_string())
}

fn fetch_import_text(url: &str, proxy: &xy_reader_net::ProxyHandle) -> Result<String, String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("仅支持 http(s) 网络地址".into());
    }
    let config = xy_reader_net::NetConfig {
        max_bytes: MAX_TEXT_FILE_BYTES as usize,
        default_timeout_ms: 15_000,
        ..xy_reader_net::NetConfig::default()
    };
    let client = xy_reader_net::NetClient::new_with_proxy(
        config,
        Arc::new(xy_reader_net::MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|_| "初始化书源网络请求失败".to_string())?;
    let fetcher = xy_reader_net::NetHttpFetcher::new(client)
        .map_err(|_| "初始化书源网络请求失败".to_string())?;
    let mut request = xy_reader_net::NetRequest::get(url)
        .with_timeout_ms(15_000)
        .with_cookie_jar(false);
    request.max_bytes = MAX_TEXT_FILE_BYTES as usize;
    let response = fetcher
        .fetch_net(&request, &xy_reader_model::SourceCancel::new())
        .map_err(|_| "网络请求失败或超时，请检查地址与网络后重试".to_string())?;
    if !response.is_success() {
        return Err(format!("下载书源失败：HTTP {}", response.status));
    }
    if response.truncated {
        return Err("书源内容超过 10 MB 上限".into());
    }
    Ok(String::from_utf8_lossy(&response.raw_bytes).into_owned())
}

/// 弹出书源文件选择器并读取文本；返回文件名与文本，取消返回空文件名。
pub(crate) fn pick_source_file_for_import() -> Result<(String, String), String> {
    match pick_text_file() {
        Ok(Some(path)) => {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "已选择文件".into());
            match read_text_limited(&path, MAX_TEXT_FILE_BYTES) {
                Ok(text) => Ok((name, text)),
                Err(message) => Err(message),
            }
        }
        Ok(None) => Ok((String::new(), String::new())),
        Err(message) => Err(message),
    }
}
