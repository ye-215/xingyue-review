# 08 VS-06 基础维护阶段 2 审计记录（主机 A 静态/轻量验证 + 主机 B 真实 UI 复核）

- 日期：2026-12-27
- 基线：`task/vs05-audit-a @ 5fa9943`（基于 `main 2091113` + VS-05 初检文档；因另一台主机暂不可用，主机 A 按 `XY-PLAN-017` 顺序继续下一片 VS-06 初检）；工作分支 `task/vs06-audit-a`，仅新增审计文档/证据，不改业务代码/UI/schema/依赖。
- 范围：`XY-PLAN-017` 阶段 2 下一片 VS-06「基础维护」（`XY-IMPL-007`），叠加后续已落地的维护页增量：VS-15 诊断导出（`XY-IMPL-016`）、VS-18 缓存概览/分类清理（`XY-IMPL-023`）、VS-19 应用外观基础设置（`XY-IMPL-024`），以及现行整合原型 `我的` 账户菜单中的设置/备份/外观/缓存/诊断入口。
- 结论（主机 A 初检；已由主机 B 复核，见 §8；VS-06 暂不判 A）：基础维护主链路可用——清缓存只清 `content_cache_entries`/缓存 Blob、保留书架/进度/书签/规则/设置；备份导出/恢复带 manifest 版本与 schema 校验、单事务恢复、拒绝未知/排除列、外键检查、恢复后重建派生汇总、缓存清理失败降级不吞提示；诊断报告只含聚合计数/版本/最近备份不含正文；外观设置持久化并与阅读设置隔离；功能入口已转到真实书签/首页/规则中心。主机 A 轻量测试全绿：`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0、根/桌面壳 fmt、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0。**新增 GAP-016（D/E-P2 维护页错误文案直出英文前缀/文件系统错误/缓存 key 与本地绝对路径）与 GAP-017（D/UI-P2 关闭维护页后重进备份区虚假显示「已取消恢复」）**；登记 OBS-012（诊断成功消息暴露本地绝对路径）、OBS-013（诊断卡固定高度偏紧，待 host-b 真实 UI 确认按钮压缩/贴底）、OBS-014（备份无清理入口且每次打开同步解析所有备份文件）。本轮未改生产代码。

- **最新状态（2026-12-28）：主机 B `task/vs06-audit-b @ c16ddf8`（基于 `daed518`）已完成只读复核并回传 36 张截图/15 份日志/DB 快照，详见 §8；GAP-016、GAP-017 与 OBS-012/013/014 全部确认复现，新增 GAP-080（原 N1）、GAP-081（原 N2），原 OBS-013 按初检定级条件升级为 GAP-082；VS-06 暂不判 A，待用户确认修复批次。**


## 1. 文档依据

- `XY-IMPL-007 v1.0`：VS-06 范围与验收（缓存管理只清章节范围、本地备份 manifest 导出/恢复、恢复二次确认与事务、功能入口聚合）。记录中旧路径 `apps/reader-slice`/旧 crate 名映射当前 `apps/reader-desktop`/`xy-reader-app|store`；§3 备份数据集清单为当时 12 项，当前 `backup_store.rs` 已扩至 18 项（新增 `local_book_files`、`bookmarks`、`reading_sessions`、`replace_rules`、`txt_toc_rules`、`dict_rules`），§4「功能入口仅提示保留」已被 VS-08/09/10 及首页会话接入更新为真实跳转——均属既有文档历史漂移（同 GAP-004 暂停类，不重复登记缺口；建议后续文档收口任务统一补注）。
- `XY-IMPL-016 v1.0`：诊断报告范围（版本/schema/各域计数/最近备份摘要，不含正文/规则/书签内容）；写入 `<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`；P2 的完整导出/WebDAV/日志中心不做。
- `XY-IMPL-023 v1.0`：VS-18 缓存查看补全（6 类固定顺序概览、5 类可清理+Other 仅展示、二次确认、清理失败保留行并显示阶段/key、`cache_entries` 不纳入统计/清理、无配额/LRU/TTL）；§5 截图与 §7 边界为当前缓存页口径。
- `XY-IMPL-024 v1.0`：VS-19 应用外观（主题三档、字体缩放三档、封面开关、书架密度、`appearance.settings` 持久化并与 `reader.settings` 隔离、`MaintenanceUi` 18 属性/15 回调、`app.slint` 上限 760）。
- `XY-ARCH-005`（设置/缓存/备份/诊断/导出边界）、`XY-ARCH-007 v2.0`（`features/settings`、组合根注入、UI 仅消费投影）、`XY-ARCH-008`（路由 `Maintenance`=11、返回/前进）、`XY-ARCH-009`（外观仅影响应用壳层，正文独立）、`XY-ARCH-011`；`XY-DESIGN-004 v1.2 §3/§5`、`XY-DESIGN-005/006`；`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-007 v2.0/v2.1`；最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（我的/账户菜单「设置/备份/外观/缓存/诊断/应用信息」及对应说明文案）与 `XY-PLAN-016`。
- 安全错误口径：`XY-IMPL-059`（GAP-005/006/007）与 `XY-IMPL-060`（GAP-008～011）建立的 `shared::error_text::safe_error_text` 动作级中文兜底；VS-05 初检 GAP-014 同口径；`clean_error_text` 只去英文前缀、保留内部细节，不等同安全映射。

## 2. 当前基线五层链路

| 层 | 入口/文件 | 事实核对 |
|---|---|---|
| 导航/UI | `apps/reader-desktop/ui/pages/MaintenancePage.slint`（527 行）、`ui/page_ui.slint`（`MaintenanceUi` 18 属性/15 回调）、`ui/app.slint`（路由 11、账户菜单/侧栏入口、回调转发，742 行 ≤760）、`ui/theme.slint` 语义 token | 页面分区：应用外观、缓存概览、分 kind 缓存行、诊断、备份与恢复、功能入口（书签/阅读记录/替换净化/TXT 目录/词典）；恢复进入确认态显示「确认恢复/取消」；缓存清理走全局确认框；全部字号/颜色使用 `Theme.*`，无硬编码色值/字号（`ui_gate` 通过） |
| Binder/导航 | `apps/reader-desktop/src/bindings/maintenance.rs`（436 行）、`bindings/appearance.rs`（159 行）、`bindings/confirm.rs`、`bindings/restore.rs`、`shell/window.rs`、`navigation.rs`、`form_state.rs` | `open-maintenance`：若来自阅读页先 `leave_reader_session`→重置到书架并 `push(Route::Maintenance)`；`close-maintenance` 调 `cancel_restore()` 后返回；`refresh-cache`/`request-clear-cache`/`request-clear-all-cache`/`clear-chapter-cache`（统一确认框 `PendingConfirm::ClearCache`）；`export-backup`/`export-diagnostics`/`restore-backup`（两段确认）/`cancel-restore`；`open-entry` 0→书签、1→首页、2..=4→规则中心（`open_rules_view(index-2)`）；外观四回调走 `AppearanceFeature`；启动恢复 Route::Maintenance 调 `invoke_open_maintenance`；`on_close_maintenance` 在无 pending 时仍调用 `cancel_restore`（GAP-017） |
| Feature/用例 | `crates/xy-reader-app/src/features/settings/maintenance.rs`（372 行）、`features/settings/appearance.rs`、`reader/usecases/{clear_chapter_cache,create_backup,latest_backup,restore_backup,export_diagnostic_report}.rs`、`cache/usecases/{load_cache_overview,clear_cache}.rs` | `MaintenanceFeature` 持有缓存概览/清理、备份导出/最近备份/恢复/取消、诊断导出、功能入口提示；`confirm_restore` 成功后清章节缓存并重载概览，清缓存失败写降级提示与 last_error；`load()` 读取最近备份并刷新概览；`export_diagnostics` 组合 `DiagnosticsPort` + `BackupPort`，最近备份读取失败在报告内注明不阻断；`AppearanceFeature` 保存成功才更新当前值，失败保留旧值 |
| 端口/适配器 | `crates/xy-reader-store/src/cache/cache_repository.rs`、`database/stores/cache_store.rs`、`reader/repository/backup_repository.rs`、`database/stores/backup_store.rs`、`backup/file_backup_archive.rs`、`diagnostics.rs`、`settings/settings_repository.rs`、`apps/reader-desktop/src/composition/bootstrap.rs` | `DefaultCacheRepository` 聚合 6 类、先删 Blob 后删行；`DefaultBackupRepository` 校验 JSON/manifest/format_version/schema_version，写 `backups/backup-{ms}.json`（临时文件原子 rename）；`SqliteReaderStore` 18 个数据集导出/恢复（排除 `content_cache_entries`、`cache_entries`、`subscription_articles.content/content_key`），反序删表、正序插入、重建阅读汇总、`pragma_foreign_key_check`；`FileBackupArchive` 不向 Core/Feature 暴露路径；`DiagnosticService` 校验文件名、写诊断目录并返回路径；`DefaultSettingsRepository` 读写 `appearance.settings` |
| 持久化/证据 | schema v11（`0001`～`0011`，无 `0012+`）；`app_settings` 存 `reader.settings`/`appearance.settings`/`reading.goal`/`stats.local_date_offset_min`；`content_cache_entries` 独立缓存；证据目录 `vs-18`（13 张）、`vs-19`（20 张）及本轮 `host-a/vs06_*` | 清缓存不触碰用户权威表；备份文件不含缓存/正文；恢复不写 schema；诊断报告独立目录不进备份；外观与阅读设置 key 隔离；`reading_daily_stats`/`reading_book_totals` 为派生表恢复后重建 |

## 3. 验收点核对

| 验收点（文档/原型要求） | 链路与证据 | 判定 |
|---|---|---|
| 1. 清缓存只走内容缓存范围，不触碰书架/进度/书源/订阅/设置；章节快捷清理复用确认框 | `MaintenanceUi` 缓存按钮 → `PendingConfirm::ClearCache` → `on_confirm_accept` → `confirm_clear_cache` → `MaintenanceFeature::clear_cache` → `DefaultCacheRepository::clear`（Blob 先删、DB 行后删，失败停并保留行）；`e_basic_maintenance::cache_clear_only_clears_chapter_cache_and_keeps_user_data`、`q_cache_maintenance::clear_all_cache_keeps_user_tables_and_explore_cache`、`c_reading_resume`（已由 VS-01 复核） | **A（核心行为/二次确认/不变量）** |
| 2. 缓存概览 6 类固定顺序/未知归 Other、5 类单独清理+Other 仅展示、空态/总占用/最近访问/失败后刷新真实剩余 | `MaintenanceFeature::load/refresh_cache_overview/clear_cache` → `DefaultCacheRepository::overview/clear`；`q_cache_maintenance::cache_overview_and_category_clear_only_touch_target`、`clear_cache_failure_keeps_row_and_reports_readable_stage`；`e_basic_maintenance` 7/0 | **A（核心行为）+ GAP-016（清理失败文案直出 `storage error:`、缓存 key 与本地绝对路径）**；保留 `cache_entries` 不统计/不清理、`Other` 仅展示、无配额/LRU/TTL（`XY-IMPL-023 §7` C 边界） |
| 3. 本地备份 manifest 格式/版本/schema、导出用户权威数据并排除缓存/正文/敏感凭证；不向 Core/Feature 暴露文件路径 | `export-backup` → `MaintenanceFeature::export_backup` → `CreateBackup` → `DefaultBackupRepository::create_backup` → `BackupStore::export_snapshot` + `FileBackupArchive::write`；`e_basic_maintenance::backup_restore_roundtrip_is_idempotent_and_excludes_cache` 断言 schema 11、`reader_settings` 包含、无 cache 数据集、文件无 `content_cache_entries`/`content`/`content_key`/`chapter:`；`n_export_diagnostics` 3/0；代码核对 18 数据集，排除缓存/Explore KV/订阅正文列 | **A（核心行为）；文档 `XY-IMPL-007 §3` 旧 12 数据集清单为历史漂移（同 GAP-004 暂停类）；GAP-016（导出失败显示英文/OS 错误）** |
| 4. 恢复二次确认、取消不改数据；版本/schema 不兼容/损坏/未知或排除列/外键失败均拒绝且保留原数据；单事务恢复、重建派生汇总；恢复后清章节缓存失败仅降级警告 | `restore-backup` 两段 → `request_restore`（只读最近备份入 pending）→ `confirm_restore` → `RestoreBackup` → `DefaultBackupRepository::restore_backup`（format/schema 校验）→ `SqliteReaderStore::restore_snapshot`（单事务反序删除/正序插入/重建 reading summaries/FK 检查）；`cancel_restore`；`e_basic_maintenance::{backup_restore_roundtrip_is_idempotent_and_excludes_cache,backup_rejects_incompatible_version_and_keeps_data,latest_backup_uses_manifest_exported_at_and_skips_corrupt_files,restore_rejects_unknown_or_excluded_columns_and_keeps_data,restore_succeeds_with_warning_when_cache_clear_fails}` 全部通过 | **A（核心行为/事务/拒绝保留）+ GAP-016（不兼容/损坏错误文本直出 `invalid input:` 与 serde/文件名细节）+ GAP-017（关闭页无 pending 也写「已取消恢复」）**；仅清章节缓存与当前生产仅写章节缓存一致（其他类型缓存清理由 VS-18 提供），多备份选择/删除 UI 属 P1 边界 |
| 5. 诊断报告仅含版本/schema/各域计数/最近备份摘要，不含正文/规则/书签内容；写入独立目录；最近备份读取失败不阻断 | `export-diagnostics` → `MaintenanceFeature::export_diagnostics` → `ExportDiagnosticReport` → `DiagnosticService::{collect_snapshot,write_report}`；`n_export_diagnostics` 3/0（空库、含书/章节/备份计数、无正文、版本注入）；`DiagnosticService` 12 项计数与 schema v11；报告文本核对无正文/规则文本 | **A（报告内容/写入）+ GAP-016（导出失败 `storage error:` + OS 错误）+ OBS-012（成功消息显示本地绝对路径，单行省略易截断）**；完整导出/导入/WebDAV/日志中心属 P2 边界 |
| 6. 应用外观设置（维护页顶部区块）：主题三档/字体缩放三档/封面开关/密度两档即时生效、持久化、与阅读设置隔离；恢复后重载 | `MaintenancePage` 顶部外观区四组回调 → `bindings/appearance.rs` → `AppearanceFeature` → `DefaultSettingsRepository`（`appearance.settings`）；`r_appearance` 5/0（默认/持久化隔离/损坏保留存储并显示错误/备份恢复重载/封面透传）；面板宽度与对比度证据见 `vs-19` 20 张截图 | **A（主链路/持久化/隔离）；`appearance.error` 经 `clean_error_text` 去前缀但仍可能保留解析细节，见 GAP-016 同口径**；外观只影响壳层不改正文（`XY-ARCH-009`） |
| 7. 功能入口：书签/阅读记录/替换净化/TXT 目录/词典分别进入真实页面，不伪造占位；未知索引不崩溃 | `MaintenanceUi.open-entry(index)` → `bindings/maintenance.rs on_open_maintenance_entry`：0→`open_bookmarks_view`、1→`open_home_view`、2..=4→`open_rules_view(state, window, index-2)`；`MaintenanceFeature::open_entry` 仅保留未知/兼容路径并由 `e_basic_maintenance::settings_and_backup_persist_across_restart_and_entries_are_honest` 覆盖 0/1/2/3/4/99 | **A（静态链路/自动化提示）；`XY-IMPL-007 §4` 旧“仅提示入口已保留”描述为历史漂移（GAP-004 暂停类）** |
| 8. UI 回调完整绑定：`MaintenanceUi` 18 属性/15 回调（open/close/refresh-cache/request-clear/request-clear-all/export-backup/export-diagnostics/restore/cancel/open-entry/4 个外观 setter）均由 Rust 绑定；UI 不直连 DB/备份文件/网络 | `ui/page_ui.slint`、`ui/app.slint` 与 `bindings/{maintenance,appearance}.rs` 逐项核对全部绑定；`bindings/maintenance.rs` 只调用 `ReaderSliceHost`/Feature 用例与路由投影，无 `rusqlite`/`std::fs`/`backup_repository` 直连；`ui_gate` 742 0/0、`engine_gate` 0/0 | **A（静态通过；真实点击与窄屏滚动待 host-b 复核）** |
| 9. 宽/窄屏与最新整合原型：维护页滚动、分区标题/按钮/状态条、恢复确认态与取消、外观区块不裁切；菜单/侧栏入口一致 | 最新整合原型 `我的` 账户菜单设置/备份/外观/缓存/诊断/应用信息均进入维护页相应分区（原型各模态说明具备版本化 manifest 备份、清理缓存不影响用户数据、诊断不含正文、外观仅应用壳层）；`MaintenancePage.slint` 内容宽 ≤820、`ScrollView` 高度按 layout-class 计算；历史 `vs-18`/`vs-19` 截图已覆盖 720×520/960×700/1280×800，但当前代码合并后需 host-b 重拍 | **待 host-b 真实 UI 复核（主链路静态通过）；OBS-013（诊断卡固定高度 104 与内容 preferred 高度不完全匹配，历史截图按钮贴底偏紧）** |
| 10. 错误反馈安全中文：备份导出/恢复/诊断导出/缓存概览或清理失败不直出英文前缀、底层 OS 错误、缓存 key、本地绝对路径 | 探针 `host-a/vs06_probe.txt` 实测：`restore_incompatible_error=invalid input: 备份格式版本不兼容: 99（当前支持 1）`；`export_backup_error_display=chapter content unavailable: Not a directory (os error 20)`（Binder `on_export_backup` 还用 `set_maintenance_error(error.to_string())` 覆盖 snapshot）；`export_diagnostics_error_display=storage error: 创建诊断目录失败：File exists (os error 17)`；`clear_cache_snapshot_error=Some("清理音频缓存失败：storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：remove /tmp/.tmpDJWOff/cache/cache-blobs/blocked failed: Is a directory (os error 21)")`（含本地绝对路径）；既有 VS-18 截图 `13_clear_audio_failed_720.png` 也已显示 `storage error:` 前缀 | **GAP-016（D/E-P2，探针+既有截图确认）** |
| 11. 维护页状态生命周期：关闭/重进后不残留上次成功/取消提示，不在无待确认恢复时显示「已取消恢复」 | `bindings/maintenance.rs on_close_maintenance` 无条件 `maintenance_mut().cancel_restore()`；`MaintenanceFeature::cancel_restore` 无条件写 `backup_message = Some("已取消恢复")`；`load()` 不清 `backup_message`；探针：`initial_backup_message=None` → `cancel_restore()` → `load()` → `Some("已取消恢复")` | **GAP-017（D/UI-P2，探针确认）** |
| 12. 已知能力边界（不判 D） | 完整书架导出/导入、WebDAV、日志中心（`XY-IMPL-016 §5` P2）；备份文件选择/多份管理/删除/导入文件选择 UI（`XY-IMPL-007 §6` P1）；`cache_entries`（Explore KV）不统计/不清理、缓存配额/LRU/TTL/离线整书下载（`XY-IMPL-023 §7`）；媒体/图片缓存生产写入尚未启用（当前仅章节缓存生产写入）；诊断/备份目录只增不自动清理；真实外网/Android/托管 CI 受限 | **C（边界）+ OBS-014（备份累积/同步全量解析的性能边界）** |

## 4. 主机 A 实际执行

| 检查 | 结果 | 证据 |
|---|---|---|
| 临时只读探针 `crates/xy-reader-app/tests/vs06_probe.rs`（运行后已删除，不入库） | **1 passed / 0 failed**；输出：`initial_backup_message=None`、`after_close_reopen_backup_message=Some("已取消恢复")`、`backup_id=backup-1000`、`diagnostics_report_path=/tmp/.tmpDJWOff/cache/diagnostics/xingyue-diagnostic-2000.txt`、`diagnostics_message_contains_abs_path=true`、恢复不兼容 `invalid input: 备份格式版本不兼容: 99（当前支持 1）`、导出备份 `chapter content unavailable: Not a directory (os error 20)`、导出诊断 `storage error: 创建诊断目录失败：File exists (os error 17)`、清缓存 `storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：remove /tmp/.tmpDJWOff/cache/cache-blobs/blocked failed: Is a directory (os error 21)`、`probe_done=1` | `host-a/vs06_probe.txt` |
| `cargo test -p xy-reader-app --test e_basic_maintenance --offline -j 1` | **7 passed / 0 failed / 0 ignored**，exit 0（当前环境 uid=1234 非 root，既有 chmod 0o555 用例通过，无需 nobody 复验；不宣称 root 全绿） | `host-a/vs06_e_basic_maintenance.txt` |
| `cargo test -p xy-reader-app --test q_cache_maintenance --offline -j 1` | **3 passed / 0 failed / 0 ignored**，exit 0（缓存概览/分类清理/全量清理/失败保留行/Explore KV 不删除） | `host-a/vs06_q_cache_maintenance.txt` |
| `cargo test -p xy-reader-app --test r_appearance --offline -j 1` | **5 passed / 0 failed / 0 ignored**，exit 0（默认/跨重启隔离/损坏保留原存储/备份恢复重载/封面透传） | `host-a/vs06_r_appearance.txt` |
| `cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1` | **3 passed / 0 failed / 0 ignored**，exit 0（空库报告、用户数据/备份计数不含正文、版本注入） | `host-a/vs06_n_export_diagnostics.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored**，exit 0 | `host-a/vs06_app_lib.txt` |
| 根/桌面壳 `cargo fmt -- --check` | 两者 exit 0 | `host-a/vs06_format_and_gates.txt` |
| `python3 tools/ui_gate.py` / `python3 tools/engine_gate.py` | `ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0 | `host-a/vs06_format_and_gates.txt` |
| schema/文件规模核对 | 迁移 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11` 无 `0012+`；`bindings/maintenance.rs=436`、`MaintenancePage.slint=527`、`bindings/appearance.rs=159`；未新增 >400 行 Rust 文件 | `host-a/vs06_format_and_gates.txt` |

未在主机 A 执行：桌面壳完整测试、根 workspace 全量、真实 UI 与截图（交主机 B）；Android NDK、fixture 200 源私有语料、托管 CI 按既往受限处理。

## 5. 缺口与观察项（详见 `03_gap_register.md`）

- **GAP-016（D/E，P2，主机 A 探针+既有 VS-18 截图确认）**：维护页错误文案直出英文前缀、底层 OS 错误、缓存 key 与本地绝对路径，未复用安全中文映射。实测：
  - 备份恢复版本不兼容：`invalid input: 备份格式版本不兼容: 99（当前支持 1）`；
  - 备份导出目录被占用：`chapter content unavailable: Not a directory (os error 20)`（Binder `on_export_backup` 还把 snapshot 已写入的 `last_error` 用 `error.to_string()` 覆盖）；
  - 诊断导出目录被占用：`storage error: 创建诊断目录失败：File exists (os error 17)`（Binder `on_export_diagnostics` 同样用 `error.to_string()` 覆盖）；
  - 缓存清理失败：`清理音频缓存失败：storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：remove /tmp/.tmpDJWOff/cache/cache-blobs/blocked failed: Is a directory (os error 21)`（含本地绝对路径与内部 key；VS-18 旧截图仅有缩写但仍可见 `storage error:`）；
  - 静态同类：`MaintenanceFeature::{load,refresh_cache_overview,clear_cache,export_backup,request_restore,confirm_restore,export_diagnostics}` 均保存 `error.user_message()` 或 `{error}`；`cache_repository` 的 `clear_error`/`overview_error` 带 `stage/key/底层错误`；`AppearanceFeature` 错误经 `clean_error_text` 仅去前缀仍保留可能技术细节。违反 GAP-011/014 建立的安全中文 UI 口径（原错误只应日志）。
  - 修复方向（未实施）：在 `MaintenanceFeature`（及 `AppearanceFeature` 错误投影）复用 `shared::error_text::safe_error_text` 做动作级安全映射：备份导出/诊断导出/缓存清理失败/概览失败/恢复失败分别给定固定中文兜底（短中文 `InvalidInput` 原因可保留但不拼英文前缀与文件名/OS 细节）；`clear_error` 等仍保留内部错误供日志，但 UI 层不直接显示；Binder `on_export_backup`/`on_export_diagnostics` 不再用 `error.to_string()` 覆盖已映射的 `snapshot.error`（或同样走 safe 映射）；`on_open_maintenance` 的 `已离开阅读页，但{error}` 同样映射；补失败场景文案测试（无 `storage error`/`invalid input`/`chapter content unavailable`/本地路径/`key=`/`os error`）。不改全局 `ReadingError::user_message()`。
- **GAP-017（D/UI，P2，主机 A 探针确认）**：关闭维护页后再次进入，备份区虚假显示「已取消恢复」。`bindings/maintenance.rs on_close_maintenance` 每次关闭都调用 `cancel_restore()`；`MaintenanceFeature::cancel_restore` 无 pending 也写 `backup_message=Some("已取消恢复")`；`load()` 不清 `backup_message`。探针：`initial_backup_message=None` → `cancel_restore()` → `load()` → `Some("已取消恢复")`。用户每次进出设置与维护页都会看到一条绿色强调色的「已取消恢复」，并非真实操作结果；类似地，上次成功导出/恢复/诊断提示也会跨关闭重进长期残留。修复方向：`cancel_restore` 仅在 `pending_restore.take().is_some()` 时写入取消提示（或 Binder 关闭页走静默丢弃 pending，不写消息）；维护页打开/`load()` 时清理一次性的 `backup_message`/`entry_notice`/`cache_message`/`diagnostics_message`（保留 `cache_error`/`last_error` 真实错误与 latest_backup 摘要），既保留恢复成功/降级当次可见提示，又不污染后续进入；补 Host/Feature 状态生命周期测试与 Binder/UI 回归。
- **OBS-012（E-P3，文案/路径口径）**：诊断导出成功消息为 `诊断报告已导出：{绝对路径}`（探针含 `/tmp/.../cache/diagnostics/xingyue-diagnostic-2000.txt`），单行 `overflow: elide` 下长路径会被截断，且与 `XY-IMPL-007 §3`「备份不向 UI 暴露文件路径」口径不一致；可在成功提示中只给文件名/「已写入本地诊断目录，可在诊断目录查看」，或提供打开目录入口（如平台允许）；需确认原型/设计取舍，不单独判 D。
- **OBS-013（UI 布局观察，待 host-b 真实 UI 确认）**：`MaintenancePage.slint` 诊断卡固定 `height: 104px + (diagnostics_message != "" ? 26px : 0px)`；按当前 `PaperButton`（preferred 38px）、`Theme.space-md=12`、`Theme.space-sm=8` 计算内容 preferred 高度约 120px（带消息约 148px），历史截图 `vs-18/05_maintenance_720_rows_scrolled.png` 中按钮底部贴卡底较紧；需 host-b 核对 1280×800/720×520/960×700 及外观错误态/恢复确认态是否有按钮压缩、底边距不足或文字截断；功能入口卡 264px 与内容 preferred 约 266px 也需顺带核对。若确认压扁/溢出再定级，不提前判 D。
- **OBS-014（性能/UX 边界）**：`MaintenanceFeature::load()` 每次进页同步调用 `latest_backup` → `FileBackupArchive::list_ids` + `read_to_string` + `parse_envelope` 遍历全部 `.json` 备份并逐份解析；当前无备份删除/清理 UI，长期使用会累积文件并拖慢进页/恢复确认。属 `XY-IMPL-007 §6` 多份管理未落地的延伸边界，建议后续在备份管理任务中处理（保留最近 N 份或按需读取最新 manifest）；当前不判 D。
- **C 边界（不判缺口）**：完整书架导出/导入、WebDAV、日志中心（`XY-IMPL-016 §5` P2）；备份文件选择/删除/多份管理/导入文件选择 UI（`XY-IMPL-007 §6` P1）；`cache_entries` Explore KV 不统计/不清理、无缓存配额/LRU/TTL/离线整书下载（`XY-IMPL-023 §7`）；当前生产仅写章节缓存（`content_cache_entries` 其余类型为预留/测试）；Android NDK/fixture 200 源/私有语料/托管 CI/真实外网受限；旧实现记录（`XY-IMPL-007/016/023/024`）路径与数据集清单/入口描述历史漂移同 GAP-004 暂停类，待文档收口统一补注。

## 6. 主机 B 复核清单与分工（已执行完成，见 §8）

- **主机 A（本机，2 vCPU / 3.9 GiB）已完成**：五层链路静态核对、轻量测试（`e_basic_maintenance`/`q_cache_maintenance`/`r_appearance`/`n_export_diagnostics`/`app lib`）、临时只读探针（源码已删）、fmt/两门禁、审计文档与缺口登记；不跑桌面壳完整测试/根全量/真实 UI。
- **主机 B（5 vCPU / 8.2 GiB，待恢复）**：基于 `origin/task/vs06-audit-a` 最新提交建 `task/vs06-audit-b`，仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs06-b*` 证据，不改业务代码/UI/schema/依赖；不碰暂停项与 GAP-012。若 VS-05 主机 B 复核仍待做，可先完成 VS-05 `task/vs05-audit-b`（`07_vs05_audit.md §7`），再执行本片。
- **自动化**：桌面壳 `cargo test --offline -j 1`、根 workspace `--no-fail-fast --offline -j 1`、`e_basic_maintenance`、`q_cache_maintenance`、`r_appearance`、`n_export_diagnostics`、`xy-reader-app --lib`、`xy-doctor`、根/桌面壳 fmt、`ui_gate`、`engine_gate`、schema v11 无 `0012+`、桌面 build（记录当前环境是否为 root；非 root 7/0 直接记录，不宣称 root 全绿）。
- **真实 UI（Xvfb+openbox，宽 1280×800 / 窄 720×520 / 960×700，独立隔离数据目录）**：
  1. 入口与主链路：书架/侧栏/账户菜单进入「设置与维护」；1280 与 720 检查应用外观/缓存概览/诊断/备份与恢复/功能入口分区、滚动可达、无裁切；返回/关闭回书架；从阅读页快捷键进入时先保存阅读进度再进入维护页并提示任何离页错误（若可触发）。
  2. 缓存：空缓存（清理全部禁用、无大段空白）、章节缓存+其他类型（按 kind 行/Other 仅展示）、刷新概览、分类清理确认/取消/成功、全量清理确认、清理失败（注入 `relative_path` 为目录）观察 UI 文案是否含英文前缀/key/绝对路径（GAP-016）；确认清理后书架/进度/书源/订阅/设置不变。
  3. 备份/恢复：空备份「最近备份：暂无」；导出备份成功→最近备份摘要+消息+文件落盘且无缓存/正文；再次导出观察同毫秒/多份累积；点「从备份恢复」进入确认态（按钮换「确认恢复/取消」）→取消；改数据后再恢复→确认→书架/进度/设置/外观/书源/订阅恢复、章节缓存清理；篡改/损坏/不兼容/未知列备份分别验证拒绝且数据保留、UI 文案（GAP-016）；关闭页面再进观察是否显示虚假「已取消恢复」（GAP-017）及上次消息残留。
  4. 诊断：空库/有数据/备份后导出诊断，核对文件内容（版本/schema/计数/最近备份，无正文/规则/书签备注）、UI 消息绝对路径与单行省略（OBS-012）；目录被占用失败文案（GAP-016）；导出诊断不修改业务表。
  5. 外观：主题/字号/封面/密度即时生效写 `appearance.settings`、`reader.settings` 不变、重启保持、备份恢复后重载、损坏 `appearance.settings` 进页错误态与旧值保留（观察 `appearance-error` 文案是否含细节、错误态卡片高度/OBS-013）。
  6. 功能入口与恢复：书签/阅读记录/替换净化/TXT 目录/词典点击进入真实页并返回；在维护页退出重启恢复；Alt+Left/Alt+Right 返回/前进边界。
  7. 新问题探索：宽/窄屏布局、状态条残留、恢复确认态、诊断卡按钮贴底/压缩（OBS-013）、长文本省略、按钮可点击性/键盘焦点、重启保持、DB 快照核对（用户表/缓存表/设置 key）。
- **回传**：仅推送 `task/vs06-audit-b`（基于 `origin/task/vs06-audit-a` 最新提交），禁止 force push/改写已推送历史/推 main；报告 `remote-vs06-b.md`、日志 `remote-vs06-b-*.txt`、截图 `remote-vs06-b-screenshots/`、DB 快照 `remote-vs06-b-db-*.txt`；逐条确认 GAP-016/017、OBS-012/013/014 与新增问题，如实登记受限项（Android NDK、fixture 200 源私有语料、托管 CI、真实外网）。

## 7. 可直接转发主机 B 提示词（VS-06；已执行完成，保留历史）

```text
你负责星阅项目 VS-06「基础维护」阶段 2 只读复核（主机 B）。仓库 git@gitee.com:liangjiahe-gitee/xingyue-review.git，分支基于 origin/task/vs06-audit-a 最新提交创建 task/vs06-audit-b；只允许推送 task/vs06-audit-b，禁止 force push、改写已推送历史或推送 main。如 VS-05 主机 B 复核尚未完成，先按 docs/test/evidence/ui-backend-audit-20261227/07_vs05_audit.md §7 完成 VS-05，再做本片。

先读：docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md、docs/test/evidence/ui-backend-audit-20261227/08_vs06_audit.md、03_gap_register.md、01_slice_audit_matrix.md、02_ui_delta_matrix.md、04_evidence_index.md、XY-IMPL-007/016/023/024（旧路径映射 apps/reader-desktop 与 xy-reader-app/store）、XY-ARCH-005/007/008/009/011、XY-DESIGN-004/005/006、XY-PLAN-016、XY-SPEC-003 v1.5、XY-SPEC-007 v2.0，以及最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html 的「我的」账户菜单/设置/备份/外观/缓存/诊断说明。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项和 GAP-012。

本轮目标：验证 VS-06 维护页主链路（缓存概览/分类清理/全量清理、备份导出/二次确认恢复/拒绝不兼容、诊断导出、应用外观基础设置、功能入口真实跳转、宽窄屏/重启恢复），重点复核主机 A 新增的 GAP-016（维护页错误文案直出英文前缀/OS 错误/缓存 key/绝对路径）、GAP-017（关闭维护页重进备份区显示虚假「已取消恢复」）、OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡高度/按钮贴底或压缩）、OBS-014（备份累积与进页同步解析），并探索新问题；初检阶段只回传证据，不直接修复。

环境：5 vCPU / 8.2 GiB，CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target，PATH="$HOME/.cargo/bin:$PATH"，cargo 一律 --offline -j 1；真实 UI 用 Xvfb+openbox，宽 1280×800 / 窄 720×520 / 960×700，独立隔离数据目录，不访问外网。

自动化（真实运行并保存日志）：
- 桌面壳：cd apps/reader-desktop && cargo test --offline -j 1；
- 根 workspace：cargo test --workspace --no-fail-fast --offline -j 1；记录当前是否 root；若既有 root 权限项 e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails 失败，用同一二进制 nobody 复验并如实登记，不宣称 root 全绿；
- 目标：cargo test -p xy-reader-app --test e_basic_maintenance --offline -j 1；q_cache_maintenance；r_appearance；n_export_diagnostics；cargo test -p xy-reader-app --lib --offline -j 1；cargo test -p xy-doctor --offline -j 1；
- fmt：根 cargo fmt --all -- --check 与桌面壳 --manifest-path apps/reader-desktop/Cargo.toml -- --check；python3 tools/ui_gate.py；python3 tools/engine_gate.py；桌面壳 cargo build --offline -j 1；核对 schema 仍 v11 无 0012+。

真实 UI（至少 25～35 张截图 + DB 快照 + 报告）：
1) 入口/主链路：从侧栏/账户菜单/阅读页快捷键进入「设置与维护」，1280、720、960 检查应用外观/缓存概览/分 kind 行/诊断/备份与恢复/功能入口滚动与布局、返回书架；从阅读页进入检查先保存进度（可观察 DB）。
2) 缓存：空缓存（禁用清理全部、空态无大空白）；造章节+其他 kind 数据（可用 DB/夹具）核对概览 6 行顺序/条数/字节/最近访问/Other「仅展示」；刷新概览；分类清理确认/取消/成功；全量清理确认；注入 `relative_path` 为目录触发清理失败，截图/记录错误文案是否含 `storage error:`、`key=`、绝对路径，并核对失败行保留、用户数据不变。
3) 备份/恢复：空态「最近备份：暂无」；导出备份→最近备份摘要+消息+文件存在（核对 JSON manifest/版本/schema/18 数据集且无缓存/正文）；点「从备份恢复」进入确认态→取消；改数据后再次确认恢复→核对书架/进度/设置/外观/书源/订阅恢复、章节缓存清理、恢复成功提示；篡改 format_version/schema、损坏 JSON、未知/排除列分别恢复→核对拒绝且原数据保留、截图 UI 错误文案（GAP-016）；关闭维护页再进入（无 pending 恢复）截图确认是否显示虚假「已取消恢复」（GAP-017）及上次成功/取消/诊断消息是否跨进页残留。
4) 诊断：空库/有数据/有备份导出诊断，核对文件内容（版本/schema/计数/最近备份、无正文/规则/书签备注）；截图成功消息（绝对路径/OBS-012）；把 diagnostics 路径替换为文件触发导出失败，记录 UI 文案（GAP-016）。
5) 外观：主题三档/字体三档/封面/密度即时生效并写 `appearance.settings`、`reader.settings` 不变；重启保持；导出备份→修改外观→恢复→外观与阅读设置恢复；损坏 `appearance.settings` 重启进入维护页核对错误态/旧值与卡片高度（OBS-013）。
6) 功能入口：书签/阅读记录/替换净化/TXT 目录/词典逐一点击进入真实页并返回；维护页重启恢复；返回/前进边界。
7) 新问题：检查诊断卡按钮是否被压缩/贴底（OBS-013）、功能入口卡底部间距、恢复确认态高度、长文本省略、状态条残留、键鼠焦点、窄屏裁切，并核对 DB 用户表/缓存表/settings keys 前后一致。

回传要求：仅提交并推送 task/vs06-audit-b（基于 origin/task/vs06-audit-a），只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs06-b* 证据（报告 remote-vs06-b.md、日志 remote-vs06-b-*.txt、截图 remote-vs06-b-screenshots/、DB 快照 remote-vs06-b-db-*.txt）；报告中逐条给出自动化命令真实结果、GAP-016/017 与 OBS-012/013/014 确认/未复现、新增问题（现象/截图/复现/根因初判）、受限未执行项（Android NDK、fixture 200 源私有语料、托管 CI、真实外网如实登记）。不要修代码、不要推 main、不要假称未执行项通过。
```

## 8. 主机 B 真实 UI/自动化复核（2026-12-28，已完成）

- 分支/基线：`task/vs06-audit-b @ c16ddf8`，基于 `origin/task/vs06-audit-a @ daed518`；独立工作树 `/workspace/xy-vs06-b`；只读复核，仅新增 `remote-vs06-b*` 证据，未改业务代码/UI/schema/依赖，未触碰暂停项与 GAP-012。
- 环境：5 vCPU / 8.2 GiB 无 swap，uid=0 root；Xvfb `:99` + openbox，1280×800 / 720×520 / 960×700，隔离数据目录 `/tmp/vs06-ui-data`，不访问外网。
- 自动化：
  - 桌面壳 build exit 0；桌面壳 test **34 passed / 0 failed / 2 ignored**；
  - 根 workspace `--no-fail-fast` **418 passed / 1 failed**（唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`），同一二进制 `nobody` 复验 **7 passed / 0 failed**，有效 **419/0**（未宣称 root 全绿）；
  - `e_basic_maintenance` root 6 passed/1 failed、`nobody` 7/0；`q_cache_maintenance` 3/0；`r_appearance` 5/0；`n_export_diagnostics` 3/0；`xy-reader-app --lib` 30/0；`xy-doctor` 7/0；
  - 根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11` 0/0；schema 止于 `0011_normalize_book_groups.sql`，`LATEST_SCHEMA_VERSION=11` 无 `0012+`。
- 真实 UI 主链路：账户菜单 6 项均进入维护页对应分区；1280/960/720 宽窄屏完整滚动无横向裁切；空缓存「共 0 条 · 占用 0 B」「当前没有可清理的缓存」「清理全部缓存」禁用；7 条注入缓存 6 行固定顺序（章节/图片/音频/视频/文章/其他）、条数/字节/最近访问正确、Other「仅展示」；图片分类清理二次确认→取消→确认成功；全量清理失败行保留、用户表不变；备份导出 manifest `format_version=1/schema=11/18 数据集` 无缓存/正文；连续导出累积 3 份并指向最新摘要；两段恢复取消/确认后外观与脏 key 清除、章节缓存清理、书架/章节恢复、提示「已恢复备份 …（18 个数据集）」；外观四组即时生效与隔离、损坏 `appearance.settings` 错误态保留旧值并自动 +30px 无裁切；功能入口书签真实页返回/Alt+Right 恢复；维护页关闭重启恢复干净；阅读翻页进度写入 DB。
- **GAP-016 确认（D/E-P2）**：真实 UI 全部路径复现——清缓存失败 `storage error: 清理缓存失败（删除缓存文件阶段，key=audio:track1）：remove /tmp/...`；备份版本不兼容 `invalid input: ...`；损坏 JSON `invalid input: ... invalid data: ... line ...`；未知列 `invalid input: ... evil_unknown_column`；诊断目录冲突 `storage error: 创建诊断目录失败：File exists (os error 17)`；外观损坏 `外观设置 JSON 无效：key must be a string at line 1 column 2`；各拒绝场景原数据保留（截图 10/17/18/19/20/32，DB 快照）。
- **GAP-017 确认（D/UI-P2）**：取消恢复后关闭重进（截图 15）与成功恢复后关闭重进（截图 25）均在无 pending 恢复时显示「已取消恢复」，上次成功提示不跨进页保留；进程重启后干净（33）。
- **OBS-012 确认**：诊断成功消息 `诊断报告已导出：/tmp/vs06-ui-data/cache/diagnostics/xingyue-diagnostic-1798415496178.txt`，暴露本地绝对路径且跨关闭重进残留（16/23）。
- **OBS-013 确认并升级 GAP-082**：诊断卡固定 104px（带消息 130px），「导出诊断」按钮约 30px 低于 `PaperButton` preferred 38px、下缘距卡底约 8–12px；1280×800/960×700/720×520 均见压缩/贴底（04/11/29/23），外观错误态自动 +30px 无裁切；功能入口卡 264px 5 按钮未见明显压缩。按初检“确认压扁/再定级”口径在 `03_gap_register.md` 升级为 **GAP-082（D+UI，P3）**。
- **OBS-014 确认**：无备份清理/删除 UI，两次追加导出后 `backups/` 累积 3 份 `.json`，进页同步解析全部并取最新摘要（34）。
- **新增 GAP-080（D+UI，P2，主机 B 真实 UI 确认，原 N1）**：错误条在滚动内容首行、非吸顶区，底部操作失败时当前视口看不到错误，需手动滚到顶；且错误条在随后成功的外观修改等操作后仍残留（`MaintenancePage.slint` 将 `root.error` 放在 `ScrollView` 内首行；`MaintenanceFeature::last_error` 仅维护页动作成功时清，`AppearanceFeature` 成功不清维护页错误槽）。详见 `03_gap_register.md`。
- **新增 GAP-081（D+UI，P3，主机 B 真实 UI 确认，原 N2）**：0 条缓存分类行显示「0 条 · 0 B · 从未访问」但「清理」按钮仍可点击（09）；`MaintenancePage.slint` `CacheKindRow` 结构缺条目数/禁用态，`PaperButton` 未绑定 `entry_count > 0`。详见 `03_gap_register.md`。
- 受限未执行：Android NDK / fixture 200 源私有语料 / 托管 CI 未执行；不访问外网；导出目录占用与 `on_export_backup`/`on_export_diagnostics` 的 `error.to_string()` 覆盖分支未在真实 UI 触发（以诊断目录冲突验证同类文案）；读屏器可访问性未实测。
- 结论：VS-06 主链路、宽窄屏、缓存/备份/诊断/外观/功能入口与重启恢复均可用；GAP-016/017 与 OBS-012/013/014 全部确认复现，新增 GAP-080/081/082；**暂不判 A**，待用户确认修复批次后修复 + 主机 B 真实 UI 复验。
