# XY-IMPL-006：已完成切片结构整理记录 v1.0

> 依据：`XY-ARCH-007` v1.1《目录组织与模块划分规范》。
> 范围：VS-01～VS-05 已落地的新基线代码（`crates/xy-reader-*`、`apps/reader-slice`），不动旧 `apps/android`、旧 `xy-storage`。

## 1. 整理内容

| 层 | 整理结果 |
|---|---|
| Core | 按业务域拆为 `shared/`、`library/`、`search/`、`reader/`、`source/`、`subscription/`；模型、端口（一 trait 一文件）、UseCase（一用例一文件）分文件；`ReadingError` 独立 `error.rs`；Cargo 根导出保持不变。 |
| Data | 按业务域拆为 `library/`、`reader/`、`search/`、`source/`、`subscription/`；Store 端口按域拆窄 trait；Repository 一仓一文件并更名 `Default*Repository`；夹具与适配器归入所属业务域；`DataError` 转 `ReadingError` 保留 `Storage` / `ContentUnavailable` / `InvalidInput` 语义。 |
| Platform | 按技术能力拆为 `clock/`、`blob/`、`layout/`、`database/`；`sqlite.rs` 拆为 `connection.rs`、`migrations/*.sql + mod.rs`、`mappers/*`、`stores/*`；各域窄 Store trait 分文件实现；迁移按版本号升序注册。 |
| Feature | 拆为 `bookshelf/{state,feature}`、`reader/{state,feature,paging}`、`subscription/{state,feature,media}`；其余为单文件域模块；State 统一命名为 `XxxState`（`ReaderState`、`BookSourceState`）；书架分组改经 `ListBookGroups` / `LoadBookGroupBooks` 用例，不再直接注入 Repository。 |
| Host | 新增 `bootstrap.rs`（组装与示例书初始化）、`error.rs`、`HostError`；移除 UI 可见的 `store()`，测试通过 `test-support` feature 访问；时间统一由 Host 注入的 `Clock` 提供 `now_ms()`。 |
| UI | `SampleSource` 迁入 `fixtures/sample_source.rs`；`AppState` 迁入 `app_state.rs`；页面显示/刷新辅助函数迁入 `bindings/*`；UI 不再直接访问数据源，示例书初始化改用 `Host::ensure_sample_book()`，时间改用 `Host::now_ms()`。 |
| 测试 | 集成测试按主路径拆为 `tests/a_source_ready.rs`、`b_find_and_add_book.rs`、`c_reading_resume.rs`、`d_subscription.rs`，共享 `tests/common/mod.rs`；覆盖 14 项 Host 集成测试。 |

## 2. 校验

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 14 = 30 passed。
- `cargo clippy`（新 crates `--lib`）：无 error；仅剩 Platform 1 条 `needless_borrow` 风格提示与少量测试未用辅助函数告警。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 3. 暂未迁移

- `apps/reader-slice/ui/app.slint` 仍为单文件 950 行，尚未按 `pages/`、`components/` 拆分。
- `apps/reader-slice/src/main.rs` 仍保留页面回调注册主体（辅助函数已迁入 `bindings/`），后续可继续按页面拆回调绑定；不影响本次分层与依赖方向收口。
