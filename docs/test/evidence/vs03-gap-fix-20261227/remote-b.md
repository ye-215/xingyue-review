# VS-03 书源缺口 GAP-005/006/007 主机 A 修复：主机 B 复核报告

- 日期：2026-12-27
- 复核对象：`task/vs03-gap-fix-a` @ `a7c481e543d37868a8eb08e2ddff384aa397d6ec`（父 `f08b3bdc2bf73c6510ef371803e13ab20437e3b5` 为实现提交；基于 `main 540aea0`）
- 复核分支：`task/vs03-gap-fix-b`（基于 `a7c481e` 建立独立 worktree `/workspace/xy-gapfix-b`；仅新增本目录证据）
- 结论：**GAP-005 / GAP-006 / GAP-007 的功能修复经自动化与真实 UI 复核均通过；但桌面壳格式门禁 `cd apps/reader-desktop && cargo fmt -- --check` 失败（exit 1，仅格式差异），属于阻塞项。按约束未改业务代码，证据回传待主机 A 修正并重跑该格式检查后再合入。**
- 范围核对：`540aea0..a7c481e` 未改任何 `Cargo.toml`、`Cargo.lock`、迁移文件；schema 仍为 11 个迁移（`0001`–`0011`），`LATEST_SCHEMA_VERSION = 11`，无 `0012+`；未改 `app.slint`（741 行）。

## 1. 环境与执行约束

- 主机 B：5 vCPU / 8.2 GiB RAM / Swap 0，复核时可用内存约 6.8 GiB；rustc/cargo 1.99.1；Xvfb/openbox/xdotool/xclip/import 可用。
- 所有 cargo 命令均 `--offline -j 1` 串行执行，未同时运行多个构建；未出现可用内存 < 0.8 GiB 的情况。
- 真实 UI 使用独立数据目录 `/tmp/vs03-gapfix-b-data`（全新创建，未触碰用户数据）；Xvfb `:99` 1360×900，窗口 1280×800 与 720×520，应用二进制为本次 `cargo build` 产物。
- 环境详情与限制见 `remote-b-environment.txt`。

## 2. 自动化检查（均为本次实际运行结果）

| # | 命令 | 实际结果 | 日志 |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check`（根工作区） | **EXIT=0** | `remote-b-fmt-gates.txt` |
| 1b | `cd apps/reader-desktop && cargo fmt -- --check` | **EXIT=1（失败）**：`source.rs:462`、`source_selection.rs:2`、`source_selection.rs:12` 存在格式差异 | `remote-b-fmt-gates.txt` |
| 2 | `cargo test -p xy-reader-app --test a_source_error_messages --test a_source_ready --offline -j 1` | `a_source_error_messages` **2 passed / 0 failed**；`a_source_ready` **3 passed / 0 failed**；EXIT=0（新增测试均执行通过） | `remote-b-a-source-tests.txt` |
| 3 | `cargo test -p xy-reader-app --lib --offline -j 1` | **25 passed / 0 failed**；EXIT=0 | `remote-b-app-lib.txt` |
| 4 | `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed**（doctest 0）；EXIT=0 | `remote-b-xy-doctor.txt` |
| 5 | `cd apps/reader-desktop && cargo test --offline -j 1` | **28 passed / 0 failed / 2 ignored**；EXIT=0。新增 `source_selection::tests::finds_stable_id_after_reorder_or_removal` 通过；通过数较原 27 增加 1 | `remote-b-desktop-test.txt` |
| 6 | `cargo test --workspace --no-fail-fast --offline -j 1` | **410 passed / 1 failed / 0 ignored**，90 个 result 行，EXIT=101；唯一失败 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（`e_basic_maintenance.rs:356`，已知 root 忽略 `chmod 0o555` 项） | `remote-b-workspace-test.txt` |
| 6b | 同一二进制 `target/debug/deps/e_basic_maintenance-05f8f0588f6fcacd --test-threads=1` 以 `nobody` 复跑 | **7 passed / 0 failed**；EXIT=0。替换该项后有效 **411 passed / 0 failed**；不宣称 root 下全绿 | `remote-b-workspace-nonroot.txt` |
| 7 | `python3 tools/ui_gate.py` | `ui_gate: app.slint=741 行；errors=0 warnings=0`；EXIT=0 | `remote-b-fmt-gates.txt` |
| 8 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`；`errors=0 warnings=0`；EXIT=0 | `remote-b-fmt-gates.txt` |
| 9 | `cd apps/reader-desktop && cargo build --offline -j 1` | **EXIT=0**（1m 40s；仅既有 `ReaderPage.slint` 未使用组件警告；产物 `target/debug/xingyue-reader-desktop` 243M） | `remote-b-desktop-build.txt` |

补充事实：`a_source_ready.rs` 编译出现 `unused import: xy_reader_app` 警告（不影响通过）；关键文件行数 `source.rs=677`（棘轮基线 737，未增长）、`source_selection.rs=74`、`source_projection.rs=128`、`SourcePage.slint=276`、`app.slint=741`、`features/source/mod.rs=198`。

## 3. 真实 UI 复核（Xvfb + openbox，全程截图 25 张）

夹具均取自分支内 `docs/test/evidence/vs03-gap-fix-20261227/host-a/`（`gap005_006_source_fixture.json`、`gap005_006_source_reexport_fixture.json`），未联网。

| 用例 | 操作与预期 | 实际结果 | 截图 |
|---|---|---|---|
| 启动与空态 | 全新数据目录进入书架→账户菜单→书源管理，空态正常 | 通过 | `01` |
| 导入空内容 | 空输入点击开始导入，预期「导入内容为空」 | 通过，错误条仅中文 | `02` |
| 非法 JSON | 粘贴 `{not valid json` 导入，预期固定中文且无 serde 行列/invalid input | 通过，显示「JSON 解析失败，请检查书源 JSON 格式」；serde 行列仅在应用日志 | `03` |
| 关闭重开导入清错 | 关闭后重开导入弹窗，预期旧错误不重现 | 通过，无错误横幅 | `04` |
| 合法导入 | 导入主机 A 两条夹具，预期新增 2/更新 0/失败 0 | 通过，toast「导入完成：新增 2，更新 0，失败 0」，甲乙入列表（乙在前、甲在后） | `05` |
| **GAP-005 保存重排** | 选中靠后的甲，改名为「VS03测试书源甲-已编辑B」、备注「主机B保存验证」并保存 | **通过**：列表按 `updated_at DESC` 重排为甲在前，toast「已保存「VS03测试书源甲-已编辑B」」，右侧详情/标题/输入框仍指向同一甲；DB 中甲 `source_id=01a2b668-a777-720e-8a75-a2409839017a` 不变、名称备注已更新（见 `remote-b-db-after-save.txt`） | `06` |
| **GAP-005 再导入** | 编辑甲时打开导入并粘贴 reexport 夹具（更新两条并改时间） | **通过**：toast「导入完成：新增 0，更新 2，失败 0」；甲由第 0 位重排到第 1 位，但详情/标题/表单仍为「VS03测试书源甲-再导入」，未错选到乙；分组沿用本地「玄幻,精品」符合保留本地状态口径 | `07` |
| **GAP-005 行内启停+脏态确认** | 选中乙，改名制造脏态；点击另一条甲的行内启停 | **通过**：弹出「放弃修改？」确认；点「放弃修改」后甲被停用并因 `updated_at` 重排到首位，toast「已停用「VS03测试书源甲-再导入」」，详情仍为乙-再导入且脏编辑已丢弃（名称恢复），未串到甲 | `08`、`09` |
| **GAP-006 空名称保存** | 清空乙名称点击保存 | **通过**：错误条仅显示「书源名称不能为空」，无 `invalid input:`；名称输入保留为空；DB 未变 | `10`、`remote-b-db-errors-check.txt` |
| **GAP-006 重复 URL** | 把乙地址改为 `https://vs03-a.test` 并保存 | **通过**：错误条仅显示「书源地址已存在，请更换后重试」，无 `storage error:`/`UNIQUE`/表列名；输入保留了重复地址；DB 乙仍为 `https://vs03-b.test` | `11`、`remote-b-db-errors-check.txt` |
| **GAP-006 重置与旧错不重现** | 制造重复 URL 错误→点重置→依次切换「已启用」「已停用」「全部」并在搜索框输入「乙」 | **通过**：重置后错误横幅消失、表单恢复已保存值（toast「已重置为已保存内容」）；已启用筛选下无错误且列表空、详情自动收起；已停用/全部及搜索「乙」时旧错误均未重现 | `12`–`15` |
| **GAP-006 切换/校验/导入清错** | ①保存错误后点另一条书源（弹「放弃修改？」并确认）；②空名称保存报错后点重新校验；③保存报错后打开并关闭导入弹窗 | **通过**：切源后错误条消失并切到甲；重新校验后错误消失并提示「已重新校验『VS03测试书源甲-再导入』」；打开/关闭导入后原保存错误不再出现。（另：应用日志记录原始错误，仅在日志） | `16`、`17`；应用日志 `remote-b-app-log.txt` |
| **GAP-007 窄屏避让** | 720×520 打开甲详情，滚到操作行，点重置 | **通过**：toast「已重置为已保存内容」位于底部操作行上方（截图实测 toast 约 y=410–443，按钮行约 y=448–482，不遮挡）；重置/保存修改按钮完整可见 | `18`、`19` |
| **GAP-007 一次点击保存** | 重置 toast 显示期间立即**单击一次**「保存修改」 | **通过**：无需第二次点击，模态关闭并出现 toast「已保存「VS03测试书源甲-再导入」」；证明 toast 不拦截点击 | `20` |
| **GAP-007 4s 自动消失** | 窄屏显示重置 toast 后等待 4.8s 截图 | **通过**：toast 自动消失，模态按钮仍完整可见 | `25` |
| 宽屏 toast 不遮挡操作行 | 1280×800 保存书源甲后截图 | **通过**：toast 在底部居中，位于右侧详情「重置/保存修改」操作行下方，不重叠按钮 | `06`（可见 toast 与按钮分离） |
| 窄屏导入弹窗 | 720×520 点击导入书源 | **通过**：弹窗完整显示在 720×520 内，输入区/按钮/说明无溢出（本项为布局检查；导入成功链路由宽屏 `05`/`07` 验证） | `21` |
| 返回入口回归 | 窄屏书源页点返回箭头 | **通过**：返回书架页（未错去发现页） | `22` |
| 重启保持 | 完全退出后使用同一数据目录重启，进入书源管理并打开甲详情 | **通过**：列表仍为甲-再导入/乙-再导入（均停用）；甲详情地址、备注「再导入备注甲」、分组「玄幻,精品」、停用状态与 DB 一致；`schema_migrations=1..11` | `23`、`24`、`remote-b-db-final.txt` |

## 4. 剩余问题与观察

1. **阻塞项（格式门禁）：`apps/reader-desktop` 的 `cargo fmt -- --check` 失败（exit 1）**。主机 A 只跑了根工作区 `cargo fmt --all -- --check`，未覆盖独立 workspace `apps/reader-desktop`。差异仅格式，位于 `apps/reader-desktop/src/bindings/source.rs:462`、`apps/reader-desktop/src/bindings/source_selection.rs:2`、`:12`。复现：
   ```bash
   cd /workspace/xy-gapfix-b/apps/reader-desktop
   cargo fmt -- --check
   ```
   按本次约束未修改任何代码；建议主机 A 运行 `cargo fmt`（仅格式）后重推并复核该项。功能测试、构建与真实 UI 未受此影响。
2. 非阻塞：`crates/xy-reader-app/tests/a_source_ready.rs:8` 有 `unused import: xy_reader_app` 编译警告。
3. 非阻塞文档差异：`XY-IMPL-059` 记录 `a_source_ready.rs` 271 行，本次实测 287 行；其余关键行数（`source.rs=677`、`SourcePage.slint=276`、`app.slint=741`）与实现记录一致。
4. 观察（非缺陷，符合本轮边界）：取消/关闭导入弹窗后输入区文本仍保留（仅清错误），不属于 GAP-005/006/007 要求；重新校验清错后若表单存在未保存空名称，仍保持脏态，需用户重置或修正。

## 5. 受限项（未执行，不冒充通过）

- **Android NDK / `aarch64-linux-android`**：环境未安装 Android NDK、无 `aarch64-linux-android` target（`rustup target list --installed` 仅 `x86_64-unknown-linux-gnu`）。实际尝试 `cargo check --manifest-path apps/reader-desktop/Cargo.toml --target aarch64-linux-android --offline -j 1` 因离线缓存缺 `android-activity v0.6.2` 退出 101，未完成交叉检查。见 `remote-b-limited.txt`。
- **fixture 200 源**：缺 `corpus/private/unique.json`，`python3 tools/engine_fixture.py --check` 退出 2，未执行。见 `remote-b-limited.txt`。
- **托管 CI**：本仓库无已执行的托管 GitHub Actions/流水线，未宣称 CI 通过。

## 6. 合入建议

- 本轮 GAP-005/006/007 的功能、桌面壳测试、根全量（含 root 权限项非 root 复验）与真实 UI 均通过；**但桌面壳 `cargo fmt -- --check` 失败属于明确门禁阻塞**。
- 建议主机 A 修正两处格式差异（仅 `cargo fmt`，不改逻辑/UI/schema）并重跑桌面壳格式检查后，再进行 `task/vs03-gap-fix-a` 与证据分支的集成；在修正前不建议宣称全量检查全绿或直接合入。

## 7. 证据索引

- 报告：`remote-b.md`
- 日志：`remote-b-environment.txt`、`remote-b-fmt-gates.txt`、`remote-b-a-source-tests.txt`、`remote-b-app-lib.txt`、`remote-b-xy-doctor.txt`、`remote-b-desktop-test.txt`、`remote-b-workspace-test.txt`、`remote-b-workspace-nonroot.txt`、`remote-b-desktop-build.txt`、`remote-b-limited.txt`、`remote-b-db-before.txt`、`remote-b-db-after-save.txt`、`remote-b-db-errors-check.txt`、`remote-b-db-final.txt`、`remote-b-app-log.txt`、`remote-b-app-restart-log.txt`
- 截图（25 张，`remote-b-screenshots/`）：`01_shelf_initial`、`02_import_empty_error`、`03_import_invalid_json_error`、`04_import_reopen_cleared`、`05_import_success_toast`、`06_save_a_reordered`、`07_reimport_editing_a`、`08_confirm_discard`、`09_toggle_b_result`、`10_save_empty_name_error`、`11_save_duplicate_url_error`、`12_reset_clears_error`、`13_filter_enabled_after_reset`、`14_filter_disabled_no_error`、`15_search_no_error`、`16_switch_source_clears_error`、`17_recheck_clears_error`、`18_narrow_modal_scrolled`、`19_narrow_reset_toast_above_actions`、`20_narrow_single_click_saved`、`21_narrow_import_dialog`、`22_narrow_back_to_shelf`、`23_restart_sources_list`、`24_restart_detail_a`、`25_narrow_toast_autodismissed`（均为 `.png`）。
