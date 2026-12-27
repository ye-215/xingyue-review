# GAP-001 修复复核 · Host-B 真实 UI 交互记录（VS-02 正常路径）

- 日期：2026-12-27
- 被测提交：`abb2c044259c7944fee28dae3fba0795243f12e6`（`origin/task/gap001-settings-rollback`，代码提交 `de83f83`）
- 二进制：`apps/reader-desktop/target/debug/xingyue-reader-desktop`（`cargo build --offline -j 1` 构建，EXIT=0，日志 `remote-gap001-b-b9-ui-build.txt`）
- 显示：`Xvfb :99 -screen 0 1600x1000x24 -nolisten tcp` + `openbox`；窗口 `0x400003 "星阅"`，客户区 1280×800；`WM_NORMAL_HINTS` 最小 720×520（`xprop` 实测）
- 数据目录：`/tmp/gap001-ui-data`（全新隔离目录，未触碰真实用户数据）
- 基线状态：新库 `schema_migrations` 1–11（schema v11，无 0012+）；书架已有「星阅示例书」（3 章）

## 1. 操作步骤与结果

| 步骤 | 操作 | 观察 / DB 结果 | 截图 |
|---:|---|---|---|
| 1 | 启动桌面壳，进入书架 | 窗口正常映射；stderr 仅无 DBus 提示 | `01_shelf_initial.png` |
| 2 | 点击「星阅示例书」 | 打开第一章第 1 页（1/2 页），`read_progress` 仍为空 | `02_reader_open.png` |
| 3 | 点击正文中央 | 顶部工具栏与底部操作栏显示（与既有语义一致） | `03_reader_chrome.png` |
| 4 | 点击底部齿轮 | 打开「设置」首页；5 个入口 + 恢复默认 + 既有诚实说明 | `10_settings_home.png` |
| 5 | 打开「阅读主题」 | 显示米白/护眼/墨夜/豆沙 | `11_theme_page.png` |
| 6 | 点击「豆沙」 | 正文即时变暖粉底；`reading_theme="bean"` 落库 | `12_theme_bean.png` |
| 7 | 返回并打开「字体」 | 显示系统默认与内置字体 | `13_font_page.png` |
| 8 | 点击思源宋体下载 | 进入下载中状态；随后自动下载并应用 | `14_font_downloading.png`、`15_font_downloaded.png` |
| 9 | 检查字体落盘 | `fonts.json` active=`builtin:source-han-serif-cn`；OTF 11,626,108 字节，SHA-256 `3754ea66…753c5d`；`font_family="builtin:source-han-serif-cn"` | — |
| 10 | 返回并打开「排版」 | 显示字号 A-/A+、字间距/行间距/段落间距滑杆、缩进、对齐、页边距、预览说明 | `16_layout_page.png` |
| 11 | 点击字号 A+ | 17→18px，正文字号即时变大并重排；`font_size_px=18.0` | `17_layout_fontsize.png` |
| 12 | 点击字间距滑杆 | 重排立即生效；`letter_spacing_em=0.45999998`（0.46em） | `18_layout_letter.png` |
| 13 | 点击行间距滑杆 | `line_height=2.8000002`（2.80） | — |
| 14 | 点击段落间距滑杆 | `paragraph_spacing_em=2.2`（2.20em） | — |
| 15 | 点击首行缩进开关 | 2 字→不缩进；`first_line_indent_em=0.0`；页数随新排版变化（1/7 页） | `19_layout_changes.png` |
| 16 | 返回并打开「简繁设置」；先开转换再选繁体 | 正文即时转为繁体；`script_convert=true`、`script_mode="traditional"` | `20_script_page.png`、`21_script_convert_on.png`、`22_script_traditional.png` |
| 17 | 返回并打开「翻页模式」 | 显示覆盖/左右滑动/上下滚动与自动翻页预览说明 | `23_page_turn_page.png` |
| 18 | 选择「左右滑动」 | `page_turn_mode="slide"` 落库 | `24_turn_slide.png` |
| 19 | 选择「上下滚动」 | 正文切换为连续滚动排版/滚动条；`page_turn_mode="scroll"` 落库 | `25_turn_scroll.png` |
| 20 | 关闭设置浮层，在正文区域滚轮向下 9 次并等待节流落盘 | 底栏显示「本章 24.8% · 字符 325 / 1310」；`read_progress=(chapter_index=0, offset=315)` | `26_scroll_after_wheel.png` |
| 21 | `kill -TERM` 桌面壳后同数据目录重启 | 重启后重新打开示例书：仍为豆沙主题、思源宋体、18px、字距 0.46、行距 2.80、段距 2.20、不缩进、繁体+转换、上下滚动；滚动位置仍为 `read_progress=(0,315)`，底栏「本章 24.0% · 字符 315 / 1310」 | `27_restart_shelf.png`、`28_restart_reader_scroll.png` |

最终 DB 快照：`remote-gap001-b-final-db-state.txt`；字体与 stderr 记录：`remote-gap001-b-font-and-app-log.txt`。

最终 `app_settings["reader.settings"]`：

```json
{
  "first_line_indent_em": 0.0,
  "font_family": "builtin:source-han-serif-cn",
  "font_size_px": 18.0,
  "letter_spacing_em": 0.45999998,
  "line_height": 2.8000002,
  "page_turn_mode": "scroll",
  "paragraph_spacing_em": 2.2,
  "reading_theme": "bean",
  "script_convert": true,
  "script_mode": "traditional"
}
```

## 2. 结论（正常路径）

- 字号、字距、行距、段距、首行缩进、简繁转换、阅读主题（豆沙）、字体切换（思源宋体下载并应用）、翻页模式（覆盖→左右滑动→上下滚动）均即时生效并触发重排，成功写入 `app_settings["reader.settings"]`。
- 完全重启桌面壳后全部设置保持，滚动进度/位置保持；未观察到设置项错位、重排异常、错误提示条或崩溃。
- 桌面壳仅有无 DBus 环境提示：`Error watching for xdg desktop settings: Failed to connect to address unix:path=/run/user/0/bus: No such file or directory (os error 2)`，不影响交互。

## 3. GAP-001 失败/回滚态 UI（未自然触发，如实记录）

**未在真实 UI 中触发重排失败，未伪造失败截图。**

原因与核查：

1. 当前 UI 操作无法使 `ReaderSettings::layout_spec()` 生成非法布局参数：所有设置项在 Feature 层规整并在滑杆/按钮范围内取值，字号/字距/行距/段距/缩进/简繁/主题/字体/翻页模式均通过校验。
2. `LayoutOptions::validate` 失败条件为视口非正/非有限、边距为负或视口减边距后内容区 ≤0；真实窗口由 Slint `min-width: 720px`、`min-height: 520px` 约束（`xprop WM_NORMAL_HINTS` 实测 720×520），正常路径视口始终满足正内容区。
3. 生产二进制无测试注入开关；约束禁止修改代码/UI 注入失败。因此未尝试破坏数据或篡改运行态来制造失败。
4. 失败回滚与错误文案由同分支自动化测试覆盖：
   - `cargo test -p xy-reader-app --test c_reading_settings_rollback`：1 passed（真实 `viewport=0x0` 触发 `apply_settings` 失败，验证 `current`、Reader、DB 回滚，页码/偏移不变，重启保持旧值，恢复视口后成功路径正常）；
   - `cargo test -p xy-reader-app --lib`：3 项 `features::settings::rollback_tests`（回滚恢复 current/仓储、`mark_applied` 仅成功后推进、回滚保存失败保留 current 并记「回滚保存失败」）；
   - 桌面壳测试 3 项 `bindings::settings::tests`：回滚成功文案「排版失败，已回滚阅读设置」、回滚保存失败文案「排版失败，回滚阅读设置失败：…」、成功路径错误投影保持。

## 4. 观察项（仅记录，不修复）

- 顶栏返回箭头在 chrome 可见时仍为先收起工具栏（与本轮前既有语义一致，不属本次改动范围）。
- 滚动模式仍为节流保存（末次滚轮后等待并补一次滚轮触发落盘，DB 记录一致）。
