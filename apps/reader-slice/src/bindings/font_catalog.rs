//! 阅读字体目录投影（UI 系列 XY-IMPL-041）：名称、版本、URL、SHA-256 由 Rust 注入，
//! 不在 Slint 中硬编码；按需下载/导入等真实后端接线由 XY-PLAN-015 Phase 6 单独提交。

use slint::{ComponentHandle, ModelRc, VecModel};
use xy_reader_model::FONT_FAMILY_SYSTEM_DEFAULT;
use xy_reader_platform::{official_builtin_specs, BuiltinFontSpec, FontEntry, FontStatus};

use crate::{ReaderFontItem, ReaderSliceWindow, ReaderUi};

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

fn static_catalog() -> Vec<FontEntry> {
    let mut entries = vec![FontEntry {
        logical_id: FONT_FAMILY_SYSTEM_DEFAULT.into(),
        display_name: "系统默认".into(),
        family_name: "系统默认".into(),
        source: "system".into(),
        size_bytes: 0,
        style: "跟随系统".into(),
        coverage: "由系统默认中文字体决定；离线可用".into(),
        license_name: "系统字体许可".into(),
        status: FontStatus::Ready,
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

pub(crate) fn build_reader_font_catalog(active_id: &str) -> Vec<ReaderFontItem> {
    let entries = static_catalog();
    let specs = official_builtin_specs();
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
            let is_active = entry.logical_id == active_id;
            let downloaded = is_system || is_active;
            let action_label = if is_active {
                "使用中"
            } else if is_system {
                "使用"
            } else {
                "下载"
            };
            let status = if downloaded { "已安装" } else { "未下载" };
            let note = if is_system {
                "离线可用"
            } else {
                "按需下载 · 不随安装包分发"
            };
            let meta = if is_system {
                "跟随系统 · 离线可用".into()
            } else {
                format!("{} · {}", entry.style, format_font_size(entry.size_bytes))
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
                    .unwrap_or_else(|| "跟随系统".into())
                    .into(),
                weight: entry.style.clone().into(),
                size: format_font_size(entry.size_bytes).into(),
                coverage: entry.coverage.clone().into(),
                license: entry.license_name.clone().into(),
                license_url: spec
                    .map(|spec| spec.license_url.clone())
                    .unwrap_or_else(|| "随操作系统字体许可".into())
                    .into(),
                source_url: spec
                    .map(|spec| spec.download_url.clone())
                    .unwrap_or_else(|| "操作系统字体".into())
                    .into(),
                download_url: spec
                    .map(|spec| spec.download_url.clone())
                    .unwrap_or_else(|| "无需下载".into())
                    .into(),
                sha256: spec.map(|spec| spec.sha256.clone()).unwrap_or_else(|| "—".into()).into(),
                detail_note: if is_system {
                    "默认字体离线可用；缺字时使用系统替代字形。".into()
                } else {
                    "字体只影响显示，不转换文字；缺字只回退系统默认字体。".into()
                },
                downloaded,
                status: status.into(),
                action_label: action_label.into(),
                progress: 0.0,
                can_delete: false,
            }
        })
        .collect()
}

/// 启动/设置提交后把字体目录与当前选中项投影到 ReaderUi。
pub(crate) fn install_font_catalog(window: &ReaderSliceWindow, active_id: &str) {
    let items = build_reader_font_catalog(active_id);
    let choice = items
        .iter()
        .find(|item| item.logical_id.as_str() == active_id)
        .map(|item| item.index)
        .unwrap_or(0);
    let ui = window.global::<ReaderUi>();
    ui.set_reader_fonts(ModelRc::new(VecModel::from(items)));
    ui.set_reader_font_choice(choice);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_fixed_order_and_complete_builtin_metadata() {
        let items = build_reader_font_catalog(FONT_FAMILY_SYSTEM_DEFAULT);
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
        }
    }

    #[test]
    fn format_font_size_keeps_binary_units() {
        assert_eq!(format_font_size(11_626_108), "11.1 MiB（11,626,108 B）");
    }
}
