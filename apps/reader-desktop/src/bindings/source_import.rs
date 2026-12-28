//! 书源导入输入解析与文件选择回调（XY-PLAN-022 WIN-007）。
use crate::composition::{pick_text_file, read_text_limited, MAX_TEXT_FILE_BYTES};
use crate::*;

/// WIN-007：解析书源导入输入（粘贴 JSON / 本地文件路径 / http(s) 地址）。
/// 本地文件只读取文本；网络抓取使用既有 NetHttpFetcher（15s、10 MiB、仅 http(s)）。
pub(super) fn resolve_import_input(raw: &str) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("请先选择文件、粘贴书源 JSON 或输入网络地址".into());
    }
    if text.starts_with("http://") || text.starts_with("https://") {
        return fetch_import_text(text);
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
        return read_text_limited(std::path::Path::new(&path_text), MAX_TEXT_FILE_BYTES);
    }
    Ok(raw.to_string())
}

fn fetch_import_text(url: &str) -> Result<String, String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("仅支持 http(s) 网络地址".into());
    }
    let config = xy_reader_net::NetConfig {
        max_bytes: MAX_TEXT_FILE_BYTES as usize,
        default_timeout_ms: 15_000,
        ..xy_reader_net::NetConfig::default()
    };
    let (client, _) = xy_reader_net::NetClient::new_with_cookies(config)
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

pub(super) fn install_pick_import_file_callback(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let state = state.clone();
    let ui_weak = window.as_weak();
    window
        .global::<crate::SearchUi>()
        .on_pick_import_file(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            match pick_text_file() {
                Ok(Some(path)) => match read_text_limited(&path, MAX_TEXT_FILE_BYTES) {
                    Ok(text) => {
                        window.set_import_json(text.into());
                        state.borrow_mut().host.sources_mut().clear_error();
                        window.set_source_error("".into());
                    }
                    Err(message) => window.set_source_error(message.into()),
                },
                Ok(None) => {}
                Err(message) => window.set_source_error(message.into()),
            }
        });
}
