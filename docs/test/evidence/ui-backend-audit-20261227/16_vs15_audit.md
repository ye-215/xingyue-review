# VS-15 导出与诊断 · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-28（前序证据时间为 2026-12-27）
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-15 导出与诊断`（`XY-IMPL-016`；仅应用诊断报告导出，不包含完整书架导出/导入、WebDAV、日志采集/查看中心 P2）
- 遵守规范：`XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 §5.2`、`XY-ARCH-011 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3`；最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（`：2488` 我的-诊断、`:3391` 账户菜单-诊断、`:3442-3449` 诊断说明/「导出报告」模态）
- 主机 A 分支：`task/vs15-audit-a`（基线 `task/vs13-audit-a @ 91ad38d`；工作树 `/home/user/Doubao/chats/38461405970773506-vs15-audit-a-20261227`）；VS-14 首页补全已随 VS-07 综合初检完成，顺序跳过
- 主机 B：当前仍不可用；本片完成后在 §7 提供可转发提示词，VS-05～VS-13、VS-15 host-b 队列待恢复
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；仅新增审计文档与 `host-a/vs15_*` 证据
- 初检结论：**暂不判 A**；主链路（诊断报告生成/写入、schema v11/版本注入、最近备份失败不阻断、不含正文、失败明确报错）静态/轻量通过；新增 **GAP-054（D+E-P2 报告内容未对齐规范：缺业务表计数/平台能力矩阵/最近错误摘要）**、**GAP-055（D+E-P2 UI 线程同步导出）**、**GAP-056（D+UI-P2 失败后残留旧成功提示）** 与 **OBS-033（报告内原始错误与文件写入健壮性）**；VS-06 已登记的 GAP-016（错误安全文案）、GAP-017（关闭重进残留）、OBS-012（路径成功提示）、OBS-013（诊断卡高度）、OBS-014（备份累积/同步解析）不重复编号。`OBS-003/OBS-004②/GAP-004` 暂停未动，`GAP-012` 仍移交 VS-16

## 1. 范围与不变量核对

`XY-IMPL-016 §1` 将 VS-15 边界定为仅应用诊断报告导出：报告含生成时间、应用版本、数据库 schema 版本、各域数据量、最近备份摘要；纯文本写入 `<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`；不含正文/规则/书签备注/订阅正文；完整书架导出/导入、WebDAV、日志中心归 P2。`XY-ARCH-011 §5.2` 进一步规定诊断报告包含「应用版本、schema 版本、各业务表计数、最近备份摘要、平台能力矩阵摘要、最近错误摘要」，且「不包含正文、规则内容、书源完整 JSON、凭证」「导出失败要有明确错误，不静默为空文件」「诊断导出是只读聚合，不修改业务数据」。最新整合原型把诊断入口放在「我的」列表与账户菜单，点击打开「诊断」信息模态（说明导出内容 +「关闭/导出报告」按钮 + toast「诊断报告已导出」）。

| 不变量 / 规范 | 源码 / 实测 | 结论 |
|---|---|---|
| 报告含应用版本（真实应用版本而非 host crate 版本）、schema 版本与时间 | `apps/reader-desktop/src/main.rs:109` `with_app_version(env!("CARGO_PKG_VERSION"))`；`bindings/maintenance.rs:335` 取 `host.app_version()`；`n_export_diagnostics::app_version_is_injected_before_backup_and_diagnostics` 通过；探针报告含 `应用版本: 9.9.9`、`数据库 schema 版本: 11`、`生成时间: 20000 (Unix ms)` | 满足 |
| 报告含各业务表计数、平台能力矩阵摘要、最近错误摘要（`XY-ARCH-011 §5.2`；`XY-IMPL-016 §3` 新增表须同步统计） | `DiagnosticSnapshot` 仅 11 个计数字段；`DiagnosticService::collect_snapshot` 逐表 `SELECT COUNT(*)` 仅统计 `books/chapters/bookmarks/book_sources/subscription_sources/subscription_articles/reading_sessions/replace_rules/txt_toc_rules/dict_rules/local_book_files`；迁移文件共 22 张表（`CREATE TABLE` 22 处），另 11 张（`app_settings`、`book_groups`、`book_group_members`、`book_series`、`read_progress`、`reading_daily_stats`、`reading_book_totals`、`book_source_groups`、`book_source_group_members`、`content_cache_entries`、`cache_entries`）未统计；无平台能力矩阵摘要/最近错误摘要段；探针建分组后 `content_has_group_domain_line=false`、`series=false`、`stats=false`、`progress=false` | **不满足 → GAP-054** |
| 报告只含聚合计数/版本/备份摘要，不含正文、规则文本、书签备注、凭证 | `render_report`（`export_diagnostic_report.rs:49-94`）仅格式化固定字段；`n_export_diagnostics::diagnostics_report_counts_user_data_and_recent_backup` 断言不含章节正文「第一章」；探针导入《诊断样本》后报告全文无书名/正文；未读取规则/书签备注/订阅正文/凭证 | 满足（隐私）；**最近备份失败行含原始解析错误，见 OBS-033** |
| 最近备份读取失败不阻断导出，并在报告中注明 | `export_diagnostic_report.rs:34-42` `latest_backup()` `Err` → `读取失败：{error}` 写入 `backup_line`，继续 `write_report`；探针写入损坏 `backups/backup-1.json` 后 `backup_failure_line=最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`、`degraded_export_still_succeeds=true` | 满足（不阻断）；报告内原始错误内容见 OBS-033 |
| 写入独立诊断目录，只读聚合不修改业务数据，失败明确报错不静默空文件 | `DiagnosticService::write_report` 校验文件名（空/`/`/`\\`/`..` 拒绝）、`create_dir_all`、`fs::write`，返回路径；`Storage` 错误中文；探针把 `cache/diagnostics` 建成文件后返回错误 `storage error: 创建诊断目录失败：File exists (os error 17)`，未生成空文件；诊断写入不触碰任何权威表，备份数据集/恢复排除诊断；schema 无变化（v11，无 `0012+`） | 基本满足；**UI 错误文案直出与旧成功提示残留归 GAP-016、GAP-056** |
| 诊断导出不在 UI 线程直接执行长耗时 IO/备份解析（`XY-ARCH-008 §5.2`） | `bindings/maintenance.rs:328-346` `on_export_diagnostics` 在 Slint 回调中同步取 `host.now_ms()` → `maintenance_mut().export_diagnostics(...)`（DB 加锁执行全部 `COUNT(*)`，`latest_backup()` 列出并逐份读取解析全部 `backup-*.json`，`create_dir_all`+`fs::write`）；无 `AsyncTasks`、无在途标志/按钮禁用；对照搜索/书架/阅读 Binder 走 `AsyncTasks` | **不满足 → GAP-055** |
| 成功/失败反馈互斥、可理解、不残留旧状态 | `maintenance.rs:302-313` 成功写 `diagnostics_message` 清 `last_error`；失败只写 `last_error=error.user_message()`，不清 `diagnostics_message`；探针先成功 `20002` 再失败 `20003`：`write_fail_message_retained=诊断报告已导出：/tmp/…/cache/diagnostics/xingyue-diagnostic-20002.txt`，`write_fail_snapshot_last_error=storage error: 创建诊断目录失败：File exists (os error 17)`；`MaintenancePage.slint:95-102` 顶部错误横幅与 `:408-414` 诊断卡成功消息同屏 | **不满足 → GAP-056**；错误文案前缀归 VS-06 GAP-016 |
| UI 入口/形态与最新整合原型一致 | 最新原型 `：2488/3391/3442-3449`：我的/账户菜单「诊断」→「诊断」信息模态（说明“导出内容包含应用版本、数据 schema 版本、各表计数与最近备份摘要；不包含正文、书签内容与规则全文。”）+「关闭/导出报告」按钮 + toast；当前为设置与维护页内诊断卡（标题「诊断」、说明「生成运行诊断报告，用于排查问题；不包含正文与规则内容。」、按钮「导出诊断」、单行消息显示绝对路径）；VS-06 §1.4 已按“维护页对应分区承接”登记，相关 UX 差异已登记 VS-06 OBS-012/OBS-013 与 GAP-016/017 | 不重复新编号；见 §6 |
| 不改 schema/依赖/业务代码 | 本轮只新增 `16_vs15_audit.md` 与 `host-a/vs15_*`；迁移仍 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`；`git status` 仅证据/文档 | 满足（只读审计） |

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/reader/ports/diagnostics_port.rs:1-24` 定义 `DiagnosticSnapshot`（12 个字段：schema_version + 11 计数）与 `DiagnosticsPort::{collect_snapshot, write_report}`；`DiagnosticReport { file_path, content, generated_at }` 在 `crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:6-11`；`DiagnosticsPort` 只依赖 `ReadOnly` 语义（只执行查询与写独立报告文件），不暴露仓储/路径给 UI。
2. **UseCase**：`crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:13-94`（94 行）：`ExportDiagnosticReport` 注入 `DiagnosticsPort` + `BackupPort`；`execute(now_ms, app_version)` 调 `collect_snapshot()`（失败直接 `?` 中断）→ `latest_backup()`（`Ok(Some(info))` 生成“备份 ID · schema vX · N 个数据集”；`Ok(None)` 为「无」；`Err` 为「读取失败：{error}」不阻断）→ `render_report` → 固定 `xingyue-diagnostic-{now_ms}.txt` → `write_report`。
3. **Data / Platform**：`crates/xy-reader-store/src/diagnostics.rs:1-74`（74 行）：`DiagnosticService` 持有 `Arc<SqliteReaderStore>` 与 `dir`；`collect_snapshot` 锁库执行 `MAX(version)` 与 11 条 `SELECT COUNT(*)`（表名为内部常量，无用户输入拼接）；`write_report` 拒绝空名/`/`/`\\`/`..` → `create_dir_all` → 直接 `std::fs::write` 返回 `to_string_lossy` 路径；`apps/reader-desktop/src/composition/bootstrap.rs:101,108,241` 传入 `cache_dir/diagnostics` 并构造 `DiagnosticService`；`crates/xy-reader-app/src/test_support/bootstrap.rs:256-282` 同构。
4. **Feature / Host**：`crates/xy-reader-app/src/features/settings/maintenance.rs:301-315`（`export_diagnostics`）组合 `ExportDiagnosticReport`；成功 `diagnostics_message=Some("诊断报告已导出：{path}")` 并清 `last_error`，失败仅 `last_error=Some(error.user_message())`、不清 `diagnostics_message`；`snapshot()`（`:328-355`）同时投影 `diagnostics_message` 与 `error`；`crates/xy-reader-app/src/assemble.rs:152` 注入；`crates/xy-reader-app/tests/n_export_diagnostics.rs:1-84` 3 项（空库含版本/schema/零计数、用户数据+最近备份且无正文、`with_app_version` 影响备份与诊断）。
5. **Binder / UI**：`apps/reader-desktop/src/bindings/maintenance.rs:44-51` 将 `diagnostics_message` 写入 `window.set_maintenance_diagnostics_message(...)`、`error` 写入 `set_maintenance_error(...)`；`:328-346` `on_export_diagnostics` 在 UI 回调同步调用用例，`apply_maintenance_snapshot` 投影 snapshot，失败后额外 `window.set_maintenance_error(error.to_string().into())`（原始错误覆盖 Feature 投影，VS-06 GAP-016 已登记）；`MaintenancePage.slint:383-420` 诊断卡固定高度 `104px + (diagnostics-message != "" ? 26px : 0px)`、单行说明与多行消息均 `overflow: elide`；`:95-102` 顶部 `root.error` 横幅；`app.slint:480,497`、`page_ui.slint:508,527` 接线。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 诊断导出集成回归 | `cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1` | **3 passed / 0 failed / 0 ignored**（空库报告/schema 11/版本/零计数/最近备份无；1 书 2 章+备份报告计数与 schema v11 且不含「第一章」正文；`with_app_version` 注入影响备份与诊断） | `vs15_tests.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored** | `vs15_tests.txt` |
| 临时只读探针 | 临时 `crates/xy-reader-app/tests/vs15_probe.rs`（运行后已删除源码，仅留日志） | **1 passed / 0 failed**；实测建分组后报告无分组/书系/统计/进度行；同毫秒两次导出路径相同；损坏备份文件时报告注明读取失败且导出仍成功；诊断目录被文件占用时错误与旧成功消息并存 | `vs15_probe.txt` |
| 格式 | 根 workspace `cargo fmt --all -- --check`；`apps/reader-desktop` 同命令 | 均 exit 0（临时探针删除后执行） | `vs15_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0` | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` + `CREATE TABLE` 统计 | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+`；`CREATE TABLE` 共 22 张表，报告计数仅覆盖 11 张 | 同上 |
| 行数 | `wc -l` | `export_diagnostic_report.rs=94`、`diagnostics.rs=74`、`features/settings/maintenance.rs=372`、`bindings/maintenance.rs=436`、`MaintenancePage.slint=527`、`n_export_diagnostics.rs=84` | 同上 |

探针关键实测（原文摘录，非推测）：

- `group_id=01a2b840-d0e9-74ee-897f-b8429af6dffa group_name=诊断分组`
- `content_has_group_domain_line=false`、`content_has_series_line=false`、`content_has_stats_line=false`、`content_has_progress_line=false`
- 报告全文含：`生成时间: 20000 (Unix ms)`、`应用版本: 9.9.9`、`数据库 schema 版本: 11`、`[数据量]` 11 行（书籍 1、章节 1、本地 TXT 书 0、书签 0、书源 0、订阅源 0、订阅条目 0、阅读会话 0、替换净化规则 0、TXT 目录规则 0、词典规则 0）、`[本地备份] 最近备份: 无`（全文无「诊断分组」/书名/正文）
- `same_ms_paths_equal=true`（同 `now_ms=20000` 两次导出返回同一路径 `xingyue-diagnostic-20000.txt`）
- `backup_failure_line=最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`
- `degraded_export_still_succeeds=true`
- `write_fail_display=storage error: 创建诊断目录失败：File exists (os error 17)`
- `write_fail_snapshot_last_error=storage error: 创建诊断目录失败：File exists (os error 17)`
- `write_fail_message_retained=诊断报告已导出：/tmp/.tmpSAsGqJ/cache/diagnostics/xingyue-diagnostic-20002.txt`

静态表清单对照（迁移文件全部 `CREATE TABLE`，22 张）：

- 报告已统计（11）：`books`、`chapters`、`bookmarks`、`book_sources`、`subscription_sources`、`subscription_articles`、`reading_sessions`、`replace_rules`、`txt_toc_rules`、`dict_rules`、`local_book_files`。
- 报告未统计（11）：`app_settings`（0002）、`book_source_groups`/`book_source_group_members`（0003）、`book_groups`/`book_group_members`（0004，0011 规范化）、`reading_daily_stats`/`reading_book_totals`（0006）、`book_series`、`read_progress`、`content_cache_entries`、`cache_entries`（0001/0010）。

条件与限制：主机 A 2 vCPU/3.9 GiB，`--offline -j 1`；未跑全 workspace 全量，未构建当前基线桌面壳真实 UI（无当前桌面构建产物；旧构建截图不作当前基线证据）；Android、真实外网、真实桌面 UI、系统文件选择器未执行，不声称通过。测试/门禁日志为真实输出；临时探针源码运行后删除，仅保留日志。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-13 到 `GAP-053`、`OBS-032`。本片新增 `GAP-054`～`GAP-056`、`OBS-033`。VS-06 已登记的 GAP-016/017、OBS-012/013/014 与本片共用诊断导出代码路径，不重复编号；本片只登记 VS-15 特有/主链路新问题。`XY-IMPL-016` 写于旧路径/旧壳阶段，旧测试路径与 schema 9/61 项数字属历史写法，不单独判缺陷（已在 OBS-033 附带说明）。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-054** | **P2 / D+E（诊断报告内容未对齐 `XY-ARCH-011 §5.2`/`XY-IMPL-016 §3`）** | `crates/xy-reader-model/src/reader/ports/diagnostics_port.rs:5-18`；`crates/xy-reader-store/src/diagnostics.rs:33-59`；`crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:49-94`；`docs/design/XY-ARCH-011_横切与非功能架构规范_v1.1.md:135`；`docs/engineering/XY-IMPL-016_VS-15导出与诊断实现记录_v1.0.md:21-25`；迁移 `0002/0003/0004/0006/0010`；探针 `host-a/vs15_probe.txt` | 规范要求报告含「应用版本、schema 版本、各业务表计数、最近备份摘要、平台能力矩阵摘要、最近错误摘要」；实现只有 11 个计数（当前 schema v11 共 22 张表），漏统计 `book_groups`/`book_group_members`/`book_series`/`read_progress`/`reading_daily_stats`/`reading_book_totals`/`book_source_groups`/`book_source_group_members`/`content_cache_entries`/`cache_entries`/`app_settings`（至少业务/派生/缓存 10 张，`app_settings` 是否按配置域计数需文档定口径）；且完全无平台能力矩阵摘要与最近错误摘要段。探针在创建分组「诊断分组」后导出，报告仍无分组行；`XY-IMPL-016 §3` 自述“新增表须同步更新统计”，当前已漂移。这使诊断报告无法作为「各域数据量」与可观测性依据，属可追溯的真实后端/文档闭环缺口。 | 扩展 `DiagnosticSnapshot` 或改为有序 `Vec<(label, count)>`（以迁移表清单为单一来源，至少覆盖所有用户权威/派生/缓存表并命名中文标签，明确排除 `schema_migrations` 及是否统计 `app_settings`）；`DiagnosticService` 按统一表清单查询，新增表时由迁移审核/测试同步；报告追加「平台能力矩阵摘要」（从 `xy-reader-platform` 能力常量/Host 注入的只读能力摘要取值，不读文件系统/网络）与「最近错误摘要」（最近一次维护/动作的安全分类与计数，不直出原始错误、路径、凭证）；同步修订 `XY-IMPL-016 §1/§3` 的 schema v11/路径/测试位置并明确表清单口径；更新 `n_export_diagnostics` 覆盖新增业务表计数、平台能力段、最近错误段与无正文/凭证断言；保持只读、无 schema 迁移。 |
| **GAP-055** | **P2 / D+E（诊断导出在 Slint UI 线程同步执行数据库计数、全量备份解析与写文件，违反长任务异步规范）** | `apps/reader-desktop/src/bindings/maintenance.rs:328-346`；`crates/xy-reader-app/src/features/settings/maintenance.rs:302-314`；`crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:28-46`；`crates/xy-reader-store/src/reader/repository/backup_repository.rs:111-146`；`crates/xy-reader-store/src/diagnostics.rs:33-74`；`XY-ARCH-008 §5.2`；对照 `bindings/bookshelf.rs`/`search.rs`/`reader.rs` 的 `AsyncTasks`；探针 `host-a/vs15_probe.txt` | `on_export_diagnostics` 直接在 Slint 回调内同步调用 `MaintenanceFeature::export_diagnostics`：持 DB 锁执行 `MAX(version)` + 11 次 `COUNT(*)`（`chapters` 等大表全表扫描），随后 `latest_backup()` 遍历并 `read_to_string`+JSON 解析备份目录内全部 `backup-*.json`（与 VS-06 OBS-014 同一同步全量解析路径），再同步 `create_dir_all`/`fs::write`；全程无 `AsyncTasks`、无 busy/按钮禁用、无请求代化作废旧结果。备份累积到多份或库较大时点击「导出诊断」会冻结 UI；双击可能重复执行并因 `now_ms` 同毫秒生成同一文件名静默覆盖（探针 `same_ms_paths_equal=true`）。违反 `XY-ARCH-008 §5.2`「长耗时任务（抓取、解析、导入、备份等）不在 UI 线程直接执行」，与 VS-13 GAP-046 同族。 | 参考搜索/书架既有模式把诊断导出移入 `AsyncTasks`：UI 回调只置 `diagnostics-busy=true` 并禁用按钮/清旧反馈，后台线程执行 DB 计数+最近备份摘要+文件写入并返回可序列化结果；完成后回 UI 线程应用 snapshot/错误安全映射，切页或再次点击时以请求代号作废旧结果；`MaintenanceFeature` 保留只读聚合不依赖 UI。若需保留同步 API，则由 Binder 始终异步调用，不在 Slint 回调直接调用；补在途防重/切页竞态/大备份目录回归测试。与 VS-06 GAP-016（错误映射）、GAP-017（生命周期清理）一起修时共用一次回归。 |
| **GAP-056** | **P2 / D+UI（诊断导出失败后保留上次成功提示，成功/错误同屏矛盾）** | `crates/xy-reader-app/src/features/settings/maintenance.rs:302-314`（失败分支仅设 `last_error`，未清 `diagnostics_message`）；`apps/reader-desktop/ui/pages/MaintenancePage.slint:95-102,383-420`；探针 `host-a/vs15_probe.txt` | 探针先成功导出（`20002`，`diagnostics_message=诊断报告已导出：/tmp/…/xingyue-diagnostic-20002.txt`），随后把诊断目录占用触发失败（`20003`）：`snapshot.error=storage error: 创建诊断目录失败：File exists (os error 17)` 与 `snapshot.diagnostics_message=诊断报告已导出：/tmp/…/xingyue-diagnostic-20002.txt` 并存；UI 顶部渲染 `root.error` 红条，诊断卡内仍显示旧的绿色成功消息（且含旧文件绝对路径，与 OBS-012 叠加）。与 VS-13 GAP-048「成功提示残留」同模式，用户无法判断本次导出成功还是失败。 | `MaintenanceFeature::export_diagnostics` 失败分支同步 `self.diagnostics_message = None`（或将瞬态反馈统一为互斥 `Feedback { kind, text }`）；成功分支清 `last_error` 保持；`MaintenancePage` 按反馈类型只显示一条当前态；补 Feature 测试：成功→失败不残留旧消息/路径、失败→成功清错误，并与 GAP-016 安全文案、GAP-017 进页清理联动回归。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-033（P3 / E+隐私/文件健壮性，含文档滞后）**：
  - **报告内原始错误**：损坏 `backups/backup-1.json` 时探针得到 `最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`，报告直接包含内部备份 ID、英文错误前缀与 JSON 解析器细节。诊断报告供用户分享/排查时，建议按 `XY-ARCH-011 §5.2`「最近错误摘要」口径只写安全短中文分类（如「备份文件损坏/读取失败」），原始细节仅写 stderr/日志或本地调试开关，且避免绝对路径；与 GAP-054「最近错误摘要」一并设计。
  - **文件写入与命名**：`DiagnosticService::write_report` 直接 `std::fs::write` 覆盖写，未像备份那样临时文件+原子 rename；同 `now_ms` 重复导出返回同一路径（探针 `same_ms_paths_equal=true`），快速双击或固定时钟下后一份静默覆盖前一份。诊断报告非权威数据，风险低；建议改为临时文件+rename，并对同毫秒加序号后缀（或由 GAP-055 异步在途禁用覆盖双击）。
  - **文档滞后**：`XY-IMPL-016` 仍写 schema 9、旧路径 `crates/xy-reader-host/tests/n_export_diagnostics.rs`、旧壳 `apps/reader-slice`、61 项旧测试与 `XY-IMPL-018` 口径；当前已迁至 `crates/xy-reader-app/tests/n_export_diagnostics.rs`、schema v11、`apps/reader-desktop`、`xy-reader-app --lib 30/0`。建议与 GAP-054 同批更新实现记录（并补记 `XY-ARCH-011 §5.2` 新增两摘要口径）。
- **C 边界（不判 D）**：
  - 完整书架导出/导入、书架备份 manifest 导入校验、WebDAV 上传、日志采集/查看中心、日志级别设置：`XY-IMPL-016 §1`、`XY-DESIGN-004 v1.2 §1.2` 明列 P2；本片仅核对已授权的应用诊断报告导出，不要求本轮实现日志中心。
  - 最新整合原型把诊断放在「我的」/账户菜单→诊断模态（关闭/导出报告+toast）；当前落在设置与维护页诊断卡（inline「导出诊断」+消息行），VS-06 §1.4 已按维护页承接口径登记，相关路径/高度/错误/生命周期问题分别由 VS-06 GAP-016/017、OBS-012/013 跟踪，本片不重复判 D；若用户决定按最新原型严格拆出独立诊断模态，应在修复 VS-06/VS-15 批次时统一确认，不单方面改 UI。
  - 真实桌面 UI 宽/窄屏点击、按钮贴底/压缩（OBS-013 待 host-b 确认）、真实鼠标点击导出后 toast/滚动位置：主机 A 未构建当前基线真实 UI，移交主机 B。
  - Android 端诊断目录/分享面板、系统文件选择器/打开目录入口、真实外网备份、托管 CI：平台/环境边界，未执行不声称通过。
  - 与 VS-06 重叠项不重复编号：GAP-016（错误安全文案）、GAP-017（关闭重进假「已取消恢复」/瞬态消息残留）、OBS-012（成功消息绝对路径）、OBS-013（诊断卡固定高度）、OBS-014（备份无清理/进页同步解析全部备份）。本片仅补充 GAP-055 的 UI 线程同步导出（VS-06 未登记该架构问题）、GAP-056 的单次失败后旧成功残留（GAP-017 修的是跨页生命周期）与 GAP-054 的内容缺口。
  - `OBS-003/OBS-004②/GAP-004` 暂停未动，`OBS-005/006/007` 未纳入，`GAP-012` 仍移交 VS-16；`VS-13` GAP-046～053、`VS-12` GAP-040～045 待用户确认修复批次与 host-b 复核。

## 6. UI 与原型对照摘要（本片相关）

- 最新整合原型：`:2488` 我的页列表含「诊断」行（图标 file + chevron，`openMineInfo('diagnostics')`）；`:3391` 账户菜单含「诊断」项；`:3442` `diagnostics` 说明文案为「导出内容包含应用版本、数据 schema 版本、各表计数与最近备份摘要；不包含正文、书签内容与规则全文。」；`:3449` 模态底部「关闭」+「导出报告」，导出成功 `toast('诊断报告已导出（原型演示）')` 并关闭。
- 当前实现：诊断卡在 `MaintenancePage.slint:383-420`（不是独立模态）：标题「诊断」、说明「生成运行诊断报告，用于排查问题；不包含正文与规则内容。」、条件消息行 `root.diagnostics-message`（含导出绝对路径）、按钮「导出诊断」；顶部 `root.error` 横幅；`page_ui.slint`/`app.slint` 由维护页入口与账户菜单「设置/诊断」类入口汇总进入维护页，无独立诊断模态/自动关闭/toast。VS-06 §1.4 已在「维护页/缓存/备份恢复/诊断」行按「原型账户菜单诊断说明由维护页对应分区承接」登记；相关静态可用性结论（说明文案、按钮绑定、宽窄屏结构）以 VS-06 初检与主机 B 后续真实 UI 复核为准，本片不重复判缺陷。
- 一致的已有能力：诊断说明明确“不含正文与规则内容”与隐私边界一致；按钮回调 `export-diagnostics` 已真实绑定到 Host/Feature/Store 链路（非假状态）；报告实际写入 `cache/diagnostics` 并可读取；应用版本注入真实（`env!("CARGO_PKG_VERSION")`），schema v11 动态读取；最近备份失败不阻断且报告可生成。
- 本片主机 A 未构建当前基线桌面壳、未取得当前基线真实 UI 截图；以上为当前源码 + 最新整合原型静态对照，最终以主机 B 当前基线 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-15 只读复核）

> 状态：主机 B 当前仍不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。若恢复时已有 VS-05～VS-13 队列，请优先按时间顺序补 VS-15 复核，并把结果仅追加到 `remote-vs15-b*` 证据文件，不改写主机 A 初检证据。

```text
请基于主机 A 已推送的 `origin/task/vs15-audit-a` 新建独立工作树与分支 `task/vs15-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-15「导出与诊断」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs15-b.md` 与 `remote-vs15-b*` 证据文件，并提交推送 `task/vs15-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/16_vs15_audit.md`（主机 A 初检报告）、`08_vs06_audit.md`（VS-06 已覆盖的诊断相关 GAP-016/017、OBS-012～014，避免重复编号）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-016*`、`docs/design/XY-ARCH-011 §5.2`、`XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-008 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（我的/账户菜单「诊断」约 2488/3391、诊断说明/导出报告模态约 3442-3449）。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012；完整书架导出/导入、WebDAV、日志中心按 P2 边界记录，不扩 scope。

复核目标：
1. 静态核对当前基线 `crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs`、`crates/xy-reader-model/src/reader/ports/diagnostics_port.rs`、`crates/xy-reader-store/src/diagnostics.rs`、`crates/xy-reader-store/src/reader/repository/backup_repository.rs`（latest_backup）、`crates/xy-reader-app/src/features/settings/maintenance.rs`（export_diagnostics/snapshot）、`crates/xy-reader-app/src/test_support/bootstrap.rs`、`apps/reader-desktop/src/composition/bootstrap.rs`、`apps/reader-desktop/src/bindings/maintenance.rs`（on_export_diagnostics/apply_maintenance_snapshot）、`apps/reader-desktop/ui/pages/MaintenancePage.slint`（诊断卡/错误横幅）、`apps/reader-desktop/ui/{app.slint,page_ui.slint}`、`crates/xy-reader-app/tests/n_export_diagnostics.rs`、迁移 `0001`～`0011`；确认主机 A 行号、22 张表 vs 11 项计数、平台能力矩阵/最近错误缺失与线程模型结论。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）复现：
   - 主链路：从「设置与维护」/账户菜单进入诊断卡，点击「导出诊断」→核对 UI 消息（路径截断/按钮贴底/卡高度是否正常）、到隔离数据目录读取生成的 `xingyue-diagnostic-*.txt`，验证应用版本、schema v11、计数、最近备份摘要且无正文/规则/书签备注；在空库、有书/章节/书签/规则/本地书、导出备份后分别导出；验证导出不修改任何业务表（导出前后 DB 摘要/行数对比）。
   - GAP-054：创建书架分组/书系、写入阅读进度/阅读统计/缓存后导出诊断，截图/展示报告缺少分组、书系、进度、阅读统计、缓存等计数及「平台能力矩阵摘要」「最近错误摘要」；静态列出 22 张表对照报告 11 行计数；对照 `XY-ARCH-011 §5.2`。
   - GAP-055：在备份目录放多份合法/损坏备份或尽量大库（隔离临时数据，不修改业务代码），点击导出诊断观察 UI 是否卡顿/无响应；核对 `on_export_diagnostics` 是否仍同步执行而非 AsyncTasks；记录点击到消息出现耗时与窗口响应（不得用代码延迟注入）；测试快速双击是否覆盖同一毫秒文件。
   - GAP-056：先成功导出诊断，再使诊断目录不可写/被文件占用（隔离临时目录操作）触发失败，截图核对顶部错误横幅与旧成功消息（含旧路径）是否同屏残留；恢复目录后再导出验证状态。
   - OBS-033：构造损坏 `backups/backup-1.json` 后导出，读取报告「最近备份」行是否包含原始英文/JSON 解析错误与内部 backup id；复核成功消息绝对路径、OBS-013 诊断卡高度/按钮压缩、GAP-016 安全错误文案（可结合 VS-06 证据，不重复判新编号；记录当前基线复现结果）。
   - UI 原型：对照最新整合原型「我的/账户菜单→诊断模态（说明+关闭/导出报告+toast）」与当前维护页内嵌诊断卡；仅记录 VS-06 已登记口径下的真实 UI 证据，不把承载位置差异重复判 D；检查 720×520 下说明文字 `overflow: elide` 是否截断关键「不含正文与规则内容」语义（如截断则记录供 OBS/VS-06 参考）。
3. 复跑定向验证（4 GiB 单线程约束用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、根与桌面壳 `cargo fmt --check`；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-057+ / OBS-034+ 续编号（勿重复 GAP-016/017/OBS-012～014 和 GAP-054～056/OBS-033），并同步更新报告、01/02/03/04（仅追加 VS-15 复核结论，不改写主机 A 初检证据）；交付 `remote-vs15-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`16_vs15_audit.md`、`host-a/vs15_tests.txt`、`host-a/vs15_probe.txt`、`host-a/vs15_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/状态行/VS-15 行/§3.13/§4/§16）、`02_ui_delta_matrix.md`（标题/状态/§1.4 补充/§18）、`03_gap_register.md`（顶部状态、新增 VS-15 段 GAP-054～056/OBS-033、优先级建议）、`04_evidence_index.md`（§23）、`docs/plan/XY-PLAN-017*`（状态/适用基线/切片表/§8.10/changelog）、`README.md`（顶部块）、`00-项目文档总索引.md`（v5.07）、`docs/guide/XY-OVERVIEW-001*`（补记 28）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。

## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 8fbc5fb`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs15-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 8fbc5fb`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-016`、`XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-011 §5.2`、`XY-ARCH-008 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3` 与最新整合原型诊断段落。
- 轻量自动化（日志 `host-a/vs15_single_tests.txt`）：`n_export_diagnostics` **3/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs15_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs15_single_source_checks.txt`）：
  - **GAP-054 仍存在**：`DiagnosticSnapshot` 仍仅 `schema_version + 11` 个计数字段；`DiagnosticService::collect_snapshot` 仍只统计 11 张表（迁移 `CREATE TABLE` 仍 22 张，缺 `app_settings`/`book_groups`/`book_group_members`/`book_series`/`read_progress`/`reading_daily_stats`/`reading_book_totals`/`book_source_groups`/`book_source_group_members`/`content_cache_entries`/`cache_entries` 等）；`render_report` 仍无平台能力矩阵摘要与最近错误摘要段。
  - **GAP-055 仍存在**：`bindings/maintenance.rs:328-348` `on_export_diagnostics` 仍在 Slint 回调内同步调用 `maintenance_mut().export_diagnostics`（DB 锁下全表计数 + `latest_backup()` 全量备份读取解析 + 同步写文件），无 `AsyncTasks`/busy/禁用/请求代号。
  - **GAP-056 仍存在**：`MaintenanceFeature::export_diagnostics` 失败分支仍只写 `last_error` 不清 `diagnostics_message`；`MaintenancePage.slint:95-102` 顶部错误横幅与 `:384/408-410` 诊断卡旧成功消息仍可同屏显示。
  - **OBS-033 仍存在**：`export_diagnostic_report.rs:41` 仍 `format!("读取失败：{error}")` 原样写入报告；`:44` 仍以 `xingyue-diagnostic-{now_ms}.txt` 命名且 `diagnostics.rs:70` 直接 `std::fs::write` 覆盖写，无临时文件+rename/同毫秒序号；`XY-IMPL-016` 旧路径/schema 9/旧测试数描述未同步。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-054～056 与 OBS-033 状态不变（待用户确认修复批次）；**VS-15 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-15）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——维护页诊断卡导出→读取 `cache/diagnostics/xingyue-diagnostic-*.txt` 验证版本/schema/计数/最近备份且无正文规则；空库/有书章节书签规则本地书/有备份分别导出；导出前后业务表不变；建分组/书系/进度/阅读统计/缓存后报告仍缺分组/书系/进度/统计/缓存行且无平台能力矩阵/最近错误段；多份备份/大库导出时 UI 卡顿/快速双击同毫秒覆盖；成功→诊断目录被占用失败后顶部错误与旧成功路径同屏残留；损坏 `backup-1.json` 报告含原始英文/JSON/backup id；诊断卡高度/按钮贴底/说明 `elide` 截断、错误安全文案与路径成功提示（VS-06 已登记项复现不重复编号）；宽窄屏/深色/115% 与 DB 快照。
