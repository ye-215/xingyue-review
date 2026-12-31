//! 字体下载/导入后台任务（从 `fonts.rs` 拆出，经下载协调线程池执行，不创建每请求临时线程）。

use std::fs;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::composition::builtin_license_text;
use crate::composition::downloads::DownloadGate;
use crate::composition::{pick_font_file, BuiltinFontSpec, RegistryFontProvider};
use xy_reader_model::SourceCancel;
use xy_reader_net::{
    MemoryCookieStore, NetClient, NetConfig, NetHttpFetcher, NetRequest, ProxyHandle,
};

use super::fonts::{send_event, FontEvent};

/// 单文件导入上限（与平台 `MAX_IMPORT_FONT_BYTES` 一致；读文件前先按元数据拦截）。
const MAX_IMPORT_FONT_BYTES: u64 = 50 * 1024 * 1024;
const MAX_FONT_FETCH_BYTES: usize = 64 * 1024 * 1024;
const FONT_FETCH_TIMEOUT_MS: u64 = 60_000;

struct FontTransport {
    fetcher: NetHttpFetcher,
}

impl FontTransport {
    fn new(proxy: ProxyHandle) -> Result<Self, String> {
        let config = NetConfig {
            max_bytes: MAX_FONT_FETCH_BYTES,
            default_timeout_ms: FONT_FETCH_TIMEOUT_MS,
            ..NetConfig::default()
        };
        let client = NetClient::new_with_proxy(config, Arc::new(MemoryCookieStore::new()), proxy)
            .map_err(|error| format!("初始化字体下载网络客户端失败：{error}"))?;
        let fetcher = NetHttpFetcher::new(client)
            .map_err(|error| format!("初始化字体下载线程失败：{error}"))?;
        Ok(Self { fetcher })
    }

    fn fetch(&self, url: &str, gate: &Arc<DownloadGate>) -> Result<Vec<u8>, String> {
        let _permit = gate
            .acquire(
                &crate::composition::downloads::host_key(url),
                &SourceCancel::new(),
            )
            .ok_or_else(|| "下载许可不可用".to_string())?;
        let mut request = NetRequest::get(url)
            .with_timeout_ms(FONT_FETCH_TIMEOUT_MS)
            .with_cookie_jar(false);
        request.max_bytes = MAX_FONT_FETCH_BYTES;
        let response = self
            .fetcher
            .fetch_net(&request, &SourceCancel::new())
            .map_err(|error| error.to_string())?;
        if !response.is_success() {
            return Err(format!("HTTP {}", response.status));
        }
        if response.truncated {
            return Err("响应超出字体下载大小上限".into());
        }
        Ok(response.raw_bytes)
    }
}

pub(crate) fn download_font_worker(
    provider: Arc<RegistryFontProvider>,
    spec: BuiltinFontSpec,
    id: String,
    tx: Sender<FontEvent>,
    proxy: ProxyHandle,
    gate: Arc<DownloadGate>,
) {
    send_event(
        &tx,
        FontEvent::Progress {
            id: id.clone(),
            done: 0,
            total: spec.size_bytes,
        },
    );
    let result = fetch_and_install_builtin(&provider, &spec, &tx, proxy, &gate);
    match result {
        Ok(()) => {
            send_event(&tx, FontEvent::Downloaded { id });
        }
        Err(message) => {
            if let Err(error) = provider.record_failure(&id, message.clone()) {
                crate::log_warn!("记录字体下载失败状态失败：{error}");
            }
            send_event(&tx, FontEvent::DownloadFailed { id, message });
        }
    }
}

pub(crate) fn fetch_and_install_builtin(
    provider: &RegistryFontProvider,
    spec: &BuiltinFontSpec,
    tx: &Sender<FontEvent>,
    proxy: ProxyHandle,
    gate: &Arc<DownloadGate>,
) -> Result<(), String> {
    let transport = FontTransport::new(proxy)?;
    let mut urls = vec![spec.download_url.clone()];
    urls.extend(spec.mirrors.iter().cloned());
    let mut font_bytes = None;
    let mut last_error = String::new();
    for (index, url) in urls.iter().enumerate() {
        match transport.fetch(url, gate) {
            Ok(bytes) => {
                font_bytes = Some(bytes);
                break;
            }
            Err(error) => {
                // 技术细节只写日志，UI 仅展示中文安全原因（XY-ARCH-011）。
                crate::log_warn!(
                    "字体 {} 第 {} 个下载源失败：{error}",
                    spec.logical_id,
                    index + 1
                );
                last_error = format!("第 {} 个下载源：{error}", index + 1);
            }
        }
    }
    let font_bytes = font_bytes.ok_or_else(|| {
        if last_error.is_empty() {
            "字体下载失败：下载地址为空".to_string()
        } else {
            format!("字体下载失败：网络连接失败或下载源不可用，请检查网络后重试（{last_error}）")
        }
    })?;
    send_event(
        tx,
        FontEvent::Progress {
            id: spec.logical_id.clone(),
            done: font_bytes.len() as u64,
            total: spec.size_bytes,
        },
    );
    // 许可证在线抓取失败不阻断安装：使用内置 OFL 文本兜底（XY-PLAN-022 WIN-010）。
    let license_text = match transport.fetch(&spec.license_url, gate) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            crate::log_warn!(
                "字体 {} 在线许可证获取失败，使用内置许可证文本：{error}",
                spec.logical_id
            );
            builtin_license_text().to_string()
        }
    };
    provider.install_builtin(&spec.logical_id, font_bytes, license_text)
}

pub(crate) fn import_font_worker(provider: Arc<RegistryFontProvider>, tx: Sender<FontEvent>) {
    let path = match pick_font_file() {
        Ok(Some(path)) => path,
        Ok(None) => return,
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
            return;
        }
    };
    match import_font_path(&provider, &path) {
        Ok(logical_id) => {
            send_event(&tx, FontEvent::Imported { id: logical_id });
        }
        Err(error) => {
            send_event(
                &tx,
                FontEvent::Failed {
                    message: format!("导入字体失败：{error}"),
                },
            );
        }
    }
}

fn import_font_path(provider: &RegistryFontProvider, path: &Path) -> Result<String, String> {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "无效的字体文件名".to_string())?;
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default();
    if ext != "ttf" && ext != "otf" {
        return Err("仅支持 .ttf / .otf 字体文件".into());
    }
    let metadata = fs::metadata(path).map_err(|error| format!("读取字体文件信息失败：{error}"))?;
    if metadata.len() > MAX_IMPORT_FONT_BYTES {
        return Err("字体文件超过 50 MB 上限".into());
    }
    let bytes = fs::read(path).map_err(|error| format!("读取字体文件失败：{error}"))?;
    provider
        .import_font(filename, &bytes)
        .map(|imported| imported.logical_id)
}
