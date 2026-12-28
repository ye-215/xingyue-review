//! 字体目录元数据与官方清单（XY-PLAN-015 §5.4）。

use serde::{Deserialize, Serialize};

/// 单个可下载内置字体的来源与校验清单。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltinFontSpec {
    pub logical_id: String,
    pub display_name: String,
    pub family_name: String,
    pub version: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub download_url: String,
    pub license_url: String,
    pub license_name: String,
    pub style: String,
    pub coverage: String,
    #[serde(default)]
    pub mirrors: Vec<String>,
}

/// 公开状态（§5.4：`not_downloaded / downloading / ready / active / failed`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FontStatus {
    NotDownloaded,
    Downloading,
    Ready,
    Active,
    Failed { message: String },
}

/// 字体目录条目：供设置 UI/诊断读取，不暴露文件系统路径或 URL。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontEntry {
    pub logical_id: String,
    pub display_name: String,
    pub family_name: String,
    pub source: String,
    pub size_bytes: u64,
    pub style: String,
    pub coverage: String,
    pub license_name: String,
    pub status: FontStatus,
}

/// 内置 OFL 1.1 许可证文本兜底（仅许可证文本，不内置字体文件；在线许可证失败不阻断安装）。
pub fn builtin_license_text() -> &'static str {
    "SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007\n\n\
This font software is licensed under the SIL Open Font License, Version 1.1.\n\
The font software may be used, studied, modified and redistributed freely as long as\n\
it is not sold by itself. The font software may be bundled, redistributed and/or sold\n\
with any software, provided that each copy contains the above copyright notice and\n\
this license. The full license text is available at https://openfontlicense.org.\n"
}

/// 官方三款按需下载字体清单（与 XY-PLAN-015 §5.4 一致；不随包内置）。
pub fn official_builtin_specs() -> Vec<BuiltinFontSpec> {
    vec![
        BuiltinFontSpec {
            logical_id: "builtin:source-han-serif-cn".into(),
            display_name: "思源宋体".into(),
            family_name: "Source Han Serif CN".into(),
            version: "2.003R".into(),
            filename: "SourceHanSerifCN-Regular.otf".into(),
            size_bytes: 11_626_108,
            sha256: "3754ea669c530e2473354f8f6d9f79680a44d7e26ec7d00eeabee4a7e0753c5d".into(),
            download_url:
                "https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/SubsetOTF/CN/SourceHanSerifCN-Regular.otf"
                    .into(),
            license_url:
                "https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/LICENSE.txt"
                    .into(),
            license_name: "SIL OFL 1.1".into(),
            style: "Regular 400".into(),
            coverage: "GB 18030-2022 实现级别 2 · 含常用繁体".into(),
            mirrors: vec![
                "https://cdn.jsdelivr.net/gh/adobe-fonts/source-han-serif@release/SubsetOTF/CN/SourceHanSerifCN-Regular.otf".into(),
            ],
        },
        BuiltinFontSpec {
            logical_id: "builtin:lxgw-wenkai-gb".into(),
            display_name: "霞鹜文楷".into(),
            family_name: "LXGW WenKai GB".into(),
            version: "1.530".into(),
            filename: "LXGWWenKaiGB-Regular.ttf".into(),
            size_bytes: 26_170_696,
            sha256: "5561d48097d92e5ab99fe7b1459d381bbcdff533bfc479207b089c6860c3990e".into(),
            download_url:
                "https://github.com/lxgw/LxgwWenkaiGB/releases/download/v1.530/LXGWWenKaiGB-Regular.ttf"
                    .into(),
            license_url: "https://raw.githubusercontent.com/lxgw/LxgwWenkaiGB/main/OFL.txt".into(),
            license_name: "SIL OFL 1.1".into(),
            style: "Regular 400".into(),
            coverage: "GB 18030-2022 实现级别 2 · 含常用繁体".into(),
            mirrors: vec![],
        },
        BuiltinFontSpec {
            logical_id: "builtin:lxgw-wenkai-gb-screen".into(),
            display_name: "霞鹜文楷屏幕版".into(),
            family_name: "LXGW WenKai GB Screen".into(),
            version: "1.530".into(),
            filename: "LXGWWenKaiGBScreen.ttf".into(),
            size_bytes: 26_456_786,
            sha256: "0df4009ac9dce6eb3b8cb4c4e90de67bb9745e8992a255c03a58dd5fe3f1e503".into(),
            download_url:
                "https://github.com/lxgw/LxgwWenKai-Screen/releases/download/v1.530/LXGWWenKaiGBScreen.ttf"
                    .into(),
            license_url:
                "https://raw.githubusercontent.com/lxgw/LxgwWenKai-Screen/main/OFL.txt".into(),
            license_name: "SIL OFL 1.1".into(),
            style: "Regular 400".into(),
            coverage: "GB 18030-2022 实现级别 2 · 含常用繁体；屏幕阅读优化版".into(),
            mirrors: vec![],
        },
    ]
}
