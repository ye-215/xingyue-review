# XY-PLAN-025 Phase 0 基线记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，`rustc/cargo 1.100.1`
- 基线 HEAD：`a0b8ba5`（Phase 0/1 改动前）+ 本轮修复测试编译的 2 处旧测试初始化补全

## 静态基线

| 项 | 值 | 来源 |
|---|---|---|
| schema | v11（`LATEST_SCHEMA_VERSION = 11`，无 `0012+`） | `crates/xy-reader-store/src/database/migrations/mod.rs` |
| 工作区成员 | 15（11 个目标 crate + `xy-doctor` + 3 个 spike） | `python3 tools/engine_gate.py` |
| `app.slint` | 759 行（≤760） | `python3 tools/ui_gate.py` |
| 门禁 | `engine_gate` errors=0 warnings=0；`ui_gate` errors=0 warnings=0 | 上述两命令 |
| 分页页缓存默认 | `PageCache` 40 MiB（`DEFAULT_PAGE_CACHE_BYTES`） | `crates/xy-reader-render/src/lib.rs` |
| 滚动瓦片缓存默认 | `StreamCache` 48 MiB（`DEFAULT_STREAM_CACHE_BYTES`） | `crates/xy-reader-render/src/stream.rs` |
| 正文缓存 | 现有 `ChapterContentService` / `SourceRaw` 双层路径与旧键（Phase 2 改造对象） | `XY-PLAN-025 §1.1`、`xy-reader-store/src/reader/chapter_content.rs` |
| 数据根环境变量 | Phase 1 前：桌面壳 `XINGYUE_DESKTOP_DATA_DIR`；`xy-doctor` 同源复制逻辑 | `apps/reader-desktop/src/main.rs`、`apps/xy-doctor/src/paths.rs` |

## 测试基线

- 首次 `cargo test --workspace --offline` 暴露 2 处既有 CHAIN-05 后遗留测试编译错误：`parley_font_registry.rs`、`script_conversion.rs` 构造 `ChapterContent` 缺少 `resources`/`resource_diagnostics`；已补齐空字段，不改生产行为。
- 补齐后 `cargo test --workspace --offline` 全部通过；`cargo test --workspace --offline -- --list` 共 **485** 项测试（含 doctest/空壳目标）。
- 关键套件结果：`xy-reader-model` 32、`xy-reader-platform` 21 + 集成 8、`xy-reader-store` 26、`xy-reader-app` 全部目标通过。
- `cargo check -p xy-doctor --offline` 通过；`apps/reader-desktop` `cargo check --offline` 通过（仅有既有未使用警告）。
- 交叉检查：`cargo check -p xy-reader-platform --target x86_64-pc-windows-gnu --offline` 通过（`windows-sys 0.61`）。

## 帧时/RSS 说明

当前 Linux 云主机为无显示、3.9 GiB 内存环境，未执行 Windows GUI 帧时/RSS 实测；`XY-IMPL-066` 记录的桌面测试链接受内存限制边界仍适用。Phase 5 性能验收需在大内存/Windows 真机环境执行：
`cargo run -p xy-reader-render --example bench`、`scroll_bench`，并记录 RSS、翻页/滚动/切章 p95 与页图副本数。
