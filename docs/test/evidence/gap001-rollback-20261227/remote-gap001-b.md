# GAP-001 修复复核 · Host-B 回传（`task/gap001-audit-b`）

| 字段 | 内容 |
|---|---|
| 任务 | GAP-001（阅读设置重排失败回滚）修复复核：8 GiB 主机 B 全量/桌面测试、真实 UI VS-02 正常路径回归、受限项记录 |
| 复核对象 | 分支 `origin/task/gap001-settings-rollback`，代码提交 `de83f83c380eec0aa705e2ce8f2beb6f8d329a68`，文档/证据提交 `abb2c044259c7944fee28dae3fba0795243f12e6`（HEAD） |
| 基线 | `origin/main` = `57cc6e3` |
| 独立工作树 | `/workspace/xy-gap001-b`（干净 worktree，检出 `task/gap001-audit-b` @ `abb2c04`，与 `origin/task/gap001-settings-rollback` 同一提交） |
| 证据分支/提交 | `task/gap001-audit-b`；证据提交为本报告所在提交（仅新增证据文件，不修改被测提交；不改写历史、不 force push、不推 main） |
| 约束遵守 | 只读复核，未改业务代码/UI/schema/依赖；失败项保留日志并如实回报，未降级掩盖 |
| 证据目录 | `docs/test/evidence/gap001-rollback-20261227/`（`remote-gap001-b.md`、`remote-gap001-b-*` 附件与 `remote-gap001-b-screenshots/`） |

## 1. 结论

**建议主机 A 合入 `task/gap001-settings-rollback`。** 全部可执行测试/门禁通过，真实 UI 的 VS-02 正常路径（字号、字距、行距、段距、缩进、简繁、主题、字体切换、滚动模式）均即时重排、落库并在重启后保持，未发现回归。限制项：Android NDK 与 fixture 200 源因环境不具备未执行；GAP-001 的失败/回滚态无法通过正常 UI 自然触发，未注入/未伪造截图，由同分支自动化测试覆盖（详见 §5）。

## 2. 检出与范围核对

- `git diff 57cc6e3..abb2c04 --name-only` 仅涉及：
  - 代码：`apps/reader-desktop/src/bindings/settings.rs`、`crates/xy-reader-app/src/features/settings/mod.rs`、`crates/xy-reader-app/src/features/settings/rollback_tests.rs`（新增）、`crates/xy-reader-app/src/host.rs`、`crates/xy-reader-app/tests/c_reading_settings_rollback.rs`（新增）；
  - 文档/证据：`README.md`、`00-项目文档总索引.md`、`docs/engineering/XY-IMPL-058_…md`、`docs/test/evidence/gap001-rollback-20261227/host-a-*`、`docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md`。
- **未改 UI、schema、依赖**：无 `apps/reader-desktop/ui/**`、无 `Cargo.toml`/`Cargo.lock`、无迁移文件改动。
- **schema 仍为 v11，无 0012+**：`crates/xy-reader-store/src/database/migrations/` 仅 `0001`–`0011` 共 11 个文件；`LATEST_SCHEMA_VERSION = 11`；新库实测 `schema_migrations` 仅 1–11（`remote-gap001-b-final-db-state.txt`），`xy-doctor` 冒烟断言 v11 通过。

## 3. 环境自检（原始记录：`remote-gap001-b-environment.txt`）

| 项目 | 实测结果 |
|---|---|
| CPU/内存/Swap/磁盘 | 5 vCPU；Mem 8.2 GiB（含缓存可用 6.5 GiB）；**Swap 0 B**；根分区 125G / 可用 93G |
| 系统/工具链 | Ubuntu 24.04.5 LTS（kernel 6.6.69）；rustc/cargo 1.99.1；Python 3.11；无 sqlite3 CLI（用 Python sqlite3 只读检查） |
| 显示环境 | 宿主 `DISPLAY=:0` 无 X server（`/tmp/.X11-unix` 无 socket）；自建 `Xvfb :99 -screen 0 1600x1000x24 -nolisten tcp` + `openbox` 成功，`xdpyinfo` EXIT=0；窗口 `0x400003 "星阅"` 1280×800，`WM_NORMAL_HINTS` 最小 720×520；`xdotool`/`import`/`xwininfo`/`xprop` 可用 |
| Android NDK | `ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT` 未设置，无 NDK 目录，`cargo-ndk` 缺失，rustup 仅 `x86_64-unknown-linux-gnu` → **未执行（环境受限）** |
| 私有语料 | `corpus/private/unique.json` 不存在；`python3 tools/engine_fixture.py --check` 报缺语料，EXIT=2 → **未执行（环境受限）** |

## 4. 测试、门禁与构建（命令、退出码、真实输出摘要）

日志均为 `remote-gap001-b-*.txt` 原始输出（含命令总耗时与 `EXIT=` 行）。

| # | 命令 | 退出码 | 真实结果 | 日志 |
|---:|---|---:|---|---|
| 2 | `cargo test -p xy-reader-app --lib --offline -j 1` | 0 | **25 passed / 0 failed / 0 ignored**（含新增 `rollback_tests` 3 项） | `remote-gap001-b-b1-app-lib.txt` |
| 3 | `cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | 0 | **12 passed / 0 failed / 0 ignored** | `remote-gap001-b-b2-c_reading_resume.txt` |
| 4 | `cargo test -p xy-reader-app --test c_reading_settings_rollback --offline -j 1` | 0 | **1 passed / 0 failed / 0 ignored**（真实视口失败触发保存成功后重排失败回滚；含 current/Reader/DB/页码偏移/重启/恢复视口后成功） | `remote-gap001-b-b3-c_reading_settings_rollback.txt` |
| 5 | `(cd apps/reader-desktop && cargo test --offline -j 1)` | 0 | **27 passed / 0 failed / 2 ignored**（既有 24 项 + 新增错误文案单测 3 项；2 项 ignored 为既有 live network 与性能基准） | `remote-gap001-b-b4-desktop-test.txt` |
| 6 | `cargo test -p xy-doctor --offline -j 1` | 0 | **7 passed / 0 failed / 0 ignored**（含 schema v11 断言） | `remote-gap001-b-b5-xy-doctor.txt` |
| 7 | `cargo test --workspace --no-fail-fast --offline -j 1` | **101** | 89 个测试结果（76 个测试二进制 + 13 个 doctest）：**406 passed / 1 failed / 0 ignored**；唯一失败 `xy-reader-app` 的 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（`crates/xy-reader-app/tests/e_basic_maintenance.rs:356`，root 忽略 `chmod 0o555` 既定问题） | `remote-gap001-b-b7-workspace-test.txt` |
| 7b | `su -s /bin/bash nobody -c './target/debug/deps/e_basic_maintenance-05f8f0588f6fcacd --test-threads=1'` | 0 | **7 passed / 0 failed / 0 ignored**（同一二进制、非 root 复验，未改代码/测试） | `remote-gap001-b-b7-workspace-nonroot-e_basic_maintenance.txt` |
| 8a | `cargo fmt --all -- --check` | 0 | 通过 | `remote-gap001-b-b6-fmt-gates.txt` |
| 8b | `(cd apps/reader-desktop && cargo fmt -- --check)` | 0 | 通过 | 同上 |
| 8c | `(cd apps/xy-doctor && cargo fmt -- --check)` | 0 | 通过 | 同上 |
| 9a | `python3 tools/ui_gate.py` | 0 | `ui_gate: app.slint=741 行；errors=0 warnings=0` | 同上 |
| 9b | `python3 tools/engine_gate.py` | 0 | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，`errors=0 warnings=0` | 同上 |
| 补充 | `(cd apps/reader-desktop && cargo build --offline -j 1)` | 0 | 构建成功（仅 11 行既有 Slint `ReaderPage.slint:49 ReaderAction` 未使用告警，Rust 告警 0） | `remote-gap001-b-b9-ui-build.txt` |
| 补充 | `python3 tools/engine_fixture.py --check` | 2 | 缺私有语料（B4 受限） | `remote-gap001-b-b8-limited-checks.txt` |

> 有效口径：根 workspace `406 passed + 1 failed`，失败项在 `nobody` 下 7/7 通过（有效 407 passed / 0 failed）。桌面壳测试在 8 GiB 主机上成功链接并运行（主机 A 4 GiB 链接受限项已验证）。

## 5. 真实 UI 复核（VS-02 正常路径）

详细步骤/DB 值/截图映射见 `remote-gap001-b-ui-interaction.md`；最终 DB 见 `remote-gap001-b-final-db-state.txt`；字体与 stderr 见 `remote-gap001-b-font-and-app-log.txt`。截图 22 张位于 `remote-gap001-b-screenshots/remote-gap001-b-*.png`。

- 全新隔离数据目录 `/tmp/gap001-ui-data`，新库 schema v11，示例书 3 章。
- 正常路径全部实测通过：
  - 阅读主题→豆沙（`reading_theme="bean"`，正文即时变暖粉底，`12_theme_bean.png`）；
  - 字体→下载思源宋体并自动应用（`font_family="builtin:source-han-serif-cn"`，OTF 11,626,108 字节，SHA-256 `3754ea66…753c5d`，`14`/`15`）；
  - 字号 A+→18px（`17`）、字距→0.46em（`18`）、行距→2.80、段距→2.20、首行缩进→不缩进（0.0，`19_layout_changes.png`）；
  - 简繁→开启转换+繁体（`script_convert=true`、`script_mode="traditional"`，正文即时繁体，`21`/`22`）；
  - 翻页模式→左右滑动→上下滚动（`24_turn_slide.png`、`25_turn_scroll.png`），滚动模式滚轮实测有效并保存偏移：`read_progress=(chapter_index=0, offset=315)`，底栏「本章 24.8% · 字符 325 / 1310」（`26_scroll_after_wheel.png`）；
  - 完全重启桌面壳后重新打开示例书：全部设置保持、滚动位置保持 `(0,315)`，底栏「24.0% · 315 / 1310」，正文仍为豆沙/宋体/18px/繁体（`27_restart_shelf.png`、`28_restart_reader_scroll.png`）。
- **无回归**：设置即时重排、持久化与重启恢复均正常；未出现设置项错位或错误提示条；stderr 仅无 DBus 提示（非本次改动引入）。
- **失败/回滚态 UI 未执行（如实记录，不伪造）**：正常 UI 无法使 `layout_spec` 产生非法参数（各设置项规整且范围受限；`LayoutOptions::validate` 需视口非正/边距非法或内容区 ≤0，而窗口最小 720×520 实测约束；生产二进制无测试注入入口，且约束禁止改代码注入）。失败回滚与提示文案由自动化覆盖：`c_reading_settings_rollback` 1 项（真实 `viewport=0x0` 重排失败回滚）、app `rollback_tests` 3 项、桌面 `bindings::settings::tests` 3 项（文案区分「排版失败，已回滚阅读设置」与「排版失败，回滚阅读设置失败：…」）。

## 6. 受限/未完成项与需主机 A 处理问题

1. **受限未执行**：Android NDK `aarch64-linux-android` check（无 NDK/无目标，`remote-gap001-b-b8-limited-checks.txt`）；fixture 200 源（缺 `corpus/private/unique.json`，同文件）。均未冒充通过。
2. **GAP-001 失败态 UI**：未自然触发、未注入，仅记录原因；若主机 A 认为必须有真实 UI 失败态截图，需要提供可控注入手段或允许在测试构建中加入故障注入（本轮按只读约束未改代码）。
3. **root 权限测试**：`restore_succeeds_with_warning_when_cache_clear_fails` 在 root 下失败为既有既定问题；同一二进制 `nobody` 复跑 7/7 通过，未改代码/测试。
4. **证据分支**：仅推送 `task/gap001-audit-b`（基于 `abb2c04` 加证据提交）；`origin/task/gap001-settings-rollback` 与 `origin/main` 均未改动；未创建/推送 tag。若主机 A 合入，可直接以 `abb2c04`/`de83f83` 为准，证据按需 cherry-pick 或另行归档。

## 7. 附件索引

- 环境/构建/日志：`remote-gap001-b-environment.txt`、`remote-gap001-b-b1-app-lib.txt`、`remote-gap001-b-b2-c_reading_resume.txt`、`remote-gap001-b-b3-c_reading_settings_rollback.txt`、`remote-gap001-b-b4-desktop-test.txt`、`remote-gap001-b-b5-xy-doctor.txt`、`remote-gap001-b-b6-fmt-gates.txt`、`remote-gap001-b-b7-workspace-test.txt`、`remote-gap001-b-b7-workspace-nonroot-e_basic_maintenance.txt`、`remote-gap001-b-b8-limited-checks.txt`、`remote-gap001-b-b9-ui-build.txt`。
- UI/状态：`remote-gap001-b-ui-interaction.md`、`remote-gap001-b-final-db-state.txt`、`remote-gap001-b-font-and-app-log.txt`。
- 截图（22 张，`remote-gap001-b-screenshots/`）：`remote-gap001-b-01_shelf_initial.png`、`remote-gap001-b-02_reader_open.png`、`remote-gap001-b-03_reader_chrome.png`、`remote-gap001-b-10_settings_home.png`、`remote-gap001-b-11_theme_page.png`、`remote-gap001-b-12_theme_bean.png`、`remote-gap001-b-13_font_page.png`、`remote-gap001-b-14_font_downloading.png`、`remote-gap001-b-15_font_downloaded.png`、`remote-gap001-b-16_layout_page.png`、`remote-gap001-b-17_layout_fontsize.png`、`remote-gap001-b-18_layout_letter.png`、`remote-gap001-b-19_layout_changes.png`、`remote-gap001-b-20_script_page.png`、`remote-gap001-b-21_script_convert_on.png`、`remote-gap001-b-22_script_traditional.png`、`remote-gap001-b-23_page_turn_page.png`、`remote-gap001-b-24_turn_slide.png`、`remote-gap001-b-25_turn_scroll.png`、`remote-gap001-b-26_scroll_after_wheel.png`、`remote-gap001-b-27_restart_shelf.png`、`remote-gap001-b-28_restart_reader_scroll.png`。
