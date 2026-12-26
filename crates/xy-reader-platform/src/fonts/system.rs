//! 系统默认中文字体解析（平台层职责，XY-PLAN-015 Phase 3）。
//!
//! 通过 fontique 系统字体集合按 `Hani/zh-CN` 回退族解析默认中文字体 face；
//! 解析不到时回退常见中文字体名扫描；仍失败则返回诊断错误，由上层显示占位字体。

use parley::fontique::{
    Attributes, Collection, CollectionOptions, FallbackKey, FontInfo, FontStyle, FontWeight,
    FontWidth, Language, QueryFamily, QueryStatus, Script, SourceCache, SourceKind,
};
use xy_reader_text::{FontFace, FontSource, SYSTEM_DEFAULT_FONT_ID};

const SAMPLE_CHARS: &str = "星阅中文测试天地玄黄字体排版";
const FALLBACK_FAMILIES: [&str; 6] = [
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Noto Serif CJK SC",
    "Source Han Sans CN",
    "WenQuanYi Zen Hei",
    "Droid Sans Fallback",
];

struct ResolvedFace {
    family_name: String,
    face_index: u32,
    bytes: Vec<u8>,
}

/// 解析平台默认中文字体为可注册 `FontFace`（`system-default`）。
pub fn resolve_system_default_font() -> Result<FontFace, String> {
    let resolved = resolve_system_cjk_face()?;
    FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        resolved.family_name,
        FontSource::System,
        resolved.bytes,
        resolved.face_index,
    )
    .map_err(|e| format!("系统默认字体无法注册：{e}"))
}

fn resolve_system_cjk_face() -> Result<ResolvedFace, String> {
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    });
    let family_count = collection.family_names().count();
    if family_count == 0 {
        return Err("fontique 系统字体集合为空（无法解析系统默认中文字体）".into());
    }
    let mut source_cache = SourceCache::default();
    let zh = Language::parse("zh-CN").map_err(|e| format!("zh-CN 语言标签无效：{e:?}"))?;
    let mut found: Option<(parley::fontique::FamilyId, usize)> = None;
    {
        let mut query = collection.query(&mut source_cache);
        query.set_families(std::iter::empty::<QueryFamily>());
        query.set_attributes(Attributes::new(
            FontWidth::NORMAL,
            FontStyle::Normal,
            FontWeight::NORMAL,
        ));
        query.set_fallbacks(FallbackKey::new(Script::from_bytes(*b"Hani"), Some(&zh)));
        query.matches_with(|font| {
            let covers = font
                .charmap()
                .is_some_and(|cmap| SAMPLE_CHARS.chars().all(|c| cmap.map(c as u32).is_some()));
            if covers {
                found = Some((font.family.0, font.family.1));
                QueryStatus::Stop
            } else {
                QueryStatus::Continue
            }
        });
    }
    if found.is_none() {
        for name in FALLBACK_FAMILIES {
            let mut query = collection.query(&mut source_cache);
            query.set_families([QueryFamily::Named(name)]);
            query.set_attributes(Attributes::new(
                FontWidth::NORMAL,
                FontStyle::Normal,
                FontWeight::NORMAL,
            ));
            query.matches_with(|font| {
                let covers = font
                    .charmap()
                    .is_some_and(|cmap| SAMPLE_CHARS.chars().all(|c| cmap.map(c as u32).is_some()));
                if covers {
                    found = Some((font.family.0, font.family.1));
                    QueryStatus::Stop
                } else {
                    QueryStatus::Continue
                }
            });
            if found.is_some() {
                break;
            }
        }
    }
    let (family_id, font_index) = found.ok_or("未找到覆盖常用中文的系统默认字体")?;
    let family_name = collection
        .family_name(family_id)
        .ok_or("系统字体族缺少名称")?
        .to_string();
    let family = collection.family(family_id).ok_or("系统字体族信息缺失")?;
    let info: &FontInfo = family.fonts().get(font_index).ok_or("系统字体 face 缺失")?;
    let face_index = info.index();
    let bytes = match info.source().kind() {
        SourceKind::Path(path) => {
            std::fs::read(path).map_err(|e| format!("读取系统字体 {} 失败：{e}", path.display()))?
        }
        SourceKind::Memory(blob) => blob.as_ref().to_vec(),
    };
    Ok(ResolvedFace {
        family_name,
        face_index,
        bytes,
    })
}
