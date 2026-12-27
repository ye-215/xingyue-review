# 星阅 UI 后端闭环排查 · Host-B 回传（`task/ui-backend-audit-b`）

| 字段 | 内容 |
|---|---|
| 任务 | `XY-PLAN-017` Host-B：完整桌面壳/全量测试、真实 UI 交互复核与受限项登记 |
| 基线 | `origin/main` = `2274661b23cdd8d1eb94c2293cc8d0f67eefb596`（提交信息注明代码事实等价 `61f9e3a`） |
| 分支 | `task/ui-backend-audit-b`（仅推送本分支；未修改/推送 main，未 force push，未重写已有提交，未创建/推送 tag） |
| 提交号 | 本报告所在唯一提交（`git rev-parse HEAD`；基线 `2274661`） |
| 范围 | 只读排查、测试与证据回传；未改业务代码、UI、schema；未做 VS-03～VS-21 全切片审计 |
| 证据目录 | `docs/test/evidence/ui-backend-audit-20261227/host-b/`（`logs/` + `screenshots/`） |

## 1. 环境自检（先记录再执行）

原始记录：`host-b/logs/00_environment.txt`、`host-b/logs/01_display_capability.txt`。

| 项目 | 实测结果 |
|---|---|
| CPU / 内存 / Swap / 磁盘 | 5 vCPU（AMD EPYC 9K65），Mem 8.2 GiB（cgroup limit 8 GiB），**Swap 0 B（无 swap）**，根分区 125G / 可用 94G |
| 系统 / 工具链 | Ubuntu 24.04.5 LTS（kernel 6.6.69），rustc/cargo 1.99.1，Python 3.11.1 |
| 显示环境 | 宿主 `DISPLAY=:0` 实测 `xdpyinfo: unable to open display ":0"`、`/tmp/.X11-unix` 不存在；**本机自行启动 `Xvfb :99 -screen 0 1600x1000x24 -nolisten tcp` + `openbox` 成功**，`DISPLAY=:99 xdpyinfo` EXIT=0，窗口 `0x400003 "星阅"`（`xingyue-reader-desktop`）客户区 1280×800，`xdotool`/`import`/`xwininfo` 可用 → **真实 UI 交互可执行** |
| Android NDK | `ANDROID_NDK_HOME`/`ANDROID_HOME` 未设置，无 `/opt/android*`、`/opt/ndk*`、`/root/Android`；`rustup target list --installed` 仅 `x86_64-unknown-linux-gnu`，无 `aarch64-linux-android` → **B3 未执行（环境受限）**，见 `b3_android.txt` |
| 私有语料 | `corpus/private/unique.json` 不存在 → **B4 未执行（环境受限）**，探针 `python3 tools/engine_fixture.py --check` EXIT=2，见 `b4_fixture.txt` |

## 2. B1 全量/定向测试与门禁（每条命令与退出码）

日志均在 `host-b/logs/`，原始输出含 `$ 命令` 与 `EXIT=` 行。

| 命令 | 退出码 | 真实结果 | 日志 |
|---|---|---|---|
| `cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | 0 | **12 passed / 0 failed / 0 ignored** | `b1_1_c_reading_resume.txt` |
| `(cd apps/reader-desktop && cargo test --offline -j 1)` | 0 | **24 passed / 0 failed / 2 ignored** | `b1_2_desktop_test.txt` |
| `cargo test -p xy-doctor --offline -j 1` | 0 | **7 passed / 0 failed / 0 ignored** | `b1_3_doctor_test.txt` |
| `cargo test --workspace --no-fail-fast --offline -j 1` | 101 | 88 个测试目标：**402 passed / 1 failed / 0 ignored**；唯一失败 `xy-reader-app` 的 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（root 忽略 `chmod 0o555`） | `b1_4_workspace_test.txt` |
| `su -s /bin/bash nobody -c '<同一 e_basic_maintenance 测试二进制>'` | 0 | **7 passed / 0 failed / 0 ignored**（同一二进制复验，未改代码/测试） | `b1_4_without_root_e_basic_maintenance.txt` |
| `cargo fmt --all -- --check` | 0 | 通过 | `b1_5_fmt.txt` |
| `(cd apps/reader-desktop && cargo fmt -- --check)` | 0 | 通过 | `b1_5_fmt.txt` |
| `(cd apps/xy-doctor && cargo fmt -- --check)` | 0 | 通过 | `b1_5_fmt.txt` |
| `python3 tools/ui_gate.py` | 0 | `ui_gate: app.slint=741 行；errors=0 warnings=0` | `b1_6_ui_gate.txt` |
| `python3 tools/engine_gate.py` | 0 | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`；`errors=0 warnings=0` | `b1_7_engine_gate.txt` |
| `(cd apps/reader-desktop && cargo build --offline -j 1)` | 0 | EXIT=0；仅 11 行既有 Slint `ReaderPage.slint:49 ReaderAction` 未使用告警（base 既有，未修改 UI） | `build_desktop.txt` |
| `python3 tools/engine_fixture.py --check` | 2 | 缺少私有语料 `corpus/private/unique.json`（B4 受限） | `b4_fixture.txt` |

**根全量测试补充说明**：`402 passed + 1 failed = 403`；失败目标在 `nobody` 下 7/7 通过（包含该用例本身），即有效合计 403 passed / 0 failed。测试未改动。

## 3. B2 真实 UI 交互与持久化（Xvfb + openbox，隔离数据目录 `/tmp/ui-audit-b-data`）

详细步骤、DB 前后值与截图索引见 `host-b/logs/02_ui_interaction.md`；最终 DB 快照见 `03_final_db_state.txt`；字体落盘见 `04_font_state.txt`。共 **41 张真实截图** 存于 `host-b/screenshots/`。

### 3.1 VS-01 阅读续读（全部实测通过）

- 初始无进度：打开示例书从「第一章 初见星阅」第 1 页开始（`02_reader_open_ch1.png`；打开后 `read_progress` 仍为空，翻页才写进度）。
- 翻页与切章：翻页后 `chapter_index=0, chapter_offset=651`（`04_reader_next_page.png`）；点击「下一章」后 `chapter_index=1, offset=0`（`05_reader_next_chapter.png`）；再翻一页 `chapter_index=1, offset=651`（`06_ch2_page2.png`）。
- 返回书架后重进：Esc/返回键流程退出（`09_reader_escape_armed.png`、`10_shelf_after_exit.png`），重开回到第二章第 2 页，DB `(1,651)`（`11_reopen_after_exit.png`）。
- 完全重启桌面壳：终止进程、同数据目录重启后打开示例书，仍为第二章第 2 页，DB `(1,651)`（`12_restart_shelf.png`、`13_restart_reopen_ch2p2.png`）。
- 清正文缓存：阅读页 ⋮ → 离线缓存（2 项约 7.3 KB）→ 清理章节缓存 → 二次确认（`14`～`16`）；清理后 `content_cache_entries=0`、`cache/chapters/` 为空，`read_progress` 仍 `(1,651)`（`17_cache_cleared.png`）；退出重进后进度仍 `(1,651)`、正文重新加载并重新写入缓存 1 条 3750 字节、回到第二章第 2 页（`20`～`23`、`23_reopen_after_clear_page2.png`）。

### 3.2 VS-02 基础阅读设置（全部实测通过）

- 设置首页：5 入口 + 恢复默认 + 明示「字体、主题、字号、字距、行距、段距、缩进与简繁设置即时生效并保存在本机；对齐、页边距与自动翻页当前为界面预览。」（`30_settings_home.png`）。
- 即时生效并写入 `app_settings["reader.settings"]`：
  - 豆沙主题：`reading_theme="bean"`，阅读页即时变暖粉底并 toast（`32_theme_bean.png`）；
  - 字体切换：UI 下载思源宋体成功并自动应用，`font_family="builtin:source-han-serif-cn"`，正文即时变宋体（`33_font_page.png`、`34_font_downloading.png`；落盘 11,626,108 字节，SHA-256 `3754ea66…753c5d`）；
  - 字号 A+ → 18.0px（`font_size_px=18.0`，`36_layout_fontsize.png`）；
  - 字距滑杆 → 0.33em（`letter_spacing_em=0.32999998`）；
  - 行距滑杆 → 2.30（`line_height=2.3000002`）；
  - 段落间距滑杆 → 2.00em（`paragraph_spacing_em=2.0`）；
  - 首行缩进开关 → 不缩进（`first_line_indent_em=0.0`）；正文即时重排为第 3/6 页（`37_layout_changes.png`）；
  - 简繁转换：`script_convert=true` + 繁体 `script_mode="traditional"`，正文即时出现繁体（頁碼/閱讀/驗證/目錄/載，`40`～`42`）；
  - 翻页模式：覆盖→左右滑动 `page_turn_mode="slide"`→上下滚动 `"scroll"`（`48`、`49`）；上下滚动实际可用，底栏显示「本章 49.7% · 字符 651 / 1310」并出现滚动条（`45_scroll_mode.png`），滚轮后偏移保存（`46`、`47`）。
- 仅本地预览（未写后端，界面诚实说明）：对齐方式（居中高亮）、正文/页眉/页脚页边距（「上」28→29）、自动翻页开关（toast「自动翻页为界面预览，尚未接入真实翻页」）；操作前后 `reader.settings` 完全一致（`38_layout_preview_controls.png`、`39_margin_preview_plus.png`、`44_auto_turn_preview.png`）。
- 重启保持：完全重启后设置全部保留（18px / 思源宋体 / 行距 2.30 / 段距 2.0 / 不缩进 / 字距 0.33 / 繁体+转换 / 豆沙 / 上下滚动），进度 `(1,981)` 与滚动底栏「本章 74.9% · 字符 981 / 1310」一致（`50_restart_settings_shelf.png`、`51_restart_settings_reader.png`）。
- 错误提示：设置操作期间未出现错误提示条；未人为注入失败。**GAP-001 未自然触发**，未修改代码，按主机 A 登记保留。

### 3.3 观察项（仅记录，不修复）

- 顶栏返回箭头在 chrome 可见时按 `XY-ARCH-008` 返回语义先收起工具栏（页面与 DB 不变）；再退出需走 Esc/返回键流程（收起 chrome → toast「再按一次返回书架」→ 回书架）。自动化中曾因再次点击正文左侧分区触发上一页（offset 651→0），随后已翻回并重新做清缓存验证；此属 GUI 返回语义与操作路径观察，供主机 A 判断是否需要额外提示。
- 滚动模式为 400ms 节流保存：最后停住时需再触发一次滚动/拖动结束/滚动条释放/退出阅读才会落盘最后一次偏移；本轮重启前最后一次滚动已落盘为 981。
- 首次启动应用 stderr 仅有环境提示：`Error watching for xdg desktop settings: Failed to connect to address unix:path=/run/user/0/bus: No such file or directory (os error 2)`（无 DBus 会话，不影响窗口与交互）。

## 4. 报错原文摘要（全部真实输出）

1. 宿主显示：
   `xdpyinfo: unable to open display ":0".`（EXIT=1；随后自建 Xvfb :99 成功）
2. 根全量测试唯一失败：
   `thread 'restore_succeeds_with_warning_when_cache_clear_fails' panicked at crates/xy-reader-app/tests/e_basic_maintenance.rs:356:5`
   `test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out`
   `error: test failed, to rerun pass '-p xy-reader-app --test e_basic_maintenance'`
   （同一二进制 `nobody` 复跑：`test result: ok. 7 passed; 0 failed; 0 ignored`）
3. fixture 受限：
   `[engine_fixture] 缺少本地语料 /workspace/xingyue-review/corpus/private/unique.json（已 gitignore，只本地持有）`（EXIT=2）
4. 字体下载/应用：无报错（UI toast「已下载并应用字体「思源宋体」」，`fonts.json` 记录成功）。
5. 桌面壳构建：EXIT=0，仅既有 Slint 告警（`warning: xingyue-reader-desktop@0.1.0: Component is neither used nor exported` / `ReaderPage.slint:49:1` `ReaderAction`），Rust 编译告警 0。

## 5. 截图与日志文件索引

- 日志：`host-b/logs/00_environment.txt`、`01_display_capability.txt`、`02_ui_interaction.md`、`03_final_db_state.txt`、`04_font_state.txt`、`b1_1_c_reading_resume.txt`、`b1_2_desktop_test.txt`、`b1_3_doctor_test.txt`、`b1_4_workspace_test.txt`、`b1_4_without_root_e_basic_maintenance.txt`、`b1_5_fmt.txt`、`b1_6_ui_gate.txt`、`b1_7_engine_gate.txt`、`b3_android.txt`、`b4_fixture.txt`、`build_desktop.txt`。
- 截图目录 `host-b/screenshots/`（41 张）：`01_shelf_initial.png`、`02_reader_open_ch1.png`、`03_reader_chrome.png`、`04_reader_next_page.png`、`05_reader_next_chapter.png`、`06_ch2_page2.png`、`09_reader_escape_armed.png`、`10_shelf_after_exit.png`、`11_reopen_after_exit.png`、`12_restart_shelf.png`、`13_restart_reopen_ch2p2.png`、`14_reader_more_menu.png`、`15_cache_sheet.png`、`16_cache_clear_confirm.png`、`17_cache_cleared.png`、`20_before_clear_cache.png`、`21_after_clear_cache.png`、`22_shelf_after_clear.png`、`23_reopen_after_clear_page2.png`、`30_settings_home.png`、`31_theme_page.png`、`32_theme_bean.png`、`33_font_page.png`、`34_font_downloading.png`、`35_layout_page.png`、`36_layout_fontsize.png`、`37_layout_changes.png`、`38_layout_preview_controls.png`、`39_margin_preview_plus.png`、`40_script_page.png`、`41_script_convert_on.png`、`42_script_traditional_convert.png`、`43_page_turn_page.png`、`44_auto_turn_preview.png`、`45_scroll_mode.png`、`46_scroll_after_wheel.png`、`47_scroll_saved.png`、`48_turn_slide.png`、`49_turn_scroll_final.png`、`50_restart_settings_shelf.png`、`51_restart_settings_reader.png`。
- 未执行/受限：Android NDK check（无 NDK/目标，`b3_android.txt`）；fixture 200 源（缺私有语料，`b4_fixture.txt`）；托管 CI 未实跑（本机执行等价测试/门禁，未声称 CI 通过）。

## 6. 失败/受限项与需主机 A 处理的问题

1. **受限未执行**：B3 11 个 crate Android `aarch64-linux-android` check（无 NDK 与目标）；B4 fixture 200 源（无 `corpus/private/unique.json`）。
2. **root 权限测试**：`restore_succeeds_with_warning_when_cache_clear_fails` 在 root 下失败（`chmod 0o555` 被忽略），同二进制 `nobody` 复跑 7/7 通过；代码/测试未改。
3. **GAP-001**：本轮未自然触发，未注入失败；保留主机 A 的 P2 登记，待整改批次决定。
4. **待主机 A 确认**：
   - 顶栏返回箭头单击在 chrome 可见时是否应直接回书架，还是保持「先收 chrome」语义（当前实现需 Esc/返回键二次触发，箭头本身无法在收起后继续点击）。
   - 滚动模式末次滚动 400ms 节流可能未落盘（需下一次滚动/拖动结束/退出前保存）；是否为可接受边界或需补 trailing save（本轮未改代码）。
   - 清扫/夹具数据均在 `/tmp/ui-audit-b-data` 隔离目录，未写仓库数据库或生产数据。
