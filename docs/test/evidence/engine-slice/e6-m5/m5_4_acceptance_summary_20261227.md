# M5-4 文本/本地/渲染迁移验收摘要（2026-12-27）

- 工作区：`/home/user/Doubao/chats/38461405970773506-integration`（分支 `main`，迁移前 `4581b51`）
- 环境：Linux x86_64 / 约 2 核 / 3.9 GiB RAM / 无 Swap / `rustc 1.100.1` / `cargo 1.100.1`
- 归档 tag：`archive-e6-m5-4-text-local-render` @ `4581b51be15b4407f91a4c5b7da976f5dba45bf4`
- 新基线 crate：`xy-reader-text`、`xy-reader-local`、`xy-reader-render`；旧 `xy-text` / `xy-local` / `xy-render` 已由 `git mv` 迁出并删除旧目录
- 约束：UI 及 `apps/reader-slice/src/layout.rs` 零 diff；schema 保持 v11（无 `0012+`）；本地/文本/渲染行为等价（git mv 级迁移）

## 根 workspace 测试

命令：`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target cargo test --offline -j 1 --workspace --exclude xy-reader-local`

- 退出码：0
- test-result 目标数：**106**
- 汇总：**484 passed / 0 failed / 0 ignored**
- 证据：`m5_4_root_test_20261227.log`

命令：`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target cargo test --offline -j 1 -p xy-reader-local`

- 退出码：0
- 测试目标：5（lib 0 + local_api 6 + streaming_large 7 + txt_golden 2 + doctest 0）
- 汇总：**15 passed / 0 failed / 0 ignored**
- 证据：`m5_4_local_test_20261227.log`

说明：M5-4 迁移后测试总数与迁移前基线一致（484 + 15，不退化）；`xy-local` 已改名 `xy-reader-local`，因此单独运行。

## 编译检查

命令：`cargo check --offline -j 1 -p xy-reader-model -p xy-reader-text -p xy-reader-local -p xy-reader-render -p xy-reader-platform -p xy-reader-store -p xy-reader-app`

- 退出码：0（24.63s）
- 证据：`m5_4_check_core_20261227.log`

命令：`cargo check --offline -j 1 --workspace --all-targets`

- 退出码：0（3m52s）；仅既有 warning，无新 crate warning
- 证据：`m5_4_check_workspace_20261227.log`

命令：`cd apps/reader-slice && CARGO_TARGET_DIR=/home/user/.cache/xy-slice-target cargo check --offline -j 1 --tests`

- 退出码：0（最终格式化后复核 1m20s）；仅既有 Slint `ReaderAction` 未使用 warning
- 证据：`m5_4_slice_check_20261227.log`

## 切片全量测试（8 GiB 主机补跑通过；4 GiB 本机未完成记录保留）

补充验证（2026-12-27，证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`）：

- 执行主机：8 GiB / 4 核 Ubuntu 24.04.5，rustc/cargo 1.99.1，基线 `main a1c8a89`
- 命令：`cd apps/reader-slice && CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=1 CARGO_TARGET_DIR=$HOME/.cache/xy-slice-target cargo test --offline -j 1`
- 结果：**通过**，`24 passed; 0 failed; 2 ignored`，rc=0（编译 7m45s）；2 ignored 为预期 live network 下载与 Phase 6 性能基准
- 合入提交：`7fd2c3c`（cherry-pick 自 `task/m5-4-slice-test` `c3c9a69`）

本机 4 GiB 首次尝试（历史受限记录，保留不改）：

命令：`cd apps/reader-slice && CARGO_TARGET_DIR=/home/user/.cache/xy-slice-target CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=1 cargo test --offline -j 1`

- 结果：**未完成（本机环境受限）**
- 原因：在 `xingyue-reader-slice` 测试代码生成阶段内存占用达到约 3.8 GiB / 3.9 GiB（可用仅约 20 MiB，无 Swap），为避免拖垮主机/触发 OOM 被中止；未产生失败测试结果
- 日志：`m5_4_slice_test_interrupted_tail_20261227.log`
- 基线参考：另一台 8 GiB 主机在迁移前基线 `4581b51` 实跑切片测试 `24 passed / 0 failed / 2 ignored`（`docs/test/evidence/collab/20261227/remote-evidence-tests.md`），该结果不替代 M5-4 后验证；M5-4 后切片全量测试已由 `task/m5-4-slice-test` 补跑通过

## 格式、门禁与边界

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo fmt --all -- --check` | rc=0 | `m5_4_fmt_ui_schema_check_20261227.txt` |
| `cd apps/reader-slice && cargo fmt -- --check` | rc=0（修正迁移后 import 排序） | 同上 |
| `python3 tools/engine_gate.py --json` | **v1.4**，members=22，errors=0，warnings=0；9 个引擎 crate：model/text/local/render/rule/js/net/source/store | `m5_4_engine_gate_20261227.json` |
| `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0` | `m5_4_ui_gate_20261227.log` |
| UI/layout 零 diff | `apps/reader-slice/ui` 与 `apps/reader-slice/src/layout.rs` 0 行 | `m5_4_fmt_ui_schema_check_20261227.txt` |
| schema | `0001`～`0011` 共 11 SQL + `mod.rs`，`schema_version=11`，无 `0012+`，migrations 目录零 diff | 同上 |
| 旧 crate 退场 | `crates/xy-text`、`crates/xy-local`、`crates/xy-render` 目录不存在；根 members 使用新三 crate 名 | 同上 |
| store `compat-ports` | `crates/xy-reader-store/src/compat/` 已删除；store 正常依赖仅 `xy-reader-model` | `m5_4_fmt_ui_schema_check_20261227.txt`、`m5_4_cargo_tree_store_20261227.txt` |
| platform 依赖边界 | 正常依赖内部仅 `xy-reader-model` + `xy-reader-text`，不再依赖旧 `xy-text` / `xy-local` / `xy-render` | `m5_4_cargo_tree_platform_20261227.txt` |
| Android `aarch64-linux-android` check | 11 个核心 crate rc=0（29.93s；NDK r30；model/text/local/render/rule/js/net/source/store/app/platform） | `m5_4_android_check_20261227.log` |
| 切片依赖 | `apps/reader-slice/Cargo.toml` 使用 `xy-reader-text` / `xy-reader-local` / `xy-reader-render` | `m5_4_fmt_ui_schema_check_20261227.txt` |

### engine_gate v1.4 统计

- 9 个引擎 crate：`xy-reader-model`(102 files/max 340)、`xy-reader-text`(23/1588)、`xy-reader-local`(8/503)、`xy-reader-render`(5/723)、`xy-reader-rule`(34/400)、`xy-reader-js`(25/323)、`xy-reader-net`(27/304)、`xy-reader-source`(29/378)、`xy-reader-store`(92/508)
- errors=0 / warnings=0

## 结论

- 代码迁移、行为等价测试、格式、门禁、UI 零 diff、schema v11 与依赖边界均已通过；
- `apps/reader-slice` 全量测试已由 8 GiB 主机在 M5-4 提交后补跑通过（`24 passed / 0 failed / 2 ignored`，`7fd2c3c` 合入）；本机 4 GiB 首次尝试受限记录保留作环境说明，不再作为未完成项。