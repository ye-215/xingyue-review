//! 字体下载/导入的 I/O 组合根（XY-ARCH-007 ARCH-BINDER-001 / XY-PLAN-037）。
//! Binder 只保留字体事件、进度和 UI 状态；网络请求、文件读取与字体落盘都在本模块完成。

use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::composition::downloads::DownloadGate;
use crate::composition::{builtin_license_text, BuiltinFontSpec, RegistryFontProvider};
use xy_reader_model::SourceCancel;
use xy_reader_net::{
    MemoryCookieStore, NetClient, NetConfig, NetHttpFetcher, NetRequest, ProxyHandle,
};

/// Binder 只透传的代理句柄别名，避免 Binder 直接引用 `xy_reader_net` 类型名。
pub(crate) type FontProxy = ProxyHandle;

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

/// 下载并安装内置字体；进度通过回调上报，事件发送与失败记录留在 Binder。
pub(crate) fn fetch_and_install_builtin(
    provider: &RegistryFontProvider,
    spec: &BuiltinFontSpec,
    proxy: FontProxy,
    gate: &Arc<DownloadGate>,
    on_progress: &mut dyn FnMut(u64, u64),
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
    on_progress(font_bytes.len() as u64, spec.size_bytes);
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

/// 读取用户选择的字体文件并导入；仅允许 `.ttf` / `.otf` 且不超过 50 MiB。
pub(crate) fn import_font_from_path(
    provider: &RegistryFontProvider,
    path: &Path,
) -> Result<String, String> {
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
