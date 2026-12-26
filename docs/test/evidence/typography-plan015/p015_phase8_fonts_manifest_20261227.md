# XY-PLAN-015 三款内置字体清单、许可与 SHA-256 归档（2026-12-27）

> 来源：`crates/xy-reader-platform/src/fonts/spec.rs` 官方规格 + `p015_phase6_font_live_20261226.txt` 真机联网安装记录。三款字体均**不随安装包内置**，由用户在字体设置中按需下载；下载后校验大小与 SHA-256，并保存 OFL 许可证文件。默认字体为系统默认字体（`system-default`，离线可用、唯一缺字回退目标）。

| 字体 | 逻辑 ID | 文件大小（字节） | SHA-256 | 许可 | 下载 URL |
|---|---|---:|---|---|---|
| 思源宋体 CN 地区子集 | `builtin:source-han-serif-cn` | 11,626,108 | `3754ea669c530e2473354f8f6d9f79680a44d7e26ec7d00eeabee4a7e0753c5d` | SIL OFL 1.1 | https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/SubsetOTF/CN/SourceHanSerifCN-Regular.otf |
| 霞鹜文楷 GB | `builtin:lxgw-wenkai-gb` | 26,170,696 | `5561d48097d92e5ab99fe7b1459d381bbcdff533bfc479207b089c6860c3990e` | SIL OFL 1.1 | https://github.com/lxgw/LxgwWenkaiGB/releases/download/v1.530/LXGWWenKaiGB-Regular.ttf |
| 霞鹜文楷屏幕版 GB | `builtin:lxgw-wenkai-gb-screen` | 26,456,786 | `0df4009ac9dce6eb3b8cb4c4e90de67bb9745e8992a255c03a58dd5fe3f1e503` | SIL OFL 1.1 | https://github.com/lxgw/LxgwWenKai-Screen/releases/download/v1.530/LXGWWenKaiGBScreen.ttf |

## 许可证归档 URL

| 字体 | 许可证 URL |
|---|---|
| 思源宋体 CN | https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/LICENSE.txt |
| 霞鹜文楷 GB | https://raw.githubusercontent.com/lxgw/LxgwWenkaiGB/main/OFL.txt |
| 霞鹜文楷屏幕版 GB | https://raw.githubusercontent.com/lxgw/LxgwWenKai-Screen/main/OFL.txt |

## 校验与安装口径

- 下载上限 64 MiB；先写 `.part` 临时文件，大小/SHA-256/OFL 许可证非空校验通过后原子落盘；失败记录失败状态可重试且不落为已安装。
- 许可证可在字体详情查看；字体下载后重启仍可用（`REOPEN_OK` 3/3，`fonts_json=true`，`license_files=3`）。
- 导入字体：`.ttf/.otf` ≤ 50 MiB，仅本地使用、不上传不分发、无授权提示；当前字体不可删除，删除其他字体回退系统默认且不丢阅读进度。
- 证据：`docs/test/evidence/typography-plan015/p015_phase6_font_live_20261226.txt`。
