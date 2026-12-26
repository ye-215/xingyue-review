//! 纯字体注册与回退链快照（XY-PLAN-015 Phase 3）。
//!
//! 本模块不读文件、不联网：平台层负责解析系统默认字体、下载/校验/导入字体，
//! 然后把字体字节与逻辑 ID 以 [`FontFace`] 交给 `xy-reader-text`。排版集合只注册
//! “当前选中字体 + 系统默认字体”，`FontFamily` 回退链固定为
//! `[选中字体, 系统默认字体]`（选中即系统默认时只保留一个族）。

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use parley::fontique::{
    Blob, Collection, CollectionOptions, FontInfoOverride, FontStyle, SourceCache,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// 系统默认字体的逻辑 ID（与 `xy-reader-model` 的常量值一致）。
pub const SYSTEM_DEFAULT_FONT_ID: &str = "system-default";
pub const BUILTIN_SOURCE_HAN_SERIF_CN: &str = "builtin:source-han-serif-cn";
pub const BUILTIN_LXGW_WENKAI_GB: &str = "builtin:lxgw-wenkai-gb";
pub const BUILTIN_LXGW_WENKAI_GB_SCREEN: &str = "builtin:lxgw-wenkai-gb-screen";
/// 引擎内部为“非系统选中字体”注册的隔离族名，避免泄漏到平台字体名空间。
pub const PRIMARY_FAMILY_ALIAS: &str = "xingyue:selected";

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FontError {
    #[error("font logical id cannot be empty")]
    EmptyLogicalId,
    #[error("font data is empty")]
    EmptyFont,
    #[error("invalid font data: {0}")]
    InvalidFont(String),
    #[error("font family name cannot be empty")]
    EmptyFamily,
    #[error("font stack is missing the system-default face")]
    MissingSystemDefault,
}

/// 字体来源（仅作诊断/缓存隔离；排版引擎不依赖路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontSource {
    System,
    Builtin,
    Imported,
}

/// 字体文件元数据（由 `inspect_font` 解析）。
#[derive(Debug, Clone, PartialEq)]
pub struct FontMetadata {
    pub family_name: String,
    pub face_index: u32,
    pub weight: u16,
    pub style: String,
}

/// 可用于排版的字体 face：逻辑 ID + 实际族名 + 字节 + 文件指纹。
#[derive(Clone)]
pub struct FontFace {
    pub logical_id: String,
    /// 字体文件声明的实际族名（用于系统默认字体直连查询与诊断）。
    pub family_name: String,
    pub source: FontSource,
    pub bytes: Arc<[u8]>,
    pub face_index: u32,
    pub weight: u16,
    pub style: String,
    pub sha256: String,
}

impl std::fmt::Debug for FontFace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FontFace")
            .field("logical_id", &self.logical_id)
            .field("family_name", &self.family_name)
            .field("source", &self.source)
            .field("bytes_len", &self.bytes.len())
            .field("face_index", &self.face_index)
            .field("weight", &self.weight)
            .field("style", &self.style)
            .field("sha256", &self.sha256)
            .finish()
    }
}

impl FontFace {
    /// 校验并构造字体 face。`family_name` 为空时使用字体文件声明的族名。
    pub fn new(
        logical_id: impl Into<String>,
        family_name: impl Into<String>,
        source: FontSource,
        bytes: impl Into<Arc<[u8]>>,
        face_index: u32,
    ) -> Result<Self, FontError> {
        let logical_id = logical_id.into();
        if logical_id.trim().is_empty() {
            return Err(FontError::EmptyLogicalId);
        }
        let bytes = bytes.into();
        if bytes.is_empty() {
            return Err(FontError::EmptyFont);
        }
        let metadata = inspect_font(&bytes).map_err(FontError::InvalidFont)?;
        let family = family_name.into();
        let family_name = if family.trim().is_empty() {
            metadata.family_name
        } else {
            family
        };
        if family_name.trim().is_empty() {
            return Err(FontError::EmptyFamily);
        }
        Ok(Self {
            logical_id,
            family_name,
            source,
            face_index,
            weight: metadata.weight,
            style: metadata.style,
            sha256: sha256_hex(&bytes),
            bytes,
        })
    }

    pub fn fingerprint(&self) -> FontFingerprint {
        FontFingerprint {
            logical_id: self.logical_id.clone(),
            family_name: self.family_name.clone(),
            face_index: self.face_index,
            sha256: self.sha256.clone(),
            weight: self.weight,
            style: self.style.clone(),
        }
    }
}

/// 实际字体身份：族 + face index + 字体文件 SHA-256 + 字重/样式 + 逻辑 ID。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontFingerprint {
    pub logical_id: String,
    pub family_name: String,
    pub face_index: u32,
    pub sha256: String,
    pub weight: u16,
    pub style: String,
}

/// 一次章节排版使用的不可变字体栈：选中字体 + 唯一回退字体（系统默认）。
#[derive(Clone, Debug)]
pub struct FontStack {
    primary: FontFace,
    system_default: Option<FontFace>,
}

impl FontStack {
    /// 构造字体栈；系统默认字体是唯一允许的回退字体。
    pub fn new(primary: FontFace, system_default: Option<FontFace>) -> Self {
        Self {
            primary,
            system_default,
        }
    }

    /// 仅系统默认字体（默认设置 / 系统字体缺失时的诊断占位）。
    pub fn system_default_only(face: FontFace) -> Result<Self, FontError> {
        if face.logical_id != SYSTEM_DEFAULT_FONT_ID {
            return Err(FontError::MissingSystemDefault);
        }
        Ok(Self {
            primary: face.clone(),
            system_default: Some(face),
        })
    }

    pub fn primary(&self) -> &FontFace {
        &self.primary
    }

    pub fn system_default(&self) -> Option<&FontFace> {
        self.system_default.as_ref()
    }

    /// 与传入逻辑 ID 是否匹配；旧兼容别名由调用方先归一化。
    pub fn matches_primary(&self, logical_id: &str) -> bool {
        self.primary
            .logical_id
            .eq_ignore_ascii_case(logical_id.trim())
    }

    /// 有序回退链：选中字族 → 系统默认字体（选中即系统默认/无系统字体时去重或省略）。
    pub fn fallback_chain(&self) -> Vec<FontFingerprint> {
        let mut chain = vec![self.primary.fingerprint()];
        if let Some(system) = &self.system_default {
            if system.logical_id != self.primary.logical_id || system.sha256 != self.primary.sha256
            {
                chain.push(system.fingerprint());
            }
        }
        chain
    }

    /// 回退链指纹（顺序 + 各字体实际身份），用于缓存键隔离。
    pub fn fingerprint_sha256(&self) -> String {
        let chain = self.fallback_chain();
        let json = serde_json::to_vec(&chain).unwrap_or_default();
        sha256_hex(&json)
    }
}

/// 解析字体文件声明的族名、face index、字重、样式；非法字节返回错误而不 panic。
pub fn inspect_font(bytes: &[u8]) -> Result<FontMetadata, String> {
    if bytes.is_empty() {
        return Err("字库数据为空".to_string());
    }
    let collected = catch_unwind(AssertUnwindSafe(|| {
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        });
        let blob = Blob::new(Arc::new(bytes.to_vec()));
        let registered = collection.register_fonts(blob, None);
        let (family_id, fonts) = registered.into_iter().next()?;
        let family_name = collection.family_name(family_id)?.to_string();
        let info = fonts.first()?;
        Some(FontMetadata {
            family_name,
            face_index: info.index(),
            weight: info.weight().value().round().clamp(0.0, 1000.0) as u16,
            style: match info.style() {
                FontStyle::Normal => "normal",
                FontStyle::Italic => "italic",
                FontStyle::Oblique(_) => "oblique",
            }
            .to_string(),
        })
    }));
    match collected {
        Ok(Some(meta)) if !meta.family_name.trim().is_empty() => Ok(meta),
        Ok(_) => Err("无法从字体字节读取有效 face（非 TTF/OTF/TTC 或已损坏）".to_string()),
        Err(_) => Err("字体解析过程发生 panic（字体字节无效）".to_string()),
    }
}

/// 构建受限 FontContext 与回退族名列表。
///
/// 集合只注册“当前选中字体 + 系统默认字体”，不扫描任意系统字体：
/// - 选中即系统默认：按原族名注册一次（TTC 保留声明的正确 face 族名）；
/// - 选中非系统字体：选中字体用隔离别名 `xingyue:selected` 注册，系统默认字体
///   按原族名注册，回退族列表严格为 `[xingyue:selected, 系统默认族名]`。
/// 已注册字体 Blob 的稳定身份键：排版结果里的 `FontData` 携带同一 `Blob::id()`，
/// 赛后识别字形所属字体时用 O(1) 整数比较，避免逐行比较整份字体字节或重算 SHA-256。
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct EngineFontIds {
    pub primary_blob_id: u64,
    pub system_blob_id: Option<u64>,
}

pub(crate) fn build_engine_fonts(
    stack: &FontStack,
) -> (parley::FontContext, Vec<String>, EngineFontIds) {
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    let mut families = Vec::new();
    let mut ids = EngineFontIds::default();
    let primary_is_system = stack.primary.logical_id == SYSTEM_DEFAULT_FONT_ID;
    let primary_blob = Blob::new(Arc::new(stack.primary.bytes.to_vec()));
    ids.primary_blob_id = primary_blob.id();
    if primary_is_system {
        collection.register_fonts(primary_blob, None);
        families.push(stack.primary.family_name.clone());
    } else {
        collection.register_fonts(
            primary_blob,
            Some(FontInfoOverride {
                family_name: Some(PRIMARY_FAMILY_ALIAS),
                ..Default::default()
            }),
        );
        families.push(PRIMARY_FAMILY_ALIAS.to_string());
        if let Some(face) = &stack.system_default {
            let system_blob = Blob::new(Arc::new(face.bytes.to_vec()));
            ids.system_blob_id = Some(system_blob.id());
            collection.register_fonts(system_blob, None);
            families.push(face.family_name.clone());
        }
    }
    (
        parley::FontContext {
            collection,
            source_cache: SourceCache::default(),
        },
        families,
        ids,
    )
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// 供平台下载管理器复用的工具：字体字节 SHA-256。
pub fn font_sha256(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}
