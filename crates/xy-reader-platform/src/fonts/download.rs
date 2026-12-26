//! 可按需下载字体的安装流程（XY-PLAN-015 Phase 3）。
//!
//! 仅由用户点击触发（本模块不后台自动下载）：下载字体字节与 OFL 许可证 →
//! 校验精确大小与 SHA-256 → 写 `.part` → 原子重命名 → 更新 `fonts.json`。
//! 失败/中断/校验不通过不落为已安装，清理临时文件并记录可重试的失败状态。
//! 网络传输由 [`FontDownloadTransport`] 注入（壳层/宿主可用现有网络层实现）。

use std::fs;
use std::path::Path;

use super::manager::{FontError, FontManager};
use super::spec::BuiltinFontSpec;
use super::state::{part_path, InstalledBuiltin};

/// 下载传输端口：同步阻塞取回 URL 字节（调用方应放在后台线程）。
pub trait FontDownloadTransport: Send + Sync {
    fn fetch(&self, url: &str) -> Result<Vec<u8>, String>;
}

impl FontManager {
    /// 下载并安装指定内置字体（无进度回调）。
    pub fn download_builtin(
        &mut self,
        logical_id: &str,
        transport: &dyn FontDownloadTransport,
    ) -> Result<(), FontError> {
        self.download_builtin_with_progress(logical_id, transport, |_, _| {})
    }

    /// 下载并安装指定内置字体；进度回调参数为 `(已下载字节, 预期总字节)`。
    pub fn download_builtin_with_progress<F>(
        &mut self,
        logical_id: &str,
        transport: &dyn FontDownloadTransport,
        mut on_progress: F,
    ) -> Result<(), FontError>
    where
        F: FnMut(u64, u64),
    {
        let id = super::state::normalize_id(logical_id);
        let spec = self
            .specs
            .iter()
            .find(|s| s.logical_id == id)
            .cloned()
            .ok_or_else(|| FontError::UnknownFont(id.clone()))?;
        if self.installed_builtins.contains_key(&id) {
            self.failed.remove(&id);
            return Ok(());
        }
        if self.downloading.contains_key(&id) {
            return Err(FontError::DownloadFailed(format!("{id} 正在下载中")));
        }
        self.downloading.insert(id.clone(), ());
        self.failed.remove(&id);
        on_progress(0, spec.size_bytes);
        let result = download_and_install_files(&self.data_dir, &spec, transport, &mut on_progress);
        self.downloading.remove(&id);
        match result {
            Ok(record) => {
                self.installed_builtins.insert(id.clone(), record);
                if let Err(err) = self.persist_state() {
                    self.installed_builtins.remove(&id);
                    let _ = fs::remove_dir_all(self.builtin_dir_for(&spec));
                    self.failed.insert(id, err.to_string());
                    return Err(err);
                }
                Ok(())
            }
            Err(message) => {
                self.failed.insert(id, message.clone());
                Err(FontError::DownloadFailed(message))
            }
        }
    }

    /// 安装已由壳层下载好的内置字体字节（网络抓取在管理器锁外完成，避免阻塞 UI 读取目录）。
    /// 壳层在管理器锁外抓取失败后回写可重试的失败状态（不落盘、不改变已安装记录）。
    pub fn record_failure(&mut self, logical_id: &str, message: impl Into<String>) {
        let id = super::state::normalize_id(logical_id);
        if self.specs.iter().any(|spec| spec.logical_id == id) {
            self.failed.insert(id, message.into());
        }
    }

    pub fn install_builtin_bytes(
        &mut self,
        logical_id: &str,
        font_bytes: Vec<u8>,
        license_text: String,
    ) -> Result<(), FontError> {
        let id = super::state::normalize_id(logical_id);
        let spec = self
            .specs
            .iter()
            .find(|s| s.logical_id == id)
            .cloned()
            .ok_or_else(|| FontError::UnknownFont(id.clone()))?;
        if self.installed_builtins.contains_key(&id) {
            self.failed.remove(&id);
            return Ok(());
        }
        if self.downloading.contains_key(&id) {
            return Err(FontError::DownloadFailed(format!("{id} 正在下载中")));
        }
        validate_builtin_bytes(&spec, &font_bytes).map_err(|message| {
            self.failed.insert(id.clone(), message.clone());
            FontError::DownloadFailed(message)
        })?;
        if license_text.trim().is_empty() {
            return Err(FontError::DownloadFailed("许可证内容为空".to_string()));
        }
        self.downloading.insert(id.clone(), ());
        let result = write_builtin_files(&self.data_dir, &spec, &font_bytes, &license_text);
        self.downloading.remove(&id);
        match result {
            Ok(record) => {
                self.installed_builtins.insert(id.clone(), record);
                if let Err(err) = self.persist_state() {
                    self.installed_builtins.remove(&id);
                    let _ = fs::remove_dir_all(self.builtin_dir_for(&spec));
                    self.failed.insert(id, err.to_string());
                    return Err(err);
                }
                Ok(())
            }
            Err(message) => {
                self.failed.insert(id, message.clone());
                Err(FontError::DownloadFailed(message))
            }
        }
    }

    fn builtin_dir_for(&self, spec: &BuiltinFontSpec) -> std::path::PathBuf {
        self.builtin_font_path(spec)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    }
}

fn download_and_install_files<F>(
    data_dir: &Path,
    spec: &BuiltinFontSpec,
    transport: &dyn FontDownloadTransport,
    on_progress: &mut F,
) -> Result<InstalledBuiltin, String>
where
    F: FnMut(u64, u64),
{
    let short = spec
        .logical_id
        .strip_prefix("builtin:")
        .unwrap_or(&spec.logical_id)
        .replace([':', '/', '\\'], "-");
    let dir = data_dir
        .join("fonts/builtin")
        .join(short)
        .join(&spec.version);
    let font_final = dir.join(&spec.filename);
    let license_final = dir.join("OFL.txt");

    let mut urls = vec![spec.download_url.clone()];
    urls.extend(spec.mirrors.iter().cloned());
    let mut font_bytes: Option<Vec<u8>> = None;
    let mut last_error = String::new();
    for url in urls {
        match transport.fetch(&url) {
            Ok(bytes) => {
                if bytes.len() as u64 != spec.size_bytes {
                    last_error = format!(
                        "字体大小不符：下载 {} 字节，预期 {} 字节",
                        bytes.len(),
                        spec.size_bytes
                    );
                    continue;
                }
                let actual = xy_reader_text::font_sha256(&bytes);
                if !actual.eq_ignore_ascii_case(&spec.sha256) {
                    last_error = format!("字体 SHA-256 校验失败：{actual} != {}", spec.sha256);
                    continue;
                }
                font_bytes = Some(bytes);
                break;
            }
            Err(err) => last_error = format!("下载失败：{err}"),
        }
    }
    let font_bytes = font_bytes.ok_or_else(|| last_error.max("字体下载失败".to_string()))?;
    on_progress(font_bytes.len() as u64, spec.size_bytes);

    let license_bytes = transport
        .fetch(&spec.license_url)
        .map_err(|err| format!("许可证下载失败：{err}"))?;
    let license_text = String::from_utf8(license_bytes)
        .map_err(|_| "许可证内容不是有效 UTF-8 文本".to_string())?;
    if license_text.trim().is_empty() {
        return Err("许可证内容为空".to_string());
    }

    fs::create_dir_all(&dir).map_err(|err| format!("创建字体目录失败：{err}"))?;
    let font_part = part_path(&font_final);
    let license_part = part_path(&license_final);
    let cleanup = || {
        let _ = fs::remove_file(&font_part);
        let _ = fs::remove_file(&license_part);
    };
    if let Err(err) = fs::write(&font_part, &font_bytes) {
        cleanup();
        return Err(format!("写字体重临时文件失败：{err}"));
    }
    if let Err(err) = fs::write(&license_part, license_text.as_bytes()) {
        cleanup();
        return Err(format!("写许可证临时文件失败：{err}"));
    }
    // 校验与落盘均在临时文件完成后再原子改名；先许可证、后字体，字体出现即安装完成。
    if let Err(err) = fs::rename(&license_part, &license_final) {
        cleanup();
        return Err(format!("写入许可证失败：{err}"));
    }
    if let Err(err) = fs::rename(&font_part, &font_final) {
        let _ = fs::remove_file(&license_final);
        cleanup();
        return Err(format!("原子安装字体失败：{err}"));
    }
    on_progress(spec.size_bytes, spec.size_bytes);
    Ok(InstalledBuiltin {
        version: spec.version.clone(),
        sha256: spec.sha256.clone(),
        size_bytes: spec.size_bytes,
        filename: spec.filename.clone(),
        license_file: "OFL.txt".to_string(),
    })
}

fn validate_builtin_bytes(spec: &BuiltinFontSpec, font_bytes: &[u8]) -> Result<(), String> {
    if font_bytes.len() as u64 != spec.size_bytes {
        return Err(format!(
            "字体大小不符：下载 {} 字节，预期 {} 字节",
            font_bytes.len(),
            spec.size_bytes
        ));
    }
    let actual = xy_reader_text::font_sha256(font_bytes);
    if !actual.eq_ignore_ascii_case(&spec.sha256) {
        return Err(format!(
            "字体 SHA-256 校验失败：{actual} != {}",
            spec.sha256
        ));
    }
    Ok(())
}

fn write_builtin_files(
    data_dir: &Path,
    spec: &BuiltinFontSpec,
    font_bytes: &[u8],
    license_text: &str,
) -> Result<InstalledBuiltin, String> {
    let short = spec
        .logical_id
        .strip_prefix("builtin:")
        .unwrap_or(&spec.logical_id)
        .replace([':', '/', '\\'], "-");
    let dir = data_dir
        .join("fonts/builtin")
        .join(short)
        .join(&spec.version);
    let font_final = dir.join(&spec.filename);
    let license_final = dir.join("OFL.txt");
    fs::create_dir_all(&dir).map_err(|err| format!("创建字体目录失败：{err}"))?;
    let font_part = part_path(&font_final);
    let license_part = part_path(&license_final);
    let cleanup = || {
        let _ = fs::remove_file(&font_part);
        let _ = fs::remove_file(&license_part);
    };
    if let Err(err) = fs::write(&font_part, font_bytes) {
        cleanup();
        return Err(format!("写字体重临时文件失败：{err}"));
    }
    if let Err(err) = fs::write(&license_part, license_text.as_bytes()) {
        cleanup();
        return Err(format!("写许可证临时文件失败：{err}"));
    }
    if let Err(err) = fs::rename(&license_part, &license_final) {
        cleanup();
        return Err(format!("写入许可证失败：{err}"));
    }
    if let Err(err) = fs::rename(&font_part, &font_final) {
        let _ = fs::remove_file(&license_final);
        cleanup();
        return Err(format!("原子安装字体失败：{err}"));
    }
    Ok(InstalledBuiltin {
        version: spec.version.clone(),
        sha256: spec.sha256.clone(),
        size_bytes: spec.size_bytes,
        filename: spec.filename.clone(),
        license_file: "OFL.txt".to_string(),
    })
}
