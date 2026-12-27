# VS-03「书源就绪」阶段 2 · Host-B 真实 UI / 桌面壳测试 / 全量回归回传（`task/vs03-audit-b`）

| 字段 | 内容 |
|---|---|
| 任务 | `XY-PLAN-017` 阶段 2 首片 VS-03「书源就绪」：当前基线自动化测试、真实桌面壳 UI 复核、OBS-003/OBS-004 观察 |
| 基线 | `origin/main` = `bb9ba88`；待复核分支 `origin/task/vs03-audit-a` = `8e12cd108bf8bf7d99e486b2a3e20a1e8267fc49`（含 `9fb2006` 测试补充 + `8e12cd1` 文档/夹具） |
| 证据分支 | `task/vs03-audit-b`（基于 `origin/task/vs03-audit-a` 新建；仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs03-*` 证据文件，未改业务代码/UI/schema/依赖；未推 main、未 force push、未改写历史） |
| 证据提交 | 本报告所在提交（`git rev-parse HEAD`；父提交 `8e12cd1`） |
| 日期/主机 | 2026-12-27，8 GiB 云主机（5 vCPU / Mem 8.2 GiB / Swap 0） |
| 约束遵守 | 只读复核；发现真实缺陷仅写入本报告与证据，未自行修改代码；失败/受限项如实登记 |

## 1. 结论摘要

- **自动化全绿**：`a_source_ready` 2/0、app lib 25/0、`xy-doctor` 7/0、桌面壳 27 passed / 2 ignored、根 workspace 407 passed / 1 failed（唯一失败为既有 root 权限项，同二进制 `nobody` 复跑 7/7 → 有效 408/0）、fmt 与 `ui_gate`/`engine_gate` 通过；schema 仍 v11，无 `0012+`。
- **真实 UI 主链路通过**：空态、导入错误本地化与清错、合法导入 2 条、规则校验胶囊、编辑/重置/脏态确认、筛选与搜索、再次导入保留本地状态、重新校验/更多提示、重启保持、720×520 窄屏单列与模态均实测完成并留存 49 张截图。
- **新发现真实 UI 问题（未改代码，建议主机 A 登记整改）**：
  1. **F1（P2，UI 状态/错选书源）** 宽屏下编辑保存或再次导入后，若列表因 `updated_at DESC` 重排，Binder 仍用旧 `index` 重选，导致详情与 toast 指到**另一条书源**（如保存 A 却 toast「已保存『VS03测试书源乙』」并切到 B）；数据库本身正确。证据：`21_a_saved_5checks.png`、`33_reexport_success_toast.png`。
  2. **F2（P2，错误文案/错误清理）** 保存校验/唯一键失败直接显示 `invalid input: 书源名称不能为空`、`storage error: UNIQUE constraint failed: book_sources.source_url`（内部前缀 + SQLite 表列名）；且错误后点「重置」横幅消失，切换筛选/搜索时旧错误又重现。证据：`24`、`25`、`26_filter_enabled.png`、`27`、`47`。
  3. **F3（P2/体验，窄屏 toast 遮挡）** 720×520 下 toast 固定在 `height-54`，覆盖详情模态底部「重置/保存修改」；点重置后立刻点保存，第一下被 toast 的 TouchArea 吞掉，需要第二次点击。证据：`44_narrow_reset_toast.png`、`45_narrow_after_save.png`。
- **合入建议**：`task/vs03-audit-a` 本身仅含测试与审计文档，不引入业务改动，**建议主机 A 合入**；同时将 F1/F2/F3 及 OBS-003/OBS-004 结论登记到 `03_gap_register.md`。其中 **F1 建议在 VS-03 产品验收前修复**（非数据损坏，有明确复现与修复建议），F2/F3 可按阶段 3 文案/体验批次处理。

## 2. 环境自检与基线核对（原始记录 `remote-vs03-b-environment.txt`）

| 项目 | 实测 |
|---|---|
| 主机 | Ubuntu 24.04.5 LTS，kernel 6.6.69；5 vCPU；Mem 8.2 GiB（可用 6.4 GiB）；**Swap 0 B**；根分区 125G/可用 74G |
| 工具链 | rustc/cargo 1.99.1；rustup 仅 `x86_64-unknown-linux-gnu`；Python 3.11；无 sqlite3 CLI（Python sqlite3 只读检查） |
| 显示 | 宿主 `DISPLAY=:0` 无 X server；自建 `Xvfb :99 -screen 0 1360x900x24 -nolisten tcp` + `openbox`；窗口 `0x400003 "星阅"` 默认 1280×800，最小 720×520；`xdotool`/`import`/`xwininfo`/`xprop`/`xclip` 可用 |
| 分支/提交 | 检出 `task/vs03-audit-b` @ `8e12cd1`（父 `9fb2006`、`bb9ba88`）；`git diff bb9ba88..8e12cd1` 仅 `a_source_ready.rs`、文档与证据/夹具，无业务代码/UI/schema/依赖改动 |
| schema | 迁移文件 `0001`–`0011` 共 11 个，无 `0012+`；UI 实测新库 `schema_migrations` 最大 version=11（`remote-vs03-b-db-final.txt`） |
| Android NDK | `ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT` 未设、`cargo-ndk` 缺失、无 `aarch64-linux-android` → **未执行（环境受限）** |
| 私有语料 | `corpus/private/unique.json` 不存在；`python3 tools/engine_fixture.py --check` 输出缺语料 EXIT=2 → **fixture 200 源未执行（环境受限）** |

## 3. 自动化检查（命令、退出码、真实数量、日志）

| # | 命令 | 退出码 | 真实结果 | 日志 |
|---:|---|---:|---|---|
| 1 | `cargo test -p xy-reader-app --test a_source_ready --offline -j 1` | 0 | **2 passed / 0 failed / 0 ignored**（`book_source_import_update_and_preserve_user_state`、`book_source_changes_persist_across_disk_restart`） | `remote-vs03-b-b1-a_source_ready.txt` |
| 2 | `cargo test -p xy-reader-app --lib --offline -j 1` | 0 | **25 passed / 0 failed / 0 ignored** | `remote-vs03-b-b2-app-lib.txt` |
| 3 | `cargo test -p xy-doctor --offline -j 1` | 0 | **7 passed / 0 failed / 0 ignored**（含 `migrations_smoke_reports_eleven_applied`、schema v11） | `remote-vs03-b-b3-xy-doctor.txt` |
| 4 | `(cd apps/reader-desktop && cargo test --offline -j 1)` | 0 | **27 passed / 0 failed / 2 ignored**（包含 GAP-001 后新增 3 项） | `remote-vs03-b-b4-desktop-test.txt` |
| 5 | `cargo test --workspace --no-fail-fast --offline -j 1` | **101** | 89 个结果（76 个测试二进制 + 13 个 doctest）：**407 passed / 1 failed / 0 ignored**；唯一失败 `xy-reader-app::e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（`crates/xy-reader-app/tests/e_basic_maintenance.rs:356`，root 忽略 `chmod 0o555` 既有问题） | `remote-vs03-b-b5-workspace-test.txt` |
| 5b | `su -s /bin/bash nobody -c './target/debug/deps/e_basic_maintenance-05f8f0588f6fcacd --test-threads=1'` | 0 | **7 passed / 0 failed / 0 ignored**（同一二进制非 root 复验；**有效口径 407+1=408 passed / 0 failed**；不宣称 root 全通过） | `remote-vs03-b-b5-workspace-nonroot.txt` |
| 6 | `cargo fmt --all -- --check` | 0 | 通过 | `remote-vs03-b-b6-fmt-gates.txt` |
| 6b | `(cd apps/reader-desktop && cargo fmt -- --check)` | 0 | 通过 | 同上 |
| 6c | `python3 tools/ui_gate.py` | 0 | `ui_gate: app.slint=741 行；errors=0 warnings=0` | 同上 |
| 6d | `python3 tools/engine_gate.py` | 0 | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`；`errors=0 warnings=0` | 同上 |
| 7 | `python3 tools/engine_fixture.py --check` | 2 | 缺 `corpus/private/unique.json`（受限，未执行） | `remote-vs03-b-b7-limited.txt` |
| 补充 | `(cd apps/reader-desktop && cargo build --offline -j 1)` | 0 | 构建成功（既有 Slint `ReaderPage.slint:49 ReaderAction` 未使用告警，Rust 告警 0） | `remote-vs03-b-b8-ui-build.txt` |

## 4. 真实 UI 逐项实测（Xvfb + openbox，1280×800；数据目录 `/tmp/vs03-ui-data`）

入口：书架右上角头像（`02_account_menu.png`）→「书源管理」进入 `Route::Source`；返回箭头实测回到书架（`04_back_to_shelf.png`），可再次进入（`05_sources_reenter.png`）。全程仅粘贴本地夹具 JSON，未发起网络请求。

| 项 | 实测结论 | 关键截图 |
|---:|---|---|
| 1 空态 | 新库 `book_sources=0`；显示「全部 0 / 已启用 0 / 已停用 0」、左栏「还没有书源」+ 引导与「导入书源」按钮、右栏「选择左侧书源」；返回书架路径正常 | `01`~`05` |
| 2 导入错误 | `not-json` → 弹窗保持打开，显示「JSON 解析失败：expected ident at line 1 column 2」，无 `invalid input:` 前缀；关闭再打开，旧错误清除（textarea 保留上次文本属正常输入保留） | `06`~`09` |
| 2b 非法夹具 | 粘贴 `vs03_source_invalid_fixture.json` → 弹窗保持打开，显示本地化错误「缺少 bookSourceUrl」（无 `invalid input:` 前缀）；`book_sources` 仍为 0 条（无脏写） | `10`、`11` |
| 3 合法导入 | 粘贴 `vs03_source_fixture.json` → toast「导入完成：新增 2，更新 0，失败 0」；计数全部 2 / 已启用 1 / 已停用 1；两行「VS03测试书源甲」（玄幻,精品 · 文本，开）与「VS03测试书源乙」（有声 · 音频，关）；DB 2 条、分组 3 个、成员 3 条，类型 text/audio 正确 | `12` |
| 3b 规则校验胶囊 | 选中 A：初始 `enabledExplore=false` → 搜索✓ 详情✓ 目录✓ 正文✓ 发现—（4 项 ✓）；选中停用 B：按 XY-IMPL-049「停用或规则缺失→—」5 项全 —；行内启用 B 后 → **搜索✓，详情/目录/正文/发现均为 —**（符合「仅搜索 ✓ 其余 —」）；不联网 | `13`、`14`、`15` |
| 4 编辑/脏态/重置 | A 改名「VS03测试书源甲-已编辑」、备注「已编辑备注甲」、分组「自定义, 精品」、开启发现分类后保存：DB 名称/备注/分组/探索=1 正确，A 五项胶囊变 **5 项 ✓**（成功后需重新点选 A 才看到，因 F1 保存后错选 B）；已有未保存修改时点击行内启停弹出「放弃修改？」（继续编辑保留输入且 B 仍启用；放弃修改后 B 停用落库、编辑丢弃）；「重置」恢复已保存值并 toast「已重置为已保存内容」 | `16`~`23` |
| 5 筛选/搜索 | 全部/已启用/已停用计数始终 2/1/1；按名称（已编辑）、地址（vs03-a）、分组（有声）均匹配正确；叠加已启用 + 不存在关键词显示「没有匹配的书源」且计数不变；当前编辑项被「已停用」/地址搜索筛出后详情自动收起为「选择左侧书源」 | `26_filter_enabled`、`26_filter_all_b_detail`、`27`~`31` |
| 6 保存校验失败（OBS-004 ①） | 清空名称保存 → 横幅 **`invalid input: 书源名称不能为空`**，DB 不变；改为与 B 重复的 URL 保存 → 横幅 **`storage error: UNIQUE constraint failed: book_sources.source_url`**，DB 不变；**两次表单输入均保留（未清空/未重置）**，静态担心的“保存失败清空表单”未复现 | `24`、`25` |
| 7 再导入幂等 | 未保存编辑（A 名称临时改为「VS03测试书源甲-未保存改动」）打开导入无「放弃修改？」确认，导入 `vs03_source_reexport_fixture.json` → toast「导入完成：新增 0，更新 2，失败 0」，未保存输入被丢弃；DB 2 条：名称/备注/规则/URL 更新为再导入版，**本地状态保留**：A 启停 1/探索 1/分组 精品+自定义；B 启停 0/探索 0/分组 有声（夹具均为启用+探索开+再导入分组） | `32`、`32b`、`33` |
| 8 重新校验/更多 | 有错误时点「重新校验」→ 错误横幅清除、胶囊重投影不变、toast「已重新校验『VS03测试书源甲-再导入』」；点「更多」toast「当前书源暂无可用的更多操作」；属 XY-IMPL-049 已登记边界，不判缺陷 | `34`、`35`、`47` |
| 9 完全重启 | 终止进程同数据目录重启再进书源页：列表 2 条（B 停用/有声·音频，A 启用/精品自定·文本），计数 2/1/1，名称/备注/地址/分组/启停/探索均保持；A 5 项 ✓、B 全 — 保持；DB 与重启前一致 | `36`~`39`、`db-before-restart.txt`、`db-final.txt` |
| 10 窄屏 720×520 | 窗口 resize 720×520：单列列表正常；点书源弹出居中详情模态，可滚动到底部「重置/保存修改」并操作（保存后关闭模态并 toast）；导入弹窗尺寸适配 720×520、不溢出、取消/开始导入可见可点 | `40`~`46` |
| 11 观察项 | OBS-003：返回按钮源码 `description` 仍为「返回发现」，实际从书架进入点它返回书架；导入占位「粘贴书源 JSON 文本，或输入书源文件 / 网络地址」与底部「文件/网络导入暂未接入」并存。OBS-004 ①保存失败不清空输入（见项 6）；②未保存编辑时导入成功未走「放弃修改？」直接丢弃（见项 7）。详见 §5 | `04`、`06`、`32b` |

**说明（非缺陷口径）**：任务描述写「A 应为 5 项 ✓、B 仅搜索 ✓」，依据夹具 `A.enabledExplore=false`、`B.enabled=false` 与 `XY-IMPL-049`「停用→— / 发现开关关→—」规则：A 初始显示 4✓+发现—，开启发现分类保存后为 5✓；B 停用时 5 项全 —，行内启用后为搜索✓其余—。实测与文档规则一致，不判缺陷。

## 5. 新发现与 OBS-003/OBS-004 实际观察（不改代码）

### F1（P2，真实 UI 缺陷，建议优先修）：宽屏保存/再导入后陈旧索引导致详情与 Toast 错指别的书源

- **复现 A（保存）**：导入夹具后列表为 B、A（A 在第 2 行，index=1）；编辑 A 的名称/备注/分组/探索并保存。DB 中 A 更新正确，但界面右侧详情切到 **B**，底部 toast 显示「已保存『VS03测试书源乙』」，A 行仍在列表顶部且已更新（`21_a_saved_5checks.png`；需重新点选 A 才看到 5✓，`22_detail_a_5checks_saved.png`）。
- **复现 B（再导入）**：编辑 A 时（index=0）执行再导入，DB 更新 2 条且本地状态保留正确，但导入完成后详情又切到 B（`33_reexport_success_toast.png`）。
- **原因**：列表 SQL 排序为 `manual_order ASC, updated_at DESC, name ASC`（`crates/xy-reader-store/src/database/stores/source_store.rs:13`）；写入更新 `updated_at` 后位置变化。`on_save_source` 用保存前捕获的 `index` 在 `apply_source_snapshot` 之后调用 `apply_source_select(index)`，并用 `window.get_edit_name()` 生成 toast（`apps/reader-desktop/src/bindings/source.rs:659-718`，尤其 703-717）；`on_import_sources` 同样用列表下标 `current_edit` 重选（`source.rs:530-543`）。窄屏分支不重选，所以 720×520 保存后正常关闭模态（`45`）。
- **影响**：数据库/持久化正确、无脏写；但详情与 toast 指向错误书源，用户可能继续误编辑/误启停另一来源。宽屏 + 2 条以上书源时，保存非顶部项或编辑中导入即可触发。
- **修复建议**：更新前记录稳定 `source_id`；快照返回后按 `source_id` 重新定位并 `apply_source_select`；toast 使用提交的 `edit.name.trim()`（而非重新读取窗口当前值）；导入成功同理按原 `source_id` 恢复选中（或明确清空选中），补一条列表重排后的 Binder/UI 测试。

### F2（P2，错误文案与错误清理）：保存校验/唯一键错误暴露内部前缀与 SQL，且重置后旧错误会被筛选重新投影

- 观察：空名称保存横幅 `invalid input: 书源名称不能为空`（`24_save_empty_name_error.png`）；重复 URL 保存横幅 `storage error: UNIQUE constraint failed: book_sources.source_url`（`25_duplicate_url_error.png`）。来源：`BookSourceFeature::update_source` 存 `error.user_message()`（`crates/xy-reader-app/src/features/source/mod.rs:121-139`），而 `ReadingError::user_message()` 对 `InvalidInput`/`Storage` 直接 `to_string()`，带英文前缀/底层 SQLite 信息（`crates/xy-reader-model/src/error.rs:13-37`；对比导入路径已在 binder 剥离前缀 `source.rs:545-551`）。
- 旧错误重现：重复 URL 报错 → 点「重置」横幅消失（`23_reset_restored` 同类场景已验证）→ 点「已启用」筛选/搜索时，旧错误横幅再次出现（`26_filter_enabled.png`、`27_filter_disabled_detail_closed.png`）。原因：重置只调用 `apply_source_select` 清窗口错误，未调用 `SourcesFeature::clear_error()`；筛选/搜索直接用 `snapshot()` 重新投影 `last_error`（`source.rs` 重置/筛选回调、`features/source/mod.rs:76-82,154-174`）。重新校验会 `clear_error`，所以「重新校验」后可清掉（`47_recheck_clears_error.png`）。
- 建议：在 Feature/用例层把 `InvalidInput` 与唯一键冲突映射为用户中文文案（如「书源名称不能为空」「书源地址已存在」），SQLite 细节仅写日志；保存失败/重置/筛选变更时统一走 `clear_error()`，避免旧横幅回流。

### F3（P2 体验/交互，候选）：720×520 窄屏 toast 覆盖详情模态底部操作按钮并吞掉点击

- 现象：模态底部「重置/保存修改」位于 y≈466；toast 固定 `y = height - 54px`（`apps/reader-desktop/ui/pages/SourcePage.slint:238-241`），恰好覆盖按钮区域。实测点「重置」后 toast「已重置为已保存内容」出现，立即点「保存修改」只触发了 toast 点击关闭，模态未关闭、未保存；等待/再点一次才保存（`44_narrow_reset_toast.png`、`45_narrow_after_save.png`）。
- 建议：模态打开时 toast 上移至模态上方/底部内边距区域，或 toast 不拦截底部按钮命中；补窄屏交互回归。

### OBS-003 / OBS-004 实测结论

- **OBS-003 已确认（非阻断）**：`SourcePage.slint:66` 返回按钮 `description: "返回发现"`；从书架/账户菜单进入后点返回实际回书架（`03`→`04`），属可访问性描述与入口不符；导入弹窗占位 `SourcePanels.slint:727` 提到「或输入书源文件 / 网络地址」，底部同时明确「文件/网络导入暂未接入」（`06_import_dialog_empty.png`），属文案不一致。建议阶段 3/5 一并修正。
- **OBS-004 ①**：真实 UI 中保存校验/唯一键失败**未清空表单输入**（空名称仍为空、重复 URL 仍为重复值），与静态担心相反；输入保留便于用户修改。但错误文案与旧错误重现见 F2。
- **OBS-004 ②**：存在未保存编辑时打开导入不弹「放弃修改？」，导入成功后未保存文本被直接丢弃并重载已保存数据（`32_dirty_before_import`、`32b_import_open_with_dirty_no_confirm`、`33`）；数据库正确无脏写。建议产品确认是否需要在打开导入/导入成功前复用统一「放弃修改？」确认（与 F1 一起改更顺）。
- 其他小观察：分组保存后 UI 按分组排序展示（输入「自定义, 精品」显示为「精品,自定义」，`22`）；移除分组后 `book_source_groups` 中仍保留无成员旧分组「玄幻」（`db-final.txt`），列表/详情不可见，不影响功能，可由主机 A 评估是否清理。

## 6. 受限项

1. Android NDK `aarch64-linux-android` 11 crate check：无 NDK、无 cargo-ndk、无目标，**未执行**（`remote-vs03-b-b7-limited.txt`）。
2. fixture 200 源：无 `corpus/private/unique.json`，`python3 tools/engine_fixture.py --check` EXIT=2，**未执行**。
3. 真实联网书源/规则抓取：按要求全部使用本地夹具 JSON，不发起网络请求；规则校验仅表示已保存配置完整性。
4. 应用 stderr 仅环境提示（无 DBus）：`Error watching for xdg desktop settings: Failed to connect to address unix:path=/run/user/0/bus: No such file or directory (os error 2)`，不影响交互（`remote-vs03-b-app-stderr.txt`）。

## 7. 是否建议主机 A 合入

- **建议合入 `task/vs03-audit-a`（`9fb2006` + `8e12cd1`）**：该分支只补 `a_source_ready` 测试与审计文档/夹具，不触碰业务/UI/schema/依赖；主机 B 复跑全部自动化通过，真实 UI 主链路可完成。
- **但需同步登记并安排整改**：本次真实 UI 新发现 **F1（保存/导入后错选书源与错误 toast）** 建议在 VS-03 产品验收前修复（P2，数据安全但有明显误导）；**F2（错误文案内部前缀/SQL 泄漏 + 旧错误重现）**、**F3（窄屏 toast 遮挡底部按钮）** 建议纳入阶段 3 文案/体验批次；OBS-003/OBS-004 按本报告实测更新口径（OBS-004 ①不成立、②成立）。修复时需同步补 UI/Binder 回归测试，避免仅改单点。

## 8. 证据与截图索引

- 报告与日志（均在 `docs/test/evidence/ui-backend-audit-20261227/`）：
  - `remote-vs03-b.md`（本报告）
  - `remote-vs03-b-environment.txt`
  - `remote-vs03-b-b1-a_source_ready.txt`、`remote-vs03-b-b2-app-lib.txt`、`remote-vs03-b-b3-xy-doctor.txt`、`remote-vs03-b-b4-desktop-test.txt`、`remote-vs03-b-b5-workspace-test.txt`、`remote-vs03-b-b5-workspace-nonroot.txt`、`remote-vs03-b-b6-fmt-gates.txt`、`remote-vs03-b-b7-limited.txt`、`remote-vs03-b-b8-ui-build.txt`
  - `remote-vs03-b-db-before-restart.txt`、`remote-vs03-b-db-final.txt`、`remote-vs03-b-app-stderr.txt`
- 截图（49 张，`remote-vs03-b-screenshots/remote-vs03-b-*.png`）：
  - 入口/空态/返回：`01_shelf_initial`、`02_account_menu`、`03_sources_empty`、`04_back_to_shelf`、`05_sources_reenter`
  - 导入弹窗与错误：`06_import_dialog_empty`、`07_import_not_json_error`、`08_after_close_import`、`09_import_reopen_cleared`、`10_import_invalid_pasted`、`11_import_invalid_error`
  - 合法导入/校验胶囊：`12_import_success_toast`、`13_detail_a_checks`、`14_detail_b_disabled`、`15_b_enabled_checks`
  - 编辑/脏态/重置/保存缺陷：`16_a_edit_dirty`、`17_confirm_discard`、`18_confirm_cancelled`、`19_confirm_discarded`、`20_a_edit_explore_on`、`21_a_saved_5checks`（F1 证据）、`22_detail_a_5checks_saved`、`23_reset_restored`
  - 保存错误：`24_save_empty_name_error`（F2）、`25_duplicate_url_error`（F2）
  - 筛选/搜索：`26_filter_enabled`（F2 旧错误重现）、`26_filter_all_b_detail`、`27_filter_disabled_detail_closed`、`28_search_group`、`29_search_address_detail_closed`、`30_search_name`、`31_filter_search_empty`
  - 再导入/OBS-004：`32_dirty_before_import`、`32b_import_open_with_dirty_no_confirm`、`33_reexport_success_toast`（F1 证据）
  - 重新校验/更多：`34_recheck_toast`、`35_more_hint`、`47_recheck_clears_error`
  - 重启保持：`36_restart_shelf`、`37_restart_sources_list`、`38_restart_a_detail`、`39_restart_b_detail`
  - 窄屏 720×520：`40_narrow_list`、`41_narrow_list_closed`、`42_narrow_modal_top`、`43_narrow_modal_scrolled`、`44_narrow_reset_toast`（F3）、`45_narrow_after_save`、`46_narrow_import_dialog`
