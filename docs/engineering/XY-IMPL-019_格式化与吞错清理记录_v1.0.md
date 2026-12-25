# XY-IMPL-019：XY-AUDIT-001 格式化与吞错清理记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-24 |
| 依据 | `XY-AUDIT-001` §6 第三批第 9 条；`XY-PLAN-006` 横切整改 R-1（格式化与 `let _ =` 清理） |
| 基线 | `crates/xy-reader-*`、`apps/reader-slice`；schema 版本 9，无迁移变更 |
| 结果 | `cargo fmt` 两个 workspace 通过；新基线 `let _ =` 清零（0 处）；66 项测试通过；`apps/reader-slice` 构建通过且无告警 |

## 1. 格式化

- 根 workspace：`cargo fmt --all`（覆盖 `crates/xy-reader-*` 及仓库内既有 crate；旧 `apps/android` 不参与构建但按根格式统一）。
- UI workspace：`cargo fmt --manifest-path apps/reader-slice/Cargo.toml`。
- 复核：两个 `cargo fmt -- --check` 均通过（`FMT_OK`）。

## 2. 吞错清理（按层）

### Core / Data

| 位置 | 原行为 | 处理 |
|---|---|---|
| `core/subscription/usecases/refresh_subscription.rs` | 抓取失败后 `let _ = record_refresh_failure(...)` | 记录失败状态也失败时返回 `ReadingError::Storage`，同时保留原始抓取错误与记录错误 |
| `data/reader/chapter_content.rs` | 缓存元数据写入 `let _ = upsert_cache_entry` | 写入失败输出 stderr；缓存是派生数据，不阻断正文展示 |
| `data/search/discovery_fixture.rs` | `let mut first` + `let _ = &mut first` 死代码 | 去掉 `mut` 与死代码 |

### Feature

| 位置 | 原行为 | 处理 |
|---|---|---|
| `feature/reader/feature.rs` `begin_session` | 结束上一段会话 `let _ = finish_session` | 失败记入 `last_error`（不阻断开新书/新章） |
| `feature/reader/feature.rs` `on_app_background` | 保存进度后 `let _ = finish_session` | 两项都执行；进度失败优先返回，会话失败记入 `last_error`，双失败保留会话日志 |
| `feature/settings/maintenance.rs` `confirm_restore` | 恢复成功后 `let _ = clear_cache.execute()` | 恢复仍成功返回，但清缓存失败写入 `backup_message` 降级提示（“已恢复备份…，但缓存清理失败…；请到缓存管理手动重试”）与 `last_error` |
| `feature/subscription/feature.rs` | `let _ = load_sources()` / `let _ = load_articles()` | 去掉 `let _`；失败仍写入 `sources_state/articles_state=Error` 由界面展示 |

### Host 测试

- `g_bookmarks.rs`、`h_rules.rs` 中 `let _ = clear_chapter_cache()` 改为 `.unwrap()` 断言成功。

### UI（`apps/reader-slice`）

| 位置 | 处理 |
|---|---|
| `bindings/subscription.rs` | `refresh_subscription_sources/articles` 删除冗余 `ids` 返回值与 `let _ = ids`，改为无返回值直接刷新，错误通过窗口 `sub_message` 展示 |
| `bindings/bookshelf.rs` | `refresh_shelf_view` 去除无意义 `Result` 返回，改为直接刷新（内部已写 `error_text`） |
| `bindings/reader.rs` | `save_best_effort` 返回 `Result`；新增 `ReaderOpenTarget` / `open_reading` 统一打开阅读（仅 `ReaderStatus::Ready` 才 `begin_session` 并进入阅读页，失败返回可读错误） |
| `main.rs` 打开入口 | 打开书籍/书签/详情/首页/最近阅读统一走 `open_reading`；失败提示错误，不误进阅读页/不误开会话 |
| `main.rs` 翻页/切章 | `save_progress` 错误捕获并显示 `保存阅读进度失败：…`，不再丢弃 `Result` |
| `main.rs` 返回书架/立即保存 | 汇总进度保存与会话结束错误展示，不再 `let _` |
| `main.rs` 书签删除 | 删除失败保留原列表快照与 `last_error`，不再用 `load_all()` 把错误清掉（审计 08-1） |
| `main.rs` 书签跳转 | 失败显示 `bookmark_error`，不关闭书签页、不开始新会话（审计 08-2） |
| `main.rs` 换源 | 仅在换源成功后结束旧会话；失败不重置阅读会话（审计 11-3）；换源成功但打开新目录失败时在换源页报错 |
| `main.rs` 规则/订阅/维护 | 去掉 `let _`，显式处理/展示状态错误；恢复请求用返回值判断 `has_pending`；维护导出/清缓存失败设置 `maintenance_error` |
| `bindings/*.rs` 5 个文件 | 删除未使用的 `use super::*;`，UI 构建零告警 |

## 3. 新增测试

- `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`：将章节缓存 blob 所在目录设为只读后执行恢复，断言恢复成功返回、`backup_message` 与 `error` 均包含“缓存清理失败”（锁定 06-2 不再吞错）。

## 4. 验证

- `cargo fmt --all -- --check`：通过。
- `cargo fmt --manifest-path apps/reader-slice/Cargo.toml -- --check`：通过。
- `grep -rn "let _ =" crates/xy-reader-* apps/reader-slice/src --include='*.rs' --exclude-dir=target`：0 处。
- `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host`：66 项通过（Core 10、Platform 6、Host 50；Host 含新增 1 项）。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：通过，零告警。

## 5. 未纳入本轮

- R-2 大拆分（`main.rs`、`app.slint`、`reader/feature.rs`）与 R-3 失败注入补齐；VS-16 起的剩余切片功能。
- 测试辅助代码中的既有 dead_code 告警（`FixtureSource` 未用方法等）不在吞错清理范围。
