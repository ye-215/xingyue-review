# Host-B 真实 UI 交互记录（Xvfb :99 + openbox，隔离数据目录）

- 运行二进制：`apps/reader-desktop/target/debug/xingyue-reader-desktop`（`cargo build --offline -j 1` EXIT=0，11 行既有 Slint 告警）
- 数据目录：`XINGYUE_DESKTOP_DATA_DIR=/tmp/ui-audit-b-data`（隔离夹具目录，不写生产数据）
- 显示：宿主 `DISPLAY=:0` 无 X server；自行启动 `Xvfb :99 -screen 0 1600x1000x24 -nolisten tcp` + `openbox`，窗口 `0x400003 "星阅"` 客户区 1280×800
- 截图：`docs/test/evidence/ui-backend-audit-20261227/host-b/screenshots/`（`import -window 0x400003`）

## A. VS-01 阅读续读

| 步骤 | 操作 | 结果与证据 |
|---|---|---|
| 1 | 初始启动，查看书架与 DB | `screenshots/01_shelf_initial.png`；DB `books=星阅示例书`、`chapters=3`、`read_progress=[]` |
| 2 | 点击示例书打开 | `screenshots/02_reader_open_ch1.png`；无进度从「第一章 初见星阅」第 1 页打开，打开后 `read_progress` 仍为空（翻页/退出才保存） |
| 3 | 点击正文右侧分区翻下一页 | 截图 `screenshots/04_reader_next_page.png`；DB `chapter_index=0, chapter_offset=651` |
| 4 | 点击底栏「下一章」 | 截图 `screenshots/05_reader_next_chapter.png`；DB `chapter_index=1, chapter_offset=0, chapter_title=第二章 翻页与续读` |
| 5 | 在第二章再翻一页 | 截图 `screenshots/06_ch2_page2.png`（第 2/2 页）；DB `chapter_index=1, chapter_offset=651` |
| 6 | 点击顶栏返回箭头 | 观察：箭头在 chrome 可见时调用 `reader_back`，按 `XY-ARCH-008` 返回语义先收起 chrome（页面与 DB 不变）；再点正文左侧分区会误翻上一页（自动化曾触发 offset=0，已重新翻回 651）。退出改用 Esc/返回键流程：连续 Esc 依次收起 chrome → toast「再按一次返回书架」→ 回书架 |
| 7 | Esc 退出回书架 | `screenshots/09_reader_escape_armed.png`（toast）、`screenshots/10_shelf_after_exit.png`（书架）；DB `chapter_index=1, offset=651` |
| 8 | 重新点击示例书 | 截图 `screenshots/11_reopen_after_exit.png`；DB 仍 `(1,651)`，界面回到第二章第 2 页 |
| 9 | 完全重启桌面壳后打开示例书 | 进程终止后同数据目录重启；`screenshots/12_restart_shelf.png`、`screenshots/13_restart_reopen_ch2p2.png`；DB `(1,651)`，恢复第二章第 2 页 |
| 10 | 阅读页 ⋮ → 离线缓存 → 清理章节缓存 → 清理确认 | `screenshots/14_reader_more_menu.png`、`15_cache_sheet.png`（章节缓存 2 项约 7.3 KB，当前章已缓存）、`16_cache_clear_confirm.png`、`17_cache_cleared.png`；清理后 DB `content_cache_entries=0`、`cache/chapters/` 为空，`read_progress` 仍 `(1,651)` 且缓存浮层当前章显示未缓存 |
| 11 | 清缓存后退出并重进 | `screenshots/22_shelf_after_clear.png`、`23_reopen_after_clear_page2.png`；DB `read_progress=(1,651)`，重进后重新写入 `content_cache_entries=1`（3750 字节）并回到第二章第 2 页 |

结论：VS-01 的真实 UI 续读链路（首开第 1 章 → 翻页/切章 → 返回书架 → 重进 → 完全重启 → 清缓存后重进）本机实测通过。

## B. VS-02 基础阅读设置

初始 `reader.settings` 不存在（全部默认值：17px / system-default / 1.6 / 0.5 / 2.0 / 0.0 / simplified+convert off / cover / paper）。

| 步骤 | 操作 | 结果与证据 |
|---|---|---|
| 1 | 打开阅读设置抽屉首页 | `screenshots/30_settings_home.png`：5 入口（阅读主题/字体/排版/简繁设置/翻页模式）+ 恢复默认 + 关闭；底部说明「字体、主题、字号、字距、行距、段距、缩进与简繁设置即时生效并保存在本机；对齐、页边距与自动翻页当前为界面预览。」 |
| 2 | 阅读主题 → 豆沙 | `screenshots/32_theme_bean.png`：背景即时变豆沙暖粉，toast「已切换阅读主题：豆沙」；DB `reading_theme="bean"` |
| 3 | 字体 → 下载思源宋体 | `screenshots/34_font_downloading.png`：下载成功并自动应用（toast「已下载并应用字体「思源宋体」」），正文即时变为宋体；DB `font_family="builtin:source-han-serif-cn"` |
| 4 | 排版 → A+ | 17→18px；DB `font_size_px=18.0`；`screenshots/36_layout_fontsize.png` |
| 5 | 排版 → 字距滑杆 | 0.00→0.33em；DB `letter_spacing_em=0.32999998` |
| 6 | 排版 → 行距滑杆 | 1.60→2.30；DB `line_height=2.3000002` |
| 7 | 排版 → 段落间距滑杆 | 0.50→2.00em；DB `paragraph_spacing_em=2.0` |
| 8 | 排版 → 首行缩进开关 | 2.0→0.0em（不缩进）；DB `first_line_indent_em=0.0`；`screenshots/37_layout_changes.png` 显示正文即时重排为第 3/6 页 |
| 9 | 排版 → 对齐方式「居中」+ 页边距正文「上」+ | 「居中」本地高亮、页边距 28→29；`screenshots/38_layout_preview_controls.png`、`39_margin_preview_plus.png`；DB `reader.settings` 完全未变；界面注明「页边距当前为界面预览，暂不改变实际排版。」「部分排版参数为界面预览，实际排版接线见 XY-PLAN-015 Phase 6+」 |
| 10 | 简繁设置 → 开启繁简转换 + 繁体 | DB `script_convert=true, script_mode="traditional"`；输入正文即时显示繁体（頁碼/閱讀/驗證/目錄/載）；`screenshots/40_script_page.png`、`41_script_convert_on.png`、`42_script_traditional_convert.png` |
| 11 | 翻页模式 → 自动翻页开关 | toast「自动翻页为界面预览，尚未接入真实翻页」；DB 未变；`screenshots/44_auto_turn_preview.png` |
| 12 | 翻页模式切换（覆盖翻页→左右滑动→上下滚动） | `覆盖翻页→左右滑动` DB `page_turn_mode="slide"`（`48_turn_slide.png`）；`左右滑动→上下滚动` DB `page_turn_mode="scroll"`（`49_turn_scroll_final.png`） |
| 13 | 上下滚动模式实际滚动 | 底栏变为「本章 49.7% · 字符 651 / 1310」并出现右侧滚动条（`45_scroll_mode.png`）；滚轮滚动 6 次后 DB `chapter_offset=879`、截图显示 74.4%/975（`46_scroll_after_wheel.png`）；再滚 1 次触发节流保存至 `offset=981`（`47_scroll_saved.png`） |
| 14 | 关闭并完全重启桌面壳后打开示例书 | DB 设置保留全部值；`screenshots/50_restart_settings_shelf.png`、`51_restart_settings_reader.png`：豆沙底、宋体、繁体、大字号/大间距、上下滚动模式（底栏「本章 74.9% · 字符 981 / 1310」）与进度保持一致 |

## C. 观察项与边界（未注入代码/未修）

- `GAP-001`（设置保存成功后重排失败时的回滚缺陷）本轮未自然触发，未人为注入失败，按主机 A 登记保留。
- 设置操作期间未观察到错误提示条；所有上述已接线项均即时生效并写入 `app_settings["reader.settings"]`，重启保持。
- 对齐方式、页边距、自动翻页为本地预览：点击仅改变界面本地状态与 toast，不写 DB，界面有明确预览文案，无伪造后端成功态。
- 顶栏返回箭头在 chrome 可见时只收起工具栏（与文档「返回键先关工具栏」语义一致）；随后退出使用 Esc/返回键流程（先 toast 再按一次回书架）。如需单击箭头直接回书架，需主机 A 结合 `XY-ARCH-008` 确认口径。
- 滚动模式滚轮保存为 400ms 节流：最后一次滚动后若停留在页面需再触发一次滚动/拖动结束/滚动条释放/退出阅读才会落盘；本轮重启前最后一次滚动已落盘为 981。
