# XY-IMPL-007：VS-06「E2 基础维护」实现记录 v1.0

> 依据：`XY-ARCH-005` v1.1 §E2、`XY-ARCH-007` v1.1、`XY-SPEC-007` v2.0 §E 设置/缓存/备份、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

按 A → B → D → E2 → P1 的既定顺序，VS-06 落地 **E2 基础维护**：

- 设置/维护页：缓存管理、本地备份导出/恢复、阅读与规则入口聚合；
- 清缓存只走 `ContentCacheRepository` 的 `chapter` 范围，不触碰任何用户权威表；
- 本地备份使用带 manifest 的版本化 JSON 文件，导出用户权威数据，排除缓存、正文缓存字段与敏感凭证；
- 恢复前二次确认；校验 manifest 格式版本与当前 schema 版本；不兼容直接拒绝且不改数据；恢复在单事务内完成，失败回滚；
- 书签、阅读记录、替换净化、TXT 目录规则、词典规则只做入口边界，不伪造数据；具体 P1 切片再落地。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `reader/backup.rs`（`BackupManifest` / `BackupInfo` / `BackupRestoreOutcome` / `BACKUP_FORMAT_VERSION`）；`reader/ports/backup_port.rs`（`BackupPort`）；`reader/usecases/` 新增 `clear_chapter_cache.rs`、`create_backup.rs`、`latest_backup.rs`、`restore_backup.rs`。 |
| Data | `reader/source/backup_store.rs` 定义 `BackupStore`（快照导出/事务恢复）与 `BackupArchive`（备份文件读写，不暴露路径）；`reader/repository/backup_repository.rs` 实现 `DefaultBackupRepository`，负责 manifest 序列化、版本校验与恢复流程。 |
| Platform | `backup/file_backup_archive.rs` 实现本地 JSON 备份归档（原子写入、按 ID 排序取最近备份）；`database/stores/backup_store.rs` 为 `SqliteReaderStore` 实现权威表导出/恢复，按父表→子表插入、子表→父表删除，恢复后执行 `pragma_foreign_key_check`。 |
| Feature | `settings/maintenance.rs` 新增 `MaintenanceFeature` / `MaintenanceState` / `MaintenanceEntry`；恢复采用“请求确认 → 确认执行”两步；恢复成功后清理派生章节缓存，避免旧正文与恢复后的权威数据不一致。 |
| Host | `bootstrap.rs` 组装 `DefaultBackupRepository` 与 `FileBackupArchive`（数据目录 `backups/`）；新增 `maintenance()` / `maintenance_mut()`、`app_version()`、`refresh_after_restore()`（重新加载设置并同步排版）。 |
| UI | `app.slint` 新增「设置与维护」页与书架入口按钮；`bindings/maintenance.rs` 统一映射维护状态；`main.rs` 注册清缓存、导出、恢复二次确认、取消与入口回调；恢复成功后刷新设置与书架。 |

## 3. 备份边界

- manifest 字段：`format_version`、`schema_version`、`exported_at`、`app_version`、`datasets`；
- 包含数据集（逻辑名）：`sources`、`source_groups`、`book_series`、`books`、`chapters`、`reading_progress`、`source_group_members`、`book_groups`、`book_group_members`、`reader_settings`、`subscription_sources`、`subscription_articles`；
- 排除：`content_cache_entries`、缓存文件、`cache_entries`（当前模型未启用）、正文缓存字段（`subscription_articles.content` / `content_key`）及敏感凭证；
- 不写绝对路径；备份文件由 Platform 归档层管理，Core/Feature/UI 不接触文件路径；
- 版本不兼容（格式版本或 schema 版本不一致）直接返回 `InvalidInput`，保留现有数据。

## 4. 界面说明

- 书架右上角新增「设置」入口；
- 缓存管理：显示「清除章节缓存」及结果提示；
- 本地备份：显示最近备份摘要，提供「导出本地备份」「恢复最近备份」；恢复需再次点击确认或取消；
- 阅读与规则入口：书签、阅读记录、替换净化、TXT 目录规则、词典规则；点击只提示入口已保留与后续归属，不展示伪造列表/数据。

## 5. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 18（A 1 / B 1 / C 11 / D 1 / E2 4）= **34 passed**；
- 新增 `crates/xy-reader-host/tests/e_basic_maintenance.rs` 覆盖：缓存清理不变量、备份往返与幂等、备份排除缓存/正文、坏版本拒绝且保留数据、设置与备份跨重启、入口不伪造数据；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 6. 后续未落地（P1）

- 书签/阅读记录真实数据表与页面（依赖统计/书签数据设计）；
- 替换净化、TXT 目录规则、词典规则的管理列表与规则执行（规则数据归 Source 域）；
- 备份文件选择/删除/多份管理 UI（当前按最近备份恢复；底层归档已支持多文件）；
- 订阅条目正文缓存按 `article-content` 范围的独立清理入口。

## 第十批补充（2026-12-28，剩余 OBS 收口）

- **OBS-014**：`FileBackupArchive` 保留最近 10 份本地备份，按 ID 升序清理更早归档；新增按目录文件指纹缓存的最近备份 ID，最新备份未变时不重复解析全部归档，文件变化/损坏时回退完整扫描，仍按 `manifest.exported_at` 选最新可用备份。
- **OBS-042**：`CacheClearResult` 增加 `failed_entries`；缓存清理遇到单条失败保留该行并继续尝试其余条目，只要全部失败返回原错误，部分失败返回已清理/失败/释放统计；Feature 部分失败不显示成功文案，提示「清理 X 缓存部分失败：已清理 N 条，剩余 M 条清理失败，请稍后重试」并以失败结果结束，防止下拉概览误清错误条。
- 约束：schema v11 不变、无新依赖/`Cargo.lock` 变更；保持 `XY-DESIGN-006` 纸墨错误文案与 `XY-SPEC-004` 维护页验收口径。
