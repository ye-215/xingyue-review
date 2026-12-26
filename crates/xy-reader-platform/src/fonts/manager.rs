//! 字体注册表与本地字体管理（XY-PLAN-015 Phase 3）。
//!
//! 负责：系统默认字体注入、`fonts.json` 状态持久化、三款内置字体安装状态、
//! 导入字体校验/私有目录存储/删除、按逻辑 ID 解析受限 `FontStack`
//! （选中字体 → 系统默认字体，唯一回退）。网络下载见 `download.rs`。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use thiserror::Error;
use xy_reader_text::{FontFace, FontSource, FontStack, SYSTEM_DEFAULT_FONT_ID};

use super::spec::{BuiltinFontSpec, FontEntry, FontStatus};
use super::state::{normalize_id, ImportedFont, InstalledBuiltin};
use super::system::resolve_system_default_font;

pub const MAX_IMPORT_FONT_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_IMPORT_FONT_COUNT: usize = 10;
pub const MAX_IMPORT_TOTAL_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FontError {
    #[error("未知字体逻辑 ID：{0}")]
    UnknownFont(String),
    #[error("字体尚未安装/下载：{0}")]
    NotInstalled(String),
    #[error("当前使用中的字体不可删除：{0}；请先切换到系统默认字体")]
    ActiveFontCannotBeDeleted(String),
    #[error("系统默认字体不可用：{0}")]
    SystemDefaultUnavailable(String),
    #[error("不支持的字体文件格式（仅支持 .ttf/.otf）：{0}")]
    UnsupportedFormat(String),
    #[error("字体文件过大：{0} 字节超过 50 MiB 上限")]
    FileTooLarge(u64),
    #[error(
        "字体数量/体积超过上限（最多 {MAX_IMPORT_FONT_COUNT} 个或 {MAX_IMPORT_TOTAL_BYTES} 字节）"
    )]
    ImportLimitExceeded,
    #[error("字体文件无效：{0}")]
    InvalidFont(String),
    #[error("字体下载/校验失败：{0}")]
    DownloadFailed(String),
    #[error("字体文件读写失败：{0}")]
    Io(String),
}

/// 平台字体注册表：持有系统默认字体、内置字体安装记录、导入字体记录与 active 选择。
pub struct FontManager {
    pub(crate) data_dir: PathBuf,
    pub(crate) specs: Vec<BuiltinFontSpec>,
    pub(crate) system: Option<FontFace>,
    pub(crate) system_diagnostic: Option<String>,
    pub(crate) active_font: String,
    pub(crate) installed_builtins: BTreeMap<String, InstalledBuiltin>,
    pub(crate) imported: Vec<ImportedFont>,
    pub(crate) downloading: BTreeMap<String, ()>,
    pub(crate) failed: BTreeMap<String, String>,
    pub(crate) diagnostics: Vec<String>,
}

impl FontManager {
    /// 打开平台字体管理器：解析系统默认中文字体并读取 `data_dir/fonts.json`。
    /// 系统字体缺失或状态文件损坏不会阻止启动，而是记录诊断并按可用字体降级。
    pub fn open(data_dir: impl Into<PathBuf>) -> Self {
        let (system, diagnostic) = match resolve_system_default_font() {
            Ok(face) => (Some(face), None),
            Err(err) => (None, Some(err)),
        };
        Self::open_with_parts(
            data_dir.into(),
            system,
            diagnostic,
            super::spec::official_builtin_specs(),
        )
    }

    /// 测试/装配注入版：使用给定系统字体与内置字体清单（不发网络、不依赖宿主系统字体）。
    pub fn open_with_injected(
        data_dir: impl Into<PathBuf>,
        system: Option<FontFace>,
        specs: Vec<BuiltinFontSpec>,
    ) -> Self {
        Self::open_with_parts(data_dir.into(), system, None, specs)
    }

    fn open_with_parts(
        data_dir: PathBuf,
        system: Option<FontFace>,
        system_diagnostic: Option<String>,
        specs: Vec<BuiltinFontSpec>,
    ) -> Self {
        let system_diagnostic = system_diagnostic.or_else(|| {
            system
                .is_none()
                .then(|| "未解析到可用的系统默认中文字体".to_string())
        });
        let mut manager = Self {
            data_dir,
            specs,
            system,
            system_diagnostic,
            active_font: SYSTEM_DEFAULT_FONT_ID.to_string(),
            installed_builtins: BTreeMap::new(),
            imported: Vec::new(),
            downloading: BTreeMap::new(),
            failed: BTreeMap::new(),
            diagnostics: Vec::new(),
        };
        manager.load_state();
        manager
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }

    pub fn system_diagnostic(&self) -> Option<&str> {
        self.system_diagnostic.as_deref()
    }

    pub fn official_specs(&self) -> &[BuiltinFontSpec] {
        &self.specs
    }

    pub fn active_font(&self) -> &str {
        &self.active_font
    }

    pub fn is_downloading(&self, logical_id: &str) -> bool {
        let id = normalize_id(logical_id);
        self.downloading.contains_key(&id)
    }

    pub fn catalog(&self) -> Vec<FontEntry> {
        let mut out = Vec::new();
        let system_status = if self.system.is_none() {
            FontStatus::Failed {
                message: self
                    .system_diagnostic
                    .clone()
                    .unwrap_or_else(|| "系统默认字体不可用".to_string()),
            }
        } else if self.active_font == SYSTEM_DEFAULT_FONT_ID {
            FontStatus::Active
        } else {
            FontStatus::Ready
        };
        out.push(FontEntry {
            logical_id: SYSTEM_DEFAULT_FONT_ID.to_string(),
            display_name: "系统默认".to_string(),
            family_name: self
                .system
                .as_ref()
                .map(|f| f.family_name.clone())
                .unwrap_or_default(),
            source: "system".to_string(),
            size_bytes: 0,
            style: "跟随系统".to_string(),
            coverage: "由系统默认中文字体决定；离线可用".to_string(),
            license_name: "系统字体许可".to_string(),
            status: system_status,
        });
        for spec in &self.specs {
            let status = if self.downloading.contains_key(&spec.logical_id) {
                FontStatus::Downloading
            } else if self.installed_builtins.contains_key(&spec.logical_id) {
                if self.active_font == spec.logical_id {
                    FontStatus::Active
                } else {
                    FontStatus::Ready
                }
            } else if let Some(message) = self.failed.get(&spec.logical_id) {
                FontStatus::Failed {
                    message: message.clone(),
                }
            } else {
                FontStatus::NotDownloaded
            };
            out.push(FontEntry {
                logical_id: spec.logical_id.clone(),
                display_name: spec.display_name.clone(),
                family_name: spec.family_name.clone(),
                source: "builtin".to_string(),
                size_bytes: spec.size_bytes,
                style: spec.style.clone(),
                coverage: spec.coverage.clone(),
                license_name: spec.license_name.clone(),
                status,
            });
        }
        for record in &self.imported {
            let status = if self.active_font == record.logical_id {
                FontStatus::Active
            } else {
                FontStatus::Ready
            };
            out.push(FontEntry {
                logical_id: record.logical_id.clone(),
                display_name: record.display_name.clone(),
                family_name: record.family_name.clone(),
                source: "imported".to_string(),
                size_bytes: record.size_bytes,
                style: record.style.clone(),
                coverage: "本地导入 · 仅本地使用".to_string(),
                license_name: "用户导入字体许可".to_string(),
                status,
            });
        }
        out
    }

    /// 按逻辑 ID 解析受限字体栈：选中字体 + 唯一回退系统默认字体。
    pub fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, FontError> {
        let id = normalize_id(logical_id);
        let system = self.system.clone();
        let primary = match id.as_str() {
            SYSTEM_DEFAULT_FONT_ID => system
                .clone()
                .ok_or_else(|| self.system_unavailable_error())?,
            other if other.starts_with("builtin:") => {
                let spec = self
                    .specs
                    .iter()
                    .find(|s| s.logical_id == other)
                    .ok_or_else(|| FontError::UnknownFont(other.to_string()))?;
                if !self.installed_builtins.contains_key(other) {
                    return Err(FontError::NotInstalled(other.to_string()));
                }
                let path = self.builtin_font_path(spec);
                let bytes = fs::read(&path).map_err(|e| {
                    FontError::Io(format!("读取内置字体 {} 失败：{e}", path.display()))
                })?;
                FontFace::new(other, "", FontSource::Builtin, bytes, 0)
                    .map_err(|e| FontError::InvalidFont(e.to_string()))?
            }
            other if other.starts_with("imported:") => {
                let record = self
                    .imported
                    .iter()
                    .find(|r| r.logical_id == other)
                    .ok_or_else(|| FontError::NotInstalled(other.to_string()))?;
                let path = self.data_dir.join(&record.relative_path);
                let bytes = fs::read(&path).map_err(|e| {
                    FontError::Io(format!("读取导入字体 {} 失败：{e}", path.display()))
                })?;
                FontFace::new(other, "", FontSource::Imported, bytes, 0)
                    .map_err(|e| FontError::InvalidFont(e.to_string()))?
            }
            _ => return Err(FontError::UnknownFont(id)),
        };
        if id == SYSTEM_DEFAULT_FONT_ID {
            Ok(FontStack::new(primary.clone(), Some(primary)))
        } else {
            Ok(FontStack::new(primary, system))
        }
    }

    /// 解析当前 active 字体栈。
    pub fn font_stack(&self) -> Result<FontStack, FontError> {
        self.font_stack_for(&self.active_font)
    }

    /// 切换当前字体（必须已可用）；写入 `fonts.json`。
    pub fn set_active(&mut self, logical_id: &str) -> Result<(), FontError> {
        let id = normalize_id(logical_id);
        if id == SYSTEM_DEFAULT_FONT_ID {
            if self.system.is_none() {
                return Err(self.system_unavailable_error());
            }
        } else if id.starts_with("builtin:") {
            if !self.specs.iter().any(|s| s.logical_id == id) {
                return Err(FontError::UnknownFont(id));
            }
            if !self.installed_builtins.contains_key(&id) {
                return Err(FontError::NotInstalled(id));
            }
        } else if id.starts_with("imported:") {
            if !self.imported.iter().any(|r| r.logical_id == id) {
                return Err(FontError::NotInstalled(id));
            }
        } else {
            return Err(FontError::UnknownFont(id));
        }
        let previous = self.active_font.clone();
        self.active_font = id;
        if let Err(err) = self.persist_state() {
            self.active_font = previous;
            return Err(err);
        }
        Ok(())
    }

    pub(crate) fn system_unavailable_error(&self) -> FontError {
        FontError::SystemDefaultUnavailable(
            self.system_diagnostic
                .clone()
                .unwrap_or_else(|| "平台未解析到系统默认中文字体".to_string()),
        )
    }
}
