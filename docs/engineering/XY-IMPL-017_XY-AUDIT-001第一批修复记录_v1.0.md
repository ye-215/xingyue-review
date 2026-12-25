# XY-IMPL-017：XY-AUDIT-001 第一批问题修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-24 |
| 依据 | `XY-AUDIT-001 v1.0` 第一批（正确性 / 数据一致性 / 高优先级） |
| 基线 | `crates/xy-reader-*`、`apps/reader-slice`；schema 版本 9，无迁移变更 |
| 结果 | 65 项测试通过；`apps/reader-slice` 构建通过；修改文件已 `rustfmt` |

## 1. 修复项

| 审计编号 | 问题 | 修复 |
|---|---|---|
| 11-1 | 换源替换目录与进度更新分步执行，失败可能留下半成品；书签未随目录重定位 | Core 新增 `library/content_relocation.rs`（章节标题精确匹配优先，否则旧序号 clamp，提供进度与书签重定位）；`BookRepository::replace_book_with_chapters` 扩为单事务整书替换（书、目录、本地文件映射、进度、书签）；`SwitchBookSource` 先算重定位结果再原子写入，不再吞错 |
| 13-1 / 13-2 | 本地导入先写书再写目录/进度，非原子；同路径重导后进度与书签仍指向旧章节 | `ImportLocalTxtBook` 重导时读取旧进度/书签并重定位，与书、目录、本地文件映射同事务写入；`AddBookToShelf` 改用同一原子替换接口 |
| 07-1 | 桌面端关闭窗口未保存进度/未结束会话 | UI 注册 `on_close_requested`：阅读中调用 `on_app_background(now)`，否则 `finish_session(now)`；失败记录 stderr 后仍隐藏窗口 |
| 06-5 / 15-2 | 备份与诊断中的应用版本来源于 host 包版本，非应用版本 | Host 新增 `app_version` 字段、`with_app_version` 与 `app_version()`；UI 启动时注入 `env!("CARGO_PKG_VERSION")`（0.1.0） |
| 06-3 / 06-4 | 以文件名字典序选最新备份；损坏备份未跳过；恢复行键未校验列名 | `BackupArchive` 改 `list_ids()`，`latest_backup` 遍历全部 manifest 按 `exported_at` 最大（相同取 backup_id 字典序大）选最新，坏文件跳过，全坏时明确报错；`restore_snapshot` 用 `PRAGMA table_info` 生成列白名单，拒绝未知列与禁止恢复列，SQL 列名来自白名单并加引号 |

## 2. 涉及文件

- Core：`crates/xy-reader-core/src/library/content_relocation.rs`（新）、`library/ports/book_repository.rs`、`library/usecases/{switch_book_source,import_local_txt_book,add_book_to_shelf}.rs`、`library/mod.rs`、`reader/usecases/save_reading_progress.rs`
- Data：`crates/xy-reader-data/src/library/{source/book_store,repository/book_repository}.rs`、`reader/{source/backup_store,repository/backup_repository}.rs`
- Platform：`crates/xy-reader-platform/src/database/stores/{book_store,backup_store}.rs`、`backup/file_backup_archive.rs`
- Host / UI：`crates/xy-reader-host/src/{bootstrap,lib}.rs`、`apps/reader-slice/src/main.rs`
- 测试：`crates/xy-reader-host/tests/{j_book_switch,l_local_import,e_basic_maintenance,n_export_diagnostics}.rs`；`crates/xy-reader-host/Cargo.toml` 增加测试用 `serde_json`

## 3. 新增测试

- `j_book_switch`：换源后书签 `chapter_id` 指向新章节，`chapter_index` / `chapter_title` / 偏移保留。
- `l_local_import::reimport_relocates_progress_and_bookmarks_to_new_catalog`：文件开头插入“序章”后同路径重导，书不新增、目录变 3 章，进度与书签按标题重定位到新第 3 章并更新 `chapter_id`，本地文件映射保留。
- `e_basic_maintenance::latest_backup_uses_manifest_exported_at_and_skips_corrupt_files`：按 manifest `exported_at` 而非文件名选最新，损坏的字典序最大文件被跳过并可恢复。
- `e_basic_maintenance::restore_rejects_unknown_or_excluded_columns_and_keeps_data`：备份行含未知列 / 注入式列名时恢复拒绝且原数据不变。
- `n_export_diagnostics::app_version_is_injected_before_backup_and_diagnostics`：`with_app_version("0.1.0")` 后备份 manifest 与诊断报告版本一致。

## 4. 验证

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：65 项通过（Core 10、Platform 6、Host 49）。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：通过（仅保留既有 5 处 `use super::*` 未使用告警）。
- 关窗钩子无桌面自动化测试，仅完成编译验证；需在 Windows 实机手测“阅读中关闭窗口后重开续读”。

## 5. 未纳入本批（仍留在 XY-AUDIT-001）

- 清缓存失败反馈（06-2）、P1 缺项（发现页无切片、书架分组/多选/拖拽/书籍信息、缓存查看、应用外观、词典、今日阅读目标）、文档冲突与同步欠账、横向规范项（`main.rs`/`app.slint` 拆分、全仓 `cargo fmt`、`let _ =` 清理）等，待后续批次处理。
