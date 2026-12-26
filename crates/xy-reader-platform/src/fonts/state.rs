//! 字体状态文件 `fonts.json` 读写与原子文件工具（XY-PLAN-015 Phase 3）。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::manager::{FontError, FontManager};
use super::spec::BuiltinFontSpec;

const STATE_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledBuiltin {
    pub version: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub filename: String,
    pub license_file: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedFont {
    pub logical_id: String,
    pub display_name: String,
    pub family_name: String,
    pub style: String,
    pub relative_path: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub imported_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FontsStateFile {
    schema_version: u32,
    active_font: String,
    #[serde(default)]
    builtins: BTreeMap<String, InstalledBuiltin>,
    #[serde(default)]
    imported: Vec<ImportedFont>,
}

impl Default for FontsStateFile {
    fn default() -> Self {
        Self {
            schema_version: STATE_SCHEMA,
            active_font: xy_reader_text::SYSTEM_DEFAULT_FONT_ID.to_string(),
            builtins: BTreeMap::new(),
            imported: Vec::new(),
        }
    }
}

impl FontManager {
    pub(crate) fn builtin_font_path(&self, spec: &BuiltinFontSpec) -> PathBuf {
        self.builtin_dir(spec).join(&spec.filename)
    }

    pub(crate) fn builtin_license_path(&self, spec: &BuiltinFontSpec) -> PathBuf {
        self.builtin_dir(spec).join("OFL.txt")
    }

    fn builtin_dir(&self, spec: &BuiltinFontSpec) -> PathBuf {
        let short = spec
            .logical_id
            .strip_prefix("builtin:")
            .unwrap_or(&spec.logical_id)
            .replace([':', '/', '\\'], "-");
        self.data_dir
            .join("fonts/builtin")
            .join(short)
            .join(&spec.version)
    }

    fn state_path(&self) -> PathBuf {
        self.data_dir.join("fonts.json")
    }

    pub(crate) fn load_state(&mut self) {
        let path = self.state_path();
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
            Err(err) => {
                self.diagnostics
                    .push(format!("读取 fonts.json 失败：{err}"));
                return;
            }
        };
        let state: FontsStateFile = match serde_json::from_str(&raw) {
            Ok(state) => state,
            Err(err) => {
                self.diagnostics
                    .push(format!("fonts.json 解析失败，已忽略：{err}"));
                return;
            }
        };
        if state.schema_version != STATE_SCHEMA {
            self.diagnostics.push(format!(
                "fonts.json schema 不匹配：{}",
                state.schema_version
            ));
            return;
        }
        // 内置字体逐项校验清单版本、大小与 SHA-256；校验失败不落为已安装。
        for (id, record) in state.builtins {
            let Some(spec) = self.specs.iter().find(|s| s.logical_id == id) else {
                self.diagnostics.push(format!("忽略未知内置字体记录：{id}"));
                continue;
            };
            if spec.sha256 != record.sha256 || spec.size_bytes != record.size_bytes {
                self.diagnostics
                    .push(format!("内置字体清单已更新，{id} 需要重新下载"));
                continue;
            }
            let font_path = self.builtin_font_path(spec);
            let license_path = self.builtin_license_path(spec);
            match fs::read(&font_path) {
                Ok(bytes)
                    if bytes.len() as u64 == record.size_bytes
                        && xy_reader_text::font_sha256(&bytes) == record.sha256
                        && license_path.is_file() =>
                {
                    self.installed_builtins.insert(id, record);
                }
                _ => {
                    self.diagnostics
                        .push(format!("内置字体 {id} 安装文件校验失败，已按未安装处理"));
                }
            }
        }
        // 导入字体校验文件存在、大小与 SHA-256。
        for record in state.imported {
            let path = self.data_dir.join(&record.relative_path);
            match fs::read(&path) {
                Ok(bytes)
                    if bytes.len() as u64 == record.size_bytes
                        && xy_reader_text::font_sha256(&bytes) == record.sha256 =>
                {
                    self.imported.push(record);
                }
                _ => {
                    self.diagnostics.push(format!(
                        "导入字体 {} 文件校验失败，已忽略",
                        record.logical_id
                    ));
                }
            }
        }
        let active = normalize_id(&state.active_font);
        let active_ok = if active == xy_reader_text::SYSTEM_DEFAULT_FONT_ID {
            self.system.is_some()
        } else if active.starts_with("builtin:") {
            self.installed_builtins.contains_key(&active)
        } else if active.starts_with("imported:") {
            self.imported.iter().any(|r| r.logical_id == active)
        } else {
            false
        };
        if active_ok {
            self.active_font = active;
        } else {
            if active != xy_reader_text::SYSTEM_DEFAULT_FONT_ID {
                self.diagnostics
                    .push(format!("active 字体 {active} 不可用，已回退系统默认"));
            }
            self.active_font = xy_reader_text::SYSTEM_DEFAULT_FONT_ID.to_string();
        }
    }

    pub(crate) fn persist_state(&self) -> Result<(), FontError> {
        let state = FontsStateFile {
            schema_version: STATE_SCHEMA,
            active_font: self.active_font.clone(),
            builtins: self.installed_builtins.clone(),
            imported: self.imported.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&state)
            .map_err(|e| FontError::Io(format!("序列化 fonts.json 失败：{e}")))?;
        write_atomic(&self.state_path(), &bytes)
    }
}

pub(crate) fn normalize_id(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "default" | xy_reader_text::SYSTEM_DEFAULT_FONT_ID => {
            xy_reader_text::SYSTEM_DEFAULT_FONT_ID.to_string()
        }
        "serif" => xy_reader_text::BUILTIN_SOURCE_HAN_SERIF_CN.to_string(),
        other => other.to_string(),
    }
}

pub(crate) fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn part_path(final_path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.part", final_path.display()))
}

/// 原子写入：先写 `.part`，再 rename；失败清理 `.part`。
pub(crate) fn write_atomic(final_path: &Path, bytes: &[u8]) -> Result<(), FontError> {
    let parent = final_path
        .parent()
        .ok_or_else(|| FontError::Io(format!("路径无父目录：{}", final_path.display())))?;
    fs::create_dir_all(parent).map_err(|e| FontError::Io(format!("创建字体目录失败：{e}")))?;
    let part = part_path(final_path);
    if let Err(err) = fs::write(&part, bytes) {
        let _ = fs::remove_file(&part);
        return Err(FontError::Io(format!("写入临时字体文件失败：{err}")));
    }
    if let Err(err) = fs::rename(&part, final_path) {
        let _ = fs::remove_file(&part);
        return Err(FontError::Io(format!("原子替换字体文件失败：{err}")));
    }
    Ok(())
}
