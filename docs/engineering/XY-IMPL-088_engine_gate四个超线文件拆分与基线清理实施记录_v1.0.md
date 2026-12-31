# XY-IMPL-088：engine_gate 四个超线文件拆分与基线清理实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-088 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-031`](../plan/XY-PLAN-031_engine_gate超线文件治理方案_v1.0.md) Wave 1～5 |
| 上位依据 | `XY-ARCH-007 v2.0`、`XY-ARCH-013 v1.0`、`XY-ARCH-008 v1.0`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1`、`XY-PLAN-030 v1.0` |
| 实现基线 | 分支 `task/adr0020-search-session-20261231`；提交 `c771d17`（代码与门禁）；`eff74ab` 为实施前 HEAD |
| 状态 | 已实施并验证：本地门禁 `engine_gate`/`ui_gate` 0/0；GitHub CI run `52892511489` success（见 §4） |

## 1. 实施摘要

按 `XY-PLAN-031` 将 4 个 G5 超线文件拆至 400 行内，均保留原 `*.rs` 模块根与同名子目录，不把业务实现写入新的 `mod.rs`，不抬基线、不改公共路径/回调/错误文案/异步语义、不改依赖与 `Cargo.lock`、不改 schema/Route/Overlay/Slint。

| Wave | 基线文件 | 拆分前 | 拆分后文件（行数） |
|---|---|---:|---|
| 1 | `crates/xy-reader-net/src/client.rs` | 423（上限 400） | `client.rs` 377；`client/proxy_cache.rs` 57 |
| 2 | `crates/xy-reader-platform/src/browser/assist.rs` | 486（上限 400） | `assist.rs` 369；`assist/tests.rs` 116 |
| 3 | `crates/xy-reader-app/src/features/explore/feature.rs` | 746（基线 478） | `feature.rs` 127；`feature/books.rs` 365；`feature/selection.rs` 177；`feature/entries.rs` 93；既有 `feature/refresh.rs` 78 |
| 4 | `apps/reader-desktop/src/bindings/explore.rs` | 1010（基线 795） | `explore.rs` 242；`explore/callbacks.rs` 344；`explore/models.rs` 188；`explore/spawn.rs` 140；`explore/editor.rs` 120 |
| 5 | `tools/engine_gate.py` | 4 个超线错误 | 删除 `feature.rs` 与 `bindings/explore.rs` 两条 `MIGRATED_OVER_400` 基线（33→31 项），`errors=0 warnings=0` |

### 1.1 Wave 1：`xy-reader-net`

- `client.rs` 保留 `NetClient`/`ClientInner`、构造器、公开方法与 `fetch/fetch_attempt`；顶部声明 `mod proxy_cache;`。
- `client/proxy_cache.rs` 承接 `ProxiedCache`、`client_for` 与 `cached_proxy_client` 的代理客户端缓存逻辑；通过 `pub(super)` 至模块内可见，不扩大 crate 外 API。
- 子模块命名为 `proxy_cache.rs`，避免与顶层既有全局代理策略 `crates/xy-reader-net/src/proxy.rs` 混淆。
- 函数体逻辑不变；仅把原 inherent 方法拆为模块内自由函数，由 `NetClient::client_for` 委托调用。

### 1.2 Wave 2：`xy-reader-platform`

- `assist.rs` 保留全部生产代码、公开函数与 `browser::assist::*` 路径不变；末尾改为 `#[cfg(test)] mod tests;`。
- `assist/tests.rs` 迁移原 `mod tests`（3 项测试：安装/卸载生命周期、mock sidecar JSON/取消、缺失/非法 scheme 拒绝），使用 `use super::*;`，断言与测试名保持，测试路径仍为 `browser::assist::tests::*`。
- 未拆生产函数；按最小改动满足 400 行约束，减少对 `XY-ARCH-013 §3` 落位的影响。

### 1.3 Wave 3：`xy-reader-app`

- 保留 `features/explore/feature.rs` 作为模块根（不改为 `feature/mod.rs`），声明 `mod books; mod entries; mod refresh; mod selection;`。
- `feature.rs` 保留：`ExploreFeature` 结构体、`new/state/snapshot/load/`、`repository/group_options/selected_books`、`reload_entries_after_write`、常量与 `book_key`。
- `feature/selection.rs`：分组过滤、展开/选源、刷新源、置顶/更新、搜索校验、异步 `begin_*` 选源/切换/刷新入口。
- `feature/books.rs`：分类与书单同步/异步加载、分页、完成回调、分类/书单加载与状态辅助。
- `feature/entries.rs`：可见入口与分页、`apply_entries`。
- 跨子模块调用的原私有辅助方法（`load_categories_for/load_books_page/apply_books_page/sync_selected_books_status/clear_selected_category/clear_selection/apply_entries`）仅改为 `pub(super)`；原 `pub` API 与 `pub(super) reload_entries_after_write` 作用域不变。
- 既有 `feature/refresh.rs` 与 `super::error_text`/`paging`/`state` 引用不变；父目录 `features/explore/mod.rs` 仍只声明与重导出。

### 1.4 Wave 4：`reader-desktop`

- 保留 `bindings/explore.rs` 作为模块根（不改为 `bindings/explore/mod.rs`），声明 `mod callbacks; mod editor; mod models; mod spawn;`。
- `explore.rs` 保留常量、`apply_explore_state`、路由切换入口（`close/open_discover_view`、`open/close_explore_books`、`open_search_from_discover`、`open_explore_book`、`resume_explore_exit`、`sync_explore_ui_layout`），并 `pub(crate) use callbacks::install_explore_callbacks;` 保持既有 `explore::install_explore_callbacks` 路径。
- `explore/models.rs`：`apply_models_to_ui` 与 `ExploreFeatureView`；因层级增加将 `super::explore_cover` 改为 `super::super::explore_cover`。
- `explore/spawn.rs`：`spawn_categories_load`、`spawn_books_load`、`begin_source_selection`。
- `explore/editor.rs`：编辑表单基线/脏检查、打开/关闭/保存、置顶失败刷新。
- `explore/callbacks.rs`：`install_explore_callbacks` 原样迁移（约 344 行）。
- 子模块仅用 `pub(super)` 暴露模块内调用；`ExploreFeatureView` 字段仅对 `explore` 模块内可见；未改 Slint 回调名、路由、Overlay 或 `RequestGenerations` 语义。

## 2. 主要文件

- 代码：`crates/xy-reader-net/src/{client.rs,client/proxy_cache.rs}`、`crates/xy-reader-platform/src/browser/{assist.rs,assist/tests.rs}`、`crates/xy-reader-app/src/features/explore/feature.rs`、`crates/xy-reader-app/src/features/explore/feature/{books.rs,entries.rs,selection.rs}`、`apps/reader-desktop/src/bindings/explore.rs`、`apps/reader-desktop/src/bindings/explore/{callbacks.rs,editor.rs,models.rs,spawn.rs}`。
- 门禁：`tools/engine_gate.py`（仅删除两条已达标基线）。
- 文档：`docs/plan/XY-PLAN-031_engine_gate超线文件治理方案_v1.0.md`、`docs/plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md`、`docs/design/XY-ARCH-013_可选浏览器验证组件契约_v1.0.md`、`docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v1.1.md`、`00-项目文档总索引.md`、`docs/test/evidence/engine-gate-20261231/verification.md`。

## 3. 验证结果（本地）

| 命令 | 结果 |
|---|---|
| `python3 tools/engine_gate.py` | `errors=0 warnings=0`（v1.6，members=15，`MIGRATED_OVER_400` 31 项） |
| `python3 tools/ui_gate.py` | `app.slint=750` 行；`errors=0 warnings=0` |
| `cargo fmt --all -- --check`（根与桌面独立 workspace） | 通过 |
| `git diff --check` | 通过 |
| `cargo check -p xy-reader-net -p xy-reader-platform -p xy-reader-app --lib --offline` | 通过（无告警） |
| 桌面 `cargo check --offline` | 通过（仅既有 `search.rs`/缓存模块 2 条 dead_code 告警，与本次拆分无关） |
| `cargo test -p xy-reader-app --lib --offline` | 42 passed / 0 failed |
| `cargo test -p xy-reader-net --lib --offline` | 2 passed / 0 failed |
| `cargo test -p xy-reader-platform --lib --offline` | 24 passed / 0 failed（并行合跑首次 1 项 `browser::assist_control::tests::enabled_component_maps_sidecar_page` 失败，单 crate 复跑 24/24 通过；该文件未修改，完整 CI 结果见 §4） |
| 桌面完整 `cargo test` | 本机 3.9 GiB 环境链接阶段内存不足未完成；交由 GitHub CI 验证（见 §4） |

## 4. GitHub Actions

- run：`52892511489`（`ci.yml` #99，job `fmt-test-gates`，commit `c771d17`，分支 `task/adr0020-search-session-20261231`）。
- 结果：`**success**（`ci.yml` #99，run `52892511489`，job `fmt-test-gates` 11m 6s）：根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate` 全部通过；200 源夹具因无私有 corpus 走 skip 分支，bench 骨架冒烟随 job 通过。`
- 200 源夹具/bench 骨架：`200 源夹具在无 `corpus/private/unique.json` 时按 workflow echo skip（未执行夹具校验）；`tools/engine-bench` 的 `cargo bench -- --test` 冒烟随 job 成功通过`
- 未推送 `build-linux-*`/`build-win-*` 标签；未改 Windows/Linux 发布构建。

## 5. 问题与偏差

1. `assist.rs` 按最小改动仅迁出测试（369 行），未拆生产函数；`XY-ARCH-013 §3` 已追加当前落位注记（测试迁至 `assist/tests.rs`，公开 API/路径不变），避免文档与代码不一致。
2. `feature.rs` 的 `reload_entries_after_write` 留在模块根而非计划初稿的 `entries.rs`，以保持原 `pub(super)` 对 `explore::write_feedback` 的可见范围，避免扩大为 `pub(crate)`。
3. `bindings/explore/models.rs` 因多一层模块，原 `super::explore_cover` 调整为 `super::super::explore_cover`；调用目标与行为未变。
4. 本次为纯代码搬迁与门禁基线删除，无运行时行为变化；未改依赖/`Cargo.lock`/schema/Route/Overlay/Slint。
5. 桌面完整测试本地受内存限制未跑，仅完成 `cargo check`；以 GitHub CI 结果为准，不将本地检查写成桌面全量测试通过。

## 6. 约束符合性

- 遵循 `XY-ARCH-007 v2.0`：保留 `client.rs`/`assist.rs`/`feature.rs`/`explore.rs` 原模块根，未将业务实现写入 `mod.rs`/`lib.rs`；新文件均 ≤400，命名为职责名，无 `utils/helpers/common/misc`。
- 遵循 `XY-ARCH-013 v1.0`：`browser::assist` 公开函数与路径不变，§3 补当前落位注记。
- 遵循 `XY-ARCH-008 v1.0`：`bindings/explore.rs` 仍为 Binder 入口，只做绑定/投影；未改 Slint、Route、Overlay、回调名。
- 遵循 `XY-ENG-002 v1.1`：只降不升，删除两条已修复基线，未新增例外/期限，未改门禁规则；历史 33 项快照保留并追加当前 31 项注记。
