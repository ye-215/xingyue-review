# XY-IMPL-055：E6-M5-4 文本/本地/渲染迁移实施记录 v1.0

> 日期：2026-12-27｜阶段：`XY-PLAN-014 §5 E6-M5-4`｜状态：✅ M5-4 代码/测试/门禁/证据/文档完成，**切片全量测试已由 8 GiB 主机补跑通过**
> 依据：`XY-PLAN-014 v1.0（补充 2）` §5 M5-4、§6.2.1；`XY-ARCH-007 v2.0 §2.8`；`XY-ARCH-009`、`XY-ARCH-005 §8.1`；`XY-SPEC-003`（如涉及）；`XY-IMPL-039`。
> 实现提交：`b8b163a`（`refactor(engine): M5-4 迁移 text/local/render 到 xy-reader-* 并删除 store compat`）；归档 tag：`archive-e6-m5-4-text-local-render` @ `4581b51be15b4407f91a4c5b7da976f5dba45bf4`；切片全量补跑基线：`a1c8a89`（`main`）。
> 约束：不改 `apps/reader-slice/ui/**` 与 `src/layout.rs`、UI 行为/路由/浮层不变、schema 仍 v11 无 `0012+`、本地/文本/渲染 git mv 级行为等价。
> 证据：`docs/test/evidence/engine-slice/e6-m5/m5_4_*`、`docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`。

## 1. 实施范围与目标

- 旧 `xy-text` / `xy-local` / `xy-render` 分别迁入 `crates/xy-reader-text` / `crates/xy-reader-local` / `crates/xy-reader-render`，旧目录不再存在；根 `Cargo.toml` members 与新 crate 名一致（仍 22 members）。
- 删除 `xy-reader-store` 的 `compat-ports` 可选 feature、旧可选依赖与 `src/compat/`，store 回归纯存储定位（正常依赖仅 `xy-reader-model`）。
- `xy-reader-store::compat` 的排版/本地 TXT 适配迁入新 crate：`parley_adapter.rs`、`text_layout.rs`、`text_layout_tests.rs` 迁入 `xy-reader-text/src/`，`local_txt.rs` 迁入 `xy-reader-local/src/`。
- 旧类型上移与兼容重导出：`PageFrame` / `ReaderSurface` 迁入 `xy-reader-model/src/reader/render_surface.rs`，旧 `xy-domain` 重导出；`LocalBookStore` trait 迁入 `xy-reader-model/src/library/ports/local_book_store.rs`，store 重导出。
- workspace 内消费者改用新 crate 名：`xy-reader-platform`、`xy-reader-app`、`apps/reader-slice`、旧 `xy-reader`、`xy-cli`、`spikes/s3-render`、`spikes/p015-typography`；旧 `apps/android` 与 excluded `spikes/s1-slint-android` 保持不动。
- 门禁更新：`tools/engine_gate.py` 升 v1.4；`tools/ui_gate.py` 禁止切片引用旧三 crate；`tools/typography_compare.py` 路径提示改新 crate。

## 2. 结构与依赖变化

### 2.1 新三 crate

- `crates/xy-reader-text`：由旧 `xy-text` git mv 迁入，保留 `LayoutEngine`（仅测试/对比/spike 参考）与 Parley 主链路；承接 `parley_adapter.rs`、`text_layout.rs`、`text_layout_tests.rs`；内部导入改为 `crate::`/`xy_reader_model::`，测试字体路径改为 `../../../assets/fonts/...`；`README.md` 与注释旧名同步更新。
- `crates/xy-reader-local`：由旧 `xy-local` git mv 迁入并承接 `local_txt.rs`；`LocalTxtParser`/`LocalTxtFileSource` 改用 `xy_reader_model` 端口类型与 `crate::decode_text`；旧 crate 的 txt/epub/error 与测试随迁。
- `crates/xy-reader-render`：由旧 `xy-render` git mv 迁入（lib/stream/tests/examples 随迁），内部依赖新 `xy-reader-text`；`scroll_bench` 等示例保留。
- `xy-reader-platform`：字体 manager/download/import/state/system 与 tests 改依赖/导入 `xy-reader-text`，不再依赖旧 `xy-text`/`xy-local`/`xy-render`。
- `apps/reader-slice`：独立 `[workspace]` 的 `Cargo.toml` 改为依赖 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`，去掉 store `compat-ports`；组合根/字体 provider/reader_render/reader_page/bindings/reader 改用新 crate；`Cargo.lock` 同步更新。仅迁移 import 排序（rustfmt）变化，`ui/**` 与 `layout.rs` 零 diff。
- `xy-reader-app`：`test-support` 可选依赖改为 `xy-reader-text`/`xy-reader-local`，移除 store `compat-ports`；测试装配与集成测试导入改用新 crate。
- `xy-reader-store`：`Cargo.toml` 删除 `compat-ports` feature、旧可选依赖与重导出；`src/compat/` 删除；`library/source/local_book_store.rs` 改为重导出 model trait；正常依赖仅 `xy-reader-model`。
- `xy-reader-model`：新增 `src/reader/render_surface.rs`（`PageFrame`/`ReaderSurface`）与 `src/library/ports/local_book_store.rs`（`LocalBookStore`），lib 对应导出。
- 根 `Cargo.toml`/`Cargo.lock`、`apps/reader-slice/Cargo.lock` 已同步新 crate 名；根 members 22 不变。

### 2.2 门禁 v1.4

- `tools/engine_gate.py`：`ENGINE_CRATES` 纳入 `xy-reader-text`、`xy-reader-local`、`xy-reader-render`（共 9 个引擎 crate：model/text/local/render/rule/js/net/source/store）；G3 矩阵允许 `text→model`、`local→model`、`render→model+text`；G5 将迁移旧文件 `xy-reader-text/src/lib.rs`(1589)、`parley_continuous.rs`(526)、`parley_line.rs`(419)、`tests/golden.rs`(677)、`xy-reader-local/src/txt.rs`(503)、`xy-reader-render/src/lib.rs`(723)、`tests/render.rs`(478) 按不增长棘轮登记；删除 store `compat-ports` 放行；`LEGACY_TOOLCHAIN` 移除旧 text/local/render；G7 对切片禁止旧三 crate。
- `tools/ui_gate.py`：切片依赖/引用检查禁止旧 `xy-text`/`xy-local`/`xy-render`，允许新 `xy-reader-*`。
- `tools/typography_compare.py`：提示路径改 `crates/xy-reader-text/examples/typography_probe.rs`。

## 3. 验收结果（2026-12-27，实现提交 `b8b163a`）

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo test --offline -j 1 --workspace --exclude xy-reader-local` | **106 目标 / 484 passed / 0 failed / 0 ignored**，rc=0 | `m5_4_root_test_20261227.log` |
| `cargo test --offline -j 1 -p xy-reader-local` | 5 目标 / **15 passed / 0 failed**（lib 0 + local_api 6 + streaming_large 7 + txt_golden 2 + doctest 0），rc=0 | `m5_4_local_test_20261227.log` |
| 核心 crate `cargo check`（model/text/local/render/platform/store/app） | rc=0（24.63s） | `m5_4_check_core_20261227.log` |
| `cargo check --offline -j 1 --workspace --all-targets` | rc=0（3m52s）；仅既有 warning，无新 crate warning | `m5_4_check_workspace_20261227.log` |
| `cd apps/reader-slice && cargo check --offline -j 1 --tests` | rc=0（最终格式化后复核 1m20s）；仅既有 Slint `ReaderAction` 未使用 warning | `m5_4_slice_check_20261227.log` |
| Android `aarch64-linux-android` check（11 个核心 crate） | rc=0（29.93s；NDK r30；`xy-reader-model/text/local/render/rule/net/js/source/store/app/platform`） | `m5_4_android_check_20261227.log` |
| `cargo fmt --all -- --check`；切片 `cargo fmt -- --check` | 均 rc=0 | `m5_4_fmt_ui_schema_check_20261227.txt` |
| `python3 tools/engine_gate.py --json` | **v1.4，members=22，errors=0，warnings=0**；9 个引擎 crate；stats：model 102/340、text 23/1588、local 8/503、render 5/723、rule 34/400、js 25/323、net 27/304、source 29/378、store 92/508 | `m5_4_engine_gate_20261227.json` |
| `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0` | `m5_4_ui_gate_20261227.log` |
| UI / `layout.rs` 零 diff | 0 行 | `m5_4_fmt_ui_schema_check_20261227.txt` |
| schema | `0001`～`0011` 共 11 SQL + `mod.rs`；`schema_version=11`；无 `0012+`；migrations 目录零 diff | 同上 |
| 依赖边界 | `xy-reader-platform` 内部正常依赖仅 `xy-reader-model` + `xy-reader-text`；`xy-reader-store` 内部正常依赖仅 `xy-reader-model`；旧三 crate 目录与 store `compat` 目录不存在 | `m5_4_cargo_tree_platform_20261227.txt`、`m5_4_cargo_tree_store_20261227.txt` |
| `apps/reader-slice` 全量测试 | **通过（8 GiB 主机基于 `main a1c8a89` 补跑）**：`24 passed; 0 failed; 2 ignored`，rc=0（编译 7m45s，`-j 1`；2 ignored 为 live network 下载与 Phase 6 性能基准） | `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`；本机 `m5_4_slice_test_interrupted_tail_20261227.log`（仅记录 4 GiB 环境受限） |
| 测试数对比 | 根 484 + `xy-reader-local` 15，与迁移前 484 + `xy-local` 15 一致，不退化 | 本记录 §3 |

## 4. M5-4 核查项对照

- [x] 三个新 crate 编译通过，原单测全部迁移且通过（不下降）：根 484 + local 15；文本 67、render 15 等全部随迁通过；行为等价（git mv 级迁移 + 导入/类型路径调整）。
- [x] 不依赖旧 `xy-*`、无平台判断泄漏（除 `xy-reader-platform`）；无新增万能文件；迁移旧文件长度不增长（棘轮登记），其余文件受 ≤400 行约束；`engine_gate` v1.4 0/0。
- [x] `xy-reader-app` 默认依赖仍仅 `xy-reader-model`；`apps/reader-slice` `cargo check --tests` 通过；`ui` 零 diff；`app.slint=741`；`ui_gate` 0/0。
- [x] `apps/reader-slice` 24 项全量测试在 M5-4 后重跑通过：8 GiB 主机基于 `main a1c8a89` 执行 `cargo test --offline -j 1`，`24 passed; 0 failed; 2 ignored`，rc=0，2 ignored 为预期 live network 与 Phase 6 性能基准；本机 4 GiB 环境仍仅用于 `cargo check --tests`（已通过）。
- [x] schema v11 无迁移；旧三 crate 已迁出并归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`；旧目录删除、store `compat-ports` 删除。

## 5. 已知限制与后续

1. **切片全量测试已完成**：本机 4 GiB 内存限制导致 `apps/reader-slice` 全量 `cargo test` 在测试代码生成阶段无法完成；已由 8 GiB 主机基于 `main a1c8a89` 建立 `task/m5-4-slice-test` 补跑通过（24 passed / 2 ignored），报告见 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`；后续重编译仍建议在 8 GiB 主机执行。
2. **远端基线证据分支已合并**：`origin/task/heavy-4581b51`（`d129acac...`）基于 `4581b51` 的 5 个 collab 证据文件已 cherry-pick 为 `a09f36a`，旧审计统计已在 `a1c8a89` 记录；后续正式 `cargo audit`（1691 条公告、410 个依赖）复核为 **9 条实际安全漏洞 + 3 条现行 unmaintained（共 12 条；`ring` RUSTSEC-2025-0007 已 withdrawn，不再计入）**，见 `docs/test/evidence/collab/20261227/remote-deps-governance.md`。
3. **依赖治理调查已完成**：`origin/task/deps-governance-a1c8a89`（`553f9c3`）已合入；核实 `rquickjs-sys 0.13.0` 为不可信书源 JS 直接可达的 P0（建议 `>=0.15.0`），`zip`/`sevenz-rust`/`libsqlite3-sys` 为 P1，`xy-reader-source` 缺 `license` 字段导致 `cargo-deny licenses` 失败；`NOTICE` 已修正“CI 已启用 cargo-deny”的过早声明。依赖升级、`Cargo.lock`、`deny.toml` 与 CI 接入仍待另立实施任务；本轮不改依赖/lockfile。
4. **旧 excluded spike**：`spikes/s1-slint-android` 仍引用旧 `xy-text` 路径（保持不改）；其不属于根 workspace，不阻塞本阶段。

## 6. 证据与文档同步

- 证据目录：`docs/test/evidence/engine-slice/e6-m5/m5_4_acceptance_summary_20261227.md`、`m5_4_root_test_20261227.log`、`m5_4_local_test_20261227.log`、`m5_4_check_core_20261227.log`、`m5_4_check_workspace_20261227.log`、`m5_4_slice_check_20261227.log`、`m5_4_android_check_20261227.log`、`m5_4_engine_gate_20261227.json`、`m5_4_ui_gate_20261227.log`、`m5_4_cargo_tree_platform_20261227.txt`、`m5_4_cargo_tree_store_20261227.txt`、`m5_4_fmt_ui_schema_check_20261227.txt`、`m5_4_slice_test_interrupted_tail_20261227.log`；切片全量补跑报告：`docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`。
- 文档同步：`XY-ARCH-007 §2.8`、`XY-ARCH-009`（文件名沿用 v1.0、正文升至 v1.2）、`XY-ARCH-005 §8.1`、`XY-PLAN-014`（状态/事实基线/M5-4 核查项/§6.2.1/§12/§13）、`XY-PLAN-009`、`XY-PLAN-015` 当前状态、`README.md`、`00-项目文档总索引.md`、`XY-OVERVIEW-001`、本记录。
- 提交：代码/依赖/门禁 `b8b163a`；文档与证据 `0c35e4c`；远端证据与统计修正 `a09f36a`、`a1c8a89`；切片全量补跑证据 `7fd2c3c`（cherry-pick 自 `task/m5-4-slice-test` `c3c9a69`）。

## 7. 下一步

- 切片全量补跑已通过并合入，M5-4 全部核查项已勾选；等待用户确认进入 **M5-5**（旧四件与 app `test-support` 的 Legacy 删除；`platform::source_bridge` 已于 M5-3 删除），不提前开工。
- 依赖治理调查已完成并合入（`remote-deps-governance.md`）：`rquickjs-sys` 升级为 P0、`zip`/`sevenz-rust`/`libsqlite3-sys` 升级与 `xy-reader-source` license/`deny.toml`/CI 为 P1；后续另立实施任务，不改业务代码或依赖以掩盖问题。