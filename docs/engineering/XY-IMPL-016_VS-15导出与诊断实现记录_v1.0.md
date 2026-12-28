# XY-IMPL-016：VS-15「导出与诊断」实现记录 v1.0

> 依据：`XY-ARCH-005` v1.1 §8.1 / §8.2、`XY-DESIGN-004` v1.1、`XY-DESIGN-003` v0.4（S20 导出诊断日志）、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 切片边界

`XY-DESIGN-004` 与 `XY-ARCH-005` §8.2 将「书架导出/导入、WebDAV 上传、日志中心」列为 P2；本切片按文档边界只落地 **应用诊断报告导出**：

- 导出内容仅含：生成时间（Unix ms）、应用版本、数据库 schema 版本、各域数据量（书籍、章节、本地 TXT 书、书签、书源、订阅源、订阅条目、阅读会话、替换规则、TXT 目录规则、词典规则）、最近备份摘要（备份 ID、schema 版本、数据集数量）；
- 报告为纯文本，写入应用诊断目录（`<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`）；
- 不包含章节正文、规则内容、书签备注、订阅正文等用户隐私内容；
- 不包含：完整书架导出/导入、WebDAV 同步、日志采集/查看中心（P2）。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | 新增端口 `reader/ports/diagnostics_port.rs`：`DiagnosticSnapshot`（12 项计数 + schema 版本）、`DiagnosticsPort::{collect_snapshot, write_report}`；新增用例 `reader/usecases/export_diagnostic_report.rs`：`ExportDiagnosticReport` 组合 `DiagnosticsPort` 与 `BackupPort`，生成 `DiagnosticReport { file_path, content, generated_at }`，最近备份读取失败时在报告中注明而不阻断导出；接入 `reader/mod.rs` 与 `lib.rs` 导出。 |
| Data | 无改动。 |
| Platform | 新增 `diagnostics.rs`：`DiagnosticService` 持有 `Arc<SqliteReaderStore>` 与输出目录，`collect_snapshot` 用只读 `COUNT(*)` 统计各表并读取 schema 版本，`write_report` 校验文件名（拒绝空名、路径分隔符与 `..`）、创建目录并写文件；`lib.rs` 导出 `DiagnosticService`。 |
| Feature | `MaintenanceFeature` 注入 `ExportDiagnosticReport`，状态新增 `diagnostics_message`，新增 `export_diagnostics(now_ms, app_version)`；失败写入 `error`，成功写入导出路径消息。 |
| Host | `bootstrap` 在 `assemble_from_path` / `assemble_in_memory` 计算 `cache_dir/diagnostics` 并传入 `assemble`；构造 `Arc<dyn DiagnosticsPort>` 注入维护 Feature，备份端口克隆给诊断用例与维护用例。 |
| UI | `app.slint` 维护页新增「诊断导出」区块：说明文字、「导出诊断报告」按钮与消息展示；新增属性 `maintenance-diagnostics-message` 与回调 `export-diagnostics`。`bindings/maintenance.rs` 映射消息；`main.rs` 接入 `on_export_diagnostics`。 |

## 3. 数据与不变量

- 无数据库迁移，schema 版本保持 9；
- 诊断报告写入独立目录，不进入本地备份数据集、不修改任何权威表；
- 计数覆盖当前全部 11 张既有业务表（`books`、`chapters`、`bookmarks`、`book_sources`、`subscription_sources`、`subscription_articles`、`reading_sessions`、`replace_rules`、`txt_toc_rules`、`dict_rules`、`local_book_files`），新增表须同步更新统计；
- 报告只含聚合计数与版本信息，不含正文与规则文本。

## 4. 验证

- 新增 `crates/xy-reader-host/tests/n_export_diagnostics.rs`（2 项）：
  - `diagnostics_report_exports_empty_database_with_schema_and_version`：空库导出，文件位于 `diagnostics` 目录、文件名含时间戳，内容含应用版本、schema 9、零计数与「最近备份: 无」，Feature 消息包含「诊断报告已导出」；
  - `diagnostics_report_counts_user_data_and_recent_backup`：1 本书 2 章并导出备份后，报告含书籍 1、章节 2、最近备份 ID 与 `schema v9`，且不含章节正文。
- 全量测试：**61 项通过**（Core 10 + Platform 6 + Host 45），无失败；
- UI 构建：`cargo build --manifest-path apps/reader-slice/Cargo.toml` 通过（仅既有 5 处未使用导入告警）。

## 5. 交付与后续

- 本记录与 `00-项目文档总索引.md` v4.5 一并交付；
- **既定 VS-01～VS-15 切片至此全部完成**；
- **口径更正（2026-12-24，见 `XY-IMPL-018`）**：“P1 全部完成”不成立；P1 仍有余项与 P0 发现页缺口，已立项为 **VS-16～VS-21**，见 `XY-PLAN-006 v1.0`；今日阅读目标裁定为 P1（VS-20）；
- 后续 P2 评估：书架导出/导入与 WebDAV 同步、日志中心、首页模块管理/自定义集合、多端适配。

## 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，GAP-055）

- 维护页诊断导出改后台 `DiagnosticsExportTask` + `MaintenanceState.diagnostics_busy` + `RequestGenerations.diagnostics`，提交失败写安全错误复位 busy；旧同步 `export_diagnostics` 保留为任务+归并兼容入口；真实 UI/大批量备份待复核。

## 补充注记（2026-12-28，GAP-054，`XY-PLAN-021 §13`）

- 诊断报告已升级为 `[数据量 22 表]` 全量计数 + `[平台能力矩阵摘要（XY-ARCH-009 基线，不代表本机实测结论）]` + `[最近错误摘要]` + 本地备份；`xy-doctor diagnostics` 同步快照字段并避免重复 `cache_entries` 行。旧“schema 9 / 11 表”表述以本注记与 `XY-SPEC-003` 补充为准。
