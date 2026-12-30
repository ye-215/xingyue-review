//! 阅读字体目录投影（XY-ARCH-008 §5.2 / XY-PLAN-015 Phase 6）：名称、版本、URL、SHA-256、
//! 下载/导入状态全部从 Rust 字体注册表注入 Slint，不在 Slint 中硬编码或伪造状态。

use std::collections::HashMap;

use crate::composition::{official_builtin_specs, BuiltinFontSpec, FontEntry, FontStatus};
use xy_reader_model::FONT_FAMILY_SYSTEM_DEFAULT;

use crate::composition::RegistryFontProvider;
use crate::ReaderFontItem;

pub(crate) struct FontCatalogView<'a> {
    pub(crate) provider: Option<&'a RegistryFontProvider>,
    pub(crate) active_id: &'a str,
    pub(crate) progress: &'a HashMap<String, (u64, u64)>,
}

pub(crate) fn format_font_size(size_bytes: u64) -> String {
    if size_bytes == 0 {
        return "不占用安装包体积".into();
    }
    format!(
        "{:.1} MiB（{} B）",
        size_bytes as f64 / (1024.0 * 1024.0),
        thousands(size_bytes)
    )
}

fn thousands(value: u64) -> String {
    let raw = value.to_string();
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    for (index, ch) in raw.chars().enumerate() {
        if index > 0 && (raw.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn fallback_catalog() -> Vec<FontEntry> {
    let mut entries = vec![FontEntry {
        logical_id: FONT_FAMILY_SYSTEM_DEFAULT.into(),
        display_name: "系统默认".into(),
        family_name: "系统默认".into(),
        source: "system".into(),
        size_bytes: 0,
        style: "跟随系统".into(),
        coverage: "由系统默认中文字体决定；离线可用".into(),
        license_name: "系统字体许可".into(),
        status: FontStatus::NotDownloaded,
    }];
    entries.extend(official_builtin_specs().into_iter().map(|spec| FontEntry {
        logical_id: spec.logical_id,
        display_name: spec.display_name,
        family_name: spec.family_name,
        source: "builtin".into(),
        size_bytes: spec.size_bytes,
        style: spec.style,
        coverage: spec.coverage,
        license_name: spec.license_name,
        status: FontStatus::NotDownloaded,
    }));
    entries
}

fn spec_for<'a>(specs: &'a [BuiltinFontSpec], logical_id: &str) -> Option<&'a BuiltinFontSpec> {
    specs.iter().find(|spec| spec.logical_id == logical_id)
}

fn status_fields(
    entry: &FontEntry,
    active_id: &str,
    progress: &HashMap<String, (u64, u64)>,
) -> (bool, String, String, f32, bool, String) {
    let ready = matches!(
        entry.status,
        FontStatus::Ready | FontStatus::Active | FontStatus::Downloading
    ) || (entry.source == "system"
        && !matches!(entry.status, FontStatus::Failed { .. }));
    let system_failed =
        entry.source == "system" && matches!(entry.status, FontStatus::Failed { .. });
    // 使用中只由设置里的 font_family（active_id）决定；注册表的 Active 状态仅作兼容输入，
    // 不允许它覆盖设置事实源，否则恢复默认后系统默认与已下载字体可能同时显示“使用中”。
    let active = !system_failed && entry.logical_id == active_id;
    if active {
        return (
            true,
            "使用中".into(),
            "使用中".into(),
            1.0,
            false,
            if entry.source == "system" {
                "默认正文字体，无需下载".into()
            } else if entry.source == "imported" {
                "本地字体 · 当前正文字体".into()
            } else {
                "已下载 · 当前正文字体".into()
            },
        );
    }
    if let Some((done, total)) = progress.get(&entry.logical_id) {
        let fraction = if *total > 0 {
            (*done as f32 / *total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let percent = (fraction * 100.0).round() as u32;
        return (
            false,
            format!("下载中 {percent}%"),
            "下载中…".into(),
            fraction,
            false,
            "正在下载并校验字体，请稍候".into(),
        );
    }
    match (&entry.status, entry.source.as_str()) {
        (FontStatus::Failed { message }, "system") => (
            false,
            "不可用".into(),
            "不可用".into(),
            0.0,
            false,
            format!("系统字体不可用：{message}"),
        ),
        (FontStatus::Failed { message }, _) => (
            ready,
            "失败".into(),
            "重试".into(),
            0.0,
            false,
            format!("下载失败：{message}"),
        ),
        (FontStatus::NotDownloaded, "system") => (
            true,
            "无需下载".into(),
            "使用".into(),
            1.0,
            false,
            "默认正文字体，无需下载".into(),
        ),
        (FontStatus::NotDownloaded, _) => (
            false,
            "未下载".into(),
            "下载".into(),
            0.0,
            false,
            "未下载 · 下载后可预览".into(),
        ),
        (FontStatus::Downloading, _) => (
            false,
            "下载中…".into(),
            "下载中…".into(),
            0.0,
            false,
            "正在下载并校验字体，请稍候".into(),
        ),
        (FontStatus::Ready, "imported") => (
            true,
            "本地".into(),
            "使用".into(),
            1.0,
            true,
            "本地字体 · 点击使用".into(),
        ),
        (FontStatus::Ready, _) => (
            true,
            "已下载".into(),
            "使用".into(),
            1.0,
            true,
            "已下载 · 点击使用".into(),
        ),
        // 走不到 active 分支的 Active 属于注册表残留状态：按“已就绪但非当前”展示，
        // 不再把第二个字体标成使用中；可删除性也与当前字体一致。
        (FontStatus::Active, "system") => (
            true,
            "无需下载".into(),
            "使用".into(),
            1.0,
            false,
            "默认正文字体，无需下载".into(),
        ),
        (FontStatus::Active, "imported") => (
            true,
            "本地".into(),
            "使用".into(),
            1.0,
            true,
            "本地字体 · 点击使用".into(),
        ),
        (FontStatus::Active, _) => (
            true,
            "已下载".into(),
            "使用".into(),
            1.0,
            true,
            "已下载 · 点击使用".into(),
        ),
    }
}

pub(crate) fn build_reader_font_catalog(view: FontCatalogView<'_>) -> Vec<ReaderFontItem> {
    let entries = view
        .provider
        .map(|provider| provider.catalog())
        .filter(|entries| !entries.is_empty())
        .unwrap_or_else(fallback_catalog);
    let specs = view
        .provider
        .map(|provider| provider.official_specs())
        .filter(|specs| !specs.is_empty())
        .unwrap_or_else(official_builtin_specs);
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let is_system = entry.source == "system";
            let spec = if entry.source == "builtin" {
                spec_for(&specs, &entry.logical_id)
            } else {
                None
            };
            let (downloaded, status, action_label, progress, can_delete, note) =
                status_fields(entry, view.active_id, view.progress);
            let meta = if is_system {
                "跟随系统 · 离线可用".into()
            } else if entry.source == "imported" {
                format!(
                    "用户导入 · 仅本地使用 · {}",
                    format_font_size(entry.size_bytes)
                )
            } else {
                format!("{} · {}", entry.style, format_font_size(entry.size_bytes))
            };
            let size = if entry.source == "imported" {
                format_font_size(entry.size_bytes)
            } else {
                format_font_size(entry.size_bytes)
            };
            ReaderFontItem {
                index: index as i32,
                logical_id: entry.logical_id.clone().into(),
                name: entry.display_name.clone().into(),
                meta: meta.into(),
                note: note.into(),
                is_system,
                full_name: if is_system {
                    "随操作系统提供的默认阅读字体".into()
                } else {
                    entry.family_name.clone().into()
                },
                version: spec
                    .map(|spec| spec.version.clone())
                    .unwrap_or_else(|| {
                        if is_system {
                            "跟随系统".into()
                        } else {
                            "本地导入".into()
                        }
                    })
                    .into(),
                weight: entry.style.clone().into(),
                size: size.into(),
                coverage: entry.coverage.clone().into(),
                license: entry.license_name.clone().into(),
                license_url: spec
                    .map(|spec| spec.license_url.clone())
                    .unwrap_or_else(|| "随操作系统/本地字体许可，不随本应用分发".into())
                    .into(),
                source_url: spec
                    .map(|spec| spec.download_url.clone())
                    .unwrap_or_else(|| {
                        if is_system {
                            "操作系统字体".into()
                        } else {
                            "本地导入字体".into()
                        }
                    })
                    .into(),
                download_url: spec
                    .map(|spec| spec.download_url.clone())
                    .unwrap_or_else(|| "无需下载".into())
                    .into(),
                sha256: spec
                    .map(|spec| spec.sha256.clone())
                    .unwrap_or_else(|| {
                        entry
                            .logical_id
                            .strip_prefix("imported:")
                            .unwrap_or("—")
                            .into()
                    })
                    .into(),
                detail_note: if is_system {
                    "默认字体离线可用；缺字时使用系统替代字形。".into()
                } else if entry.source == "imported" {
                    "导入字体仅在本机私有目录使用，不上传、不分发；缺字只回退系统默认。".into()
                } else {
                    "字体只影响显示，不转换文字；缺字只回退系统默认字体。".into()
                },
                downloaded,
                status: status.into(),
                action_label: action_label.into(),
                progress,
                can_delete,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_catalog_has_fixed_order_and_complete_builtin_metadata() {
        let progress = HashMap::new();
        let items = build_reader_font_catalog(FontCatalogView {
            provider: None,
            active_id: FONT_FAMILY_SYSTEM_DEFAULT,
            progress: &progress,
        });
        assert_eq!(items.len(), 4);
        assert!(items[0].is_system && items[0].downloaded);
        assert_eq!(items[0].action_label, "使用中");
        let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["系统默认", "思源宋体", "霞鹜文楷", "霞鹜文楷屏幕版"]
        );
        for item in items.iter().skip(1) {
            assert!(!item.version.is_empty());
            assert!(!item.download_url.is_empty());
            assert_eq!(item.sha256.len(), 64);
            assert_eq!(item.action_label, "下载");
            assert!(!item.downloaded);
            assert!(!item.can_delete);
        }
    }

    #[test]
    fn progress_and_imported_font_status_are_projected_from_backend() {
        let mut progress = HashMap::new();
        progress.insert("builtin:source-han-serif-cn".to_string(), (50, 100));
        let items = build_reader_font_catalog(FontCatalogView {
            provider: None,
            active_id: FONT_FAMILY_SYSTEM_DEFAULT,
            progress: &progress,
        });
        assert_eq!(items[1].action_label, "下载中…");
        assert_eq!(items[1].status, "下载中 50%");
        assert!((items[1].progress - 0.5).abs() < f32::EPSILON);
        assert_eq!(format_font_size(11_626_108), "11.1 MiB（11,626,108 B）");
    }

    #[test]
    fn active_display_is_owned_by_settings_font_family_not_stale_registry_status() {
        let progress = HashMap::new();
        let downloaded_but_inactive = FontEntry {
            logical_id: "builtin:source-han-serif-cn".into(),
            display_name: "思源宋体".into(),
            family_name: "Source Han Serif CN".into(),
            source: "builtin".into(),
            size_bytes: 11_626_108,
            style: "宋体".into(),
            coverage: "中文".into(),
            license_name: "OFL-1.1".into(),
            status: FontStatus::Active,
        };
        let (_, status, label, _, can_delete, _) = status_fields(
            &downloaded_but_inactive,
            FONT_FAMILY_SYSTEM_DEFAULT,
            &progress,
        );
        assert_eq!(status, "已下载");
        assert_eq!(label, "使用");
        assert!(can_delete);

        let (_, status, label, _, _, _) = status_fields(
            &downloaded_but_inactive,
            &downloaded_but_inactive.logical_id,
            &progress,
        );
        assert_eq!(status, "使用中");
        assert_eq!(label, "使用中");
    }
}
