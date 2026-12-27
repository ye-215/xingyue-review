# XY-IMPL-057：E6-M5-6 壳改名、`xy-doctor` 与门禁/CI 扩写实施记录 v1.0

> 日期：2026-12-27｜阶段：`XY-PLAN-014 §5 E6-M5-6`｜状态：✅ M5-6 代码/门禁/证据完成，验证通过（root 权限 1 项由非 root 复验确证；fixture 私有语料、Android NDK 与托管 CI 实跑属环境受限，见 §7）
> 依据：`XY-PLAN-014 v1.0（补充 2）` §5 E6-M5-6、§6.2；`XY-PLAN-013 v1.0（补充 4）` §10；`XY-ARCH-007 v2.0 §2.8`；`XY-ARCH-005/008/009`；`XY-ENG-001/002`；`XY-IMPL-055`（M5-4）、`XY-IMPL-056`（M5-5）。
> 基线提交：`8fe42525a4e5f3765a4fa411662c7cd8bfdc2f2b`（`origin/main`）；任务分支：`task/m5-6-8fe4252`；归档 tag 候选：`archive-e6-m5-6-shells` → `8fe4252`（本轮未创建/未推送任何 tag，交主线审查后统一处理）。
> 约束：UI 零行为/视觉改动（`ui/**` 49 文件哈希 49/49 一致、`diff -r` 为空、`app.slint=741`、`layout.rs` 字节一致）；schema 仍 v11 无 `0012+`；`xy-doctor` 只读；1.0 范围不变；不升级依赖（根 `Cargo.lock` 仅新增 `xy-doctor` 本地包条目，桌面壳 `Cargo.lock` 仅包名同步）；不推送 main、不 force push、不改写已有提交；不恢复旧 APK/旧 `xy-*` crate。
> 证据：`docs/test/evidence/collab/20261227/remote-m5-6.md` 与 `remote-m5-6-*`。

## 1. 实施范围与目标

1. 将 `apps/reader-slice` 改名为 `apps/reader-desktop`，同步包名/二进制名 `xingyue-reader-desktop`、Cargo 路径、脚本/工具/CI 与当前文档引用；UI 文件仅随目录移动，内容字节等价；旧目录不得继续存在；`tools/ui_gate.py` 路径切到 `apps/reader-desktop`。
2. 新建根 workspace 成员 `apps/xy-doctor`：只读优先的环境、数据库 schema、迁移版本、缓存、书源、诊断命令；复用 `xy-reader-store`/`xy-reader-app` 公共能力；不新增 UI、不写业务库、不新增表或迁移；至少为环境/DB schema/缓存/书源/诊断各提供 1 项冒烟测试。
3. 扩写 `tools/engine_gate.py` 至 **v1.6**：11 个目标 `xy-reader-*` + `apps/reader-desktop` + `apps/xy-doctor`；依赖矩阵、旧 `xy-*` 边为 0、平台外无 `cfg(target_os)`、新文件 ≤400 行、迁移旧文件棘轮、禁止万能文件、旧 crate 与 `apps/reader-slice` 退场校验；`render`/`platform` 的 M5-4 实际依赖（`text`）登记入矩阵。
4. 更新 `.github/workflows/ci.yml`：路径切到 `apps/reader-desktop`，加入 `xy-doctor` 构建/测试、`ui_gate`、`engine_gate`、fmt/test；**仓库仍无托管 GitHub Actions 实跑**，在本机逐条执行 CI 等价命令并把日志写入证据。
5. 同步 `XY-ARCH-007 §2.8`、`XY-ARCH-005/008/009`、`XY-ENG-001/002`、`XY-RUNBOOK-001`、`README`、`00-项目文档总索引`、`XY-OVERVIEW-001`、`XY-PLAN-009/013/014` 的当前状态与下一步（只改当前状态或追加记录，不改写历史数字、旧哈希与旧证据）。
6. 新增本实施记录与 `remote-m5-6.md`/`remote-m5-6-*` 证据；所有验证结果与受限项如实登记。

## 2. 壳改名：`apps/reader-slice` → `apps/reader-desktop`

### 2.1 目录与包名

| 项 | 改名前 | 改名后 |
|---|---|---|
| 目录 | `apps/reader-slice/` | `apps/reader-desktop/`（旧目录已删除） |
| Cargo 包名 | `xingyue-reader-slice` | `xingyue-reader-desktop` |
| 二进制 | `xingyue-reader-slice` | `xingyue-reader-desktop`（`[[bin]] name`/路径同步） |
| workspace 归属 | 独立 workspace（`[workspace]`） | 保持独立 workspace，不在根 members |
| 数据目录环境变量 | `XINGYUE_SLICE_DATA_DIR` | `XINGYUE_DESKTOP_DATA_DIR` |
| 默认数据库文件名 | `reader-slice.db` | `reader-desktop.db` |
| 其他数据命名 | `XingYueReaderSlice`/`reader-slice`、`xingyue-reader-slice-data`、`XINGYUE_SLICE_SEED_*`、`reader-slice-ui` | `XingYueReaderDesktop`/`xingyue-reader-desktop`、`xingyue-reader-desktop-data`、`XINGYUE_DESKTOP_SEED_*`、`reader-desktop-ui` |

- `apps/reader-desktop/Cargo.lock`：仅包名 `xingyue-reader-slice` → `xingyue-reader-desktop`，无依赖版本升级。
- `src/main.rs`、`src/composition/bootstrap.rs`、`README.md` 的入口注释/路径/环境变量同步更新。
- 旧 `apps/reader-slice` 目录在仓库中不存在（`test ! -e apps/reader-slice` 通过；`git status` 显示 `R` 重命名）。

### 2.2 UI 零改动与字节等价

迁移前采集 `apps/reader-slice/ui/**` 全部 49 个文件的 SHA-256，并复制整目录作对比基线；迁移后逐路径比对：

| 检查 | 结果 | 证据 |
|---|---|---|
| 文件清单与哈希 | `before_files=49 after_files=49 same_keys=True hash_mismatch=0`（49/49 一致） | `remote-m5-6-ui-compare.txt` |
| 目录级 diff | `diff -r /workspace/m56-ui-before apps/reader-desktop/ui` 为空（`DIFF_R_EMPTY`） | 同上 |
| `app.slint` | 741 行；SHA-256 `7518de4b2a18c45e51531835d1343268151b2ce1649a3222224357d1454bbaef`（改名前一致） | 同上 |
| `src/layout.rs` | 改名前/后 SHA-256 均为 `c2e610fd435a033a9a68080d69d32cd17294fb9ffdc5b9db597691b97baf4bd0` | 同上 |
| `tools/ui_gate.py` | 路径切到 `apps/reader-desktop`；`ui_gate: app.slint=741 行；errors=0 warnings=0` | `remote-m5-6-gates.txt` |

结论：UI 视觉、交互、路由、浮层、AsyncTasks 均未改动；本任务只做目录移动与外部引用同步。

### 2.3 命名变更兼容性说明

数据目录环境变量与默认 DB 文件由 `*_SLICE_*`/`reader-slice.db` 改为 `*_DESKTOP_*`/`reader-desktop.db`；旧开发数据目录需用户显式把 `XINGYUE_DESKTOP_DATA_DIR` 指到旧目录，或手工将旧 `reader-slice.db` 重命名为 `reader-desktop.db`。本任务不改动已有用户数据目录，也不写兼容别名代码（保持壳层最小改动）；风险见 §8。

## 3. 新建 `apps/xy-doctor`

### 3.1 workspace 归属与构建命令

- 根 `Cargo.toml` `members` 新增 `"apps/xy-doctor"`（根 workspace 15 个成员：11 个 `xy-reader-*` + `apps/xy-doctor` + 3 个 spike）；`apps/xy-doctor/Cargo.toml` 包名/二进制名均为 `xy-doctor`。
- 依赖：`xy-reader-model`、`xy-reader-app`、`xy-reader-store`（复用既有公共能力）；`[dev-dependencies] tempfile = "3"`（既有依赖）。未新增依赖版本。
- 构建命令：`cargo build -p xy-doctor`；测试：`cargo test -p xy-doctor`；运行：`cargo run -p xy-doctor -- --data-dir <DIR> <command>`。

### 3.2 命令面（`src/lib.rs COMMANDS`）

| 命令 | 说明 | 只读行为 |
|---|---|---|
| `env` | 输出版本/平台/数据目录、数据库文件路径、配置的环境变量、数据库是否存在；不创建目录/文件 | 不打开数据库 |
| `schema` | 数据库 schema 版本（`PRAGMA user_version`）、表清单、已应用/待执行迁移；缺库时输出 `uninitialized` | 不存在则报 uninitialized，不建库、不迁移 |
| `migrations` | 已知 11 个迁移（`0001`～`0011`）与已应用迁移列表 | 同上 |
| `cache` | 通过 `CacheStore::list_all_cache_entries()` 只读聚合六类缓存条目/字节数与 `cache/` 磁盘占用 | 只读连接，不写缓存 |
| `sources` | 复用 `DefaultSourceRepository` 读取书源，输出总数/启用数/分组数与脱敏列表（仅 id/name/type/启用状态/分组数，不输出 URL 与规则正文） | 只读连接 |
| `diagnostics` | 复用 `DiagnosticService::collect_snapshot()` 输出计数快照，并聚合只读迁移/缓存/书源统计；固定 `read_only: true` | 只读连接 |

- 数据路径解析 `DoctorPaths::resolve` 与桌面壳同规则：`XINGYUE_DESKTOP_DATA_DIR` → `APPDATA` → `XDG_DATA_HOME` → `HOME` → 可执行文件旁；数据库名 `reader-desktop.db`，缓存目录 `cache/`。
- 公共参数：`--data-dir <DIR>` 指定数据目录；`--output FILE`（仅显式指定时写文件，且拒绝写入业务数据库路径）；`--help`；未知命令/错误参数退出码 2，运行失败退出码 1，成功 0。
- 只读实现：`SqliteReaderStore::open_read_only` 新增于 `crates/xy-reader-store/src/database/connection.rs`，使用 `OpenFlags::SQLITE_OPEN_READ_ONLY` + `PRAGMA query_only = ON`；文件不存在直接返回存储错误，不建库/不迁移/不写 WAL/schema。新增 `Database::applied_migrations()`、`schema_tables()`、`schema_version()` 与 `xy-reader-store` 的 `LATEST_SCHEMA_VERSION = 11`、`known_migrations()`。
- 无 UI、无新表、无新迁移（migrations 仍为 `0001`～`0011`）；不引入旧 `xy-*` 或 Legacy。

### 3.3 冒烟测试（`apps/xy-doctor/tests/smoke.rs`，7 项全部通过）

1. `env_smoke_reports_environment_and_missing_db`：环境命令报告数据目录与缺失数据库状态。
2. `schema_smoke_reports_v11_and_tables`：建库后 schema 命令报告 v11 与核心表。
3. `migrations_smoke_reports_eleven_applied`：11 个迁移全部已应用（`0001`～`0011`）。
4. `cache_smoke_reports_entries_and_read_only`：缓存统计聚合与磁盘计数。
5. `sources_smoke_reports_source_without_url`：书源统计与脱敏输出（不含 URL/规则）。
6. `diagnostics_smoke_reports_snapshot_and_cache`：诊断快照与缓存聚合。
7. `read_only_commands_do_not_modify_database`：命令执行前后数据库文件字节不变；缺失 DB 打开失败且不创建文件。

适配覆盖：环境（①）、DB schema（②）、迁移（③）、缓存（④）、书源（⑤）、诊断（⑥），并额外有只读保护（⑦）。

## 4. 门禁扩写：`tools/engine_gate.py` v1.6 与 `tools/ui_gate.py`

### 4.1 成员覆盖与 G1–G10

运行结果：`[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，`errors=0 warnings=0`。

- **G1** workspace.members 白名单：只允许 11 个目标 `xy-reader-*` + `apps/xy-doctor` + `spikes/*`；`apps/reader-desktop` 为独立 workspace 由壳层检查覆盖；旧工具链 crate 不得回潮。
- **G2** 默认依赖矩阵：`model` 零内部；`rule/js/net/store/text/local` → `model`；`render` → `model+text`；`source` → `model+rule`；`platform` → `model+text`（另保留计划允许的 `net/store` 方向）；`app` → `model`（8 个 optional 实现依赖只允许非默认 `test-support` feature）；任何成员不得依赖旧 `xy-*` 或非目标 `xy-reader-*`。
- **G3** 内部 dev 依赖白名单：`xy-reader-source` dev 允许 `xy-reader-js`；`xy-reader-app` dev 仅自身 `test-support`。
- **G4** 平台外无 `cfg(target_os)`/`cfg(not(target_os))`：仅 `xy-reader-platform` 允许；两壳与其余 10 个 crate 禁止。桌面壳字体选择器已迁入 `xy-reader-platform::fonts::pick_font_file`，`apps/reader-desktop/src/composition/mod.rs` 改为重导出；`apps/android` 不在 workspace 保持原位。
- **G5** 文件长度：新文件 ≤400 行；迁移旧文件按 `MIGRATED_OVER_400` 棘轮（**33 项**：`xy-reader-app` 9 项、store 2 项、text 4 项、local 1 项、render 2 项、`apps/reader-desktop` 14 项、app 旧文件等）不增长；`apps/xy-doctor` 全部新文件 ≤400 行（最大 `tests/smoke.rs` 145 行）。
- **G6** 禁止万能文件：`utils.rs`/`helpers.rs`/`common.rs`/`misc.rs`（含同名目录）；`crates/xy-reader-app/tests/common` 已整体 `git mv` 为 `tests/support`，相关测试 `mod common`/`use common::*` 同步更新为 `support`。
- **G7** 旧 `xy-*` 依赖边为 0（根成员、`apps/xy-doctor`、`apps/reader-desktop` 均检查）。
- **G8** 11 个目标 crate 与 `apps/xy-doctor` 必须在 members 且位于 `crates/<name>/`。
- **G9** 旧 crate 已退场校验：`crates/` 下不存在旧 `xy-*` 目录；`apps/reader-slice` 旧目录不存在。
- **G10** 壳层检查：`apps/reader-desktop` 包名 `xingyue-reader-desktop`、`apps/xy-doctor` 包名 `xy-doctor`；只能依赖目标 11 个 `xy-reader-*`，不得依赖旧 `xy-*`。

### 4.2 依赖矩阵与实际依赖的差异说明

- 任务规划口径写 `render → model`、`platform → model+net+store`；M5-4 后基线实际为：`xy-reader-render` 实际依赖 **`xy-reader-model + xy-reader-text`**（排版测量/分段），`xy-reader-platform` 实际依赖 **`xy-reader-model + xy-reader-text`**（字体注册表）。本任务把这两条已存在的实际依赖登记入 allowlist，同时保留计划允许的 `platform → net/store` 方向，**未新增或放宽任何实现依赖**，也未声称 `platform` 已启用 `net/store`。
- `XY-ENG-002`、`XY-ARCH-007 §2.8`、`README`/总索引等已按该实际口径记录；`cargo tree -p xy-reader-app` 证明 app 默认只依赖 `xy-reader-model`；`cargo tree --workspace` 旧 `xy-*` 命中 0。

### 4.3 `tools/ui_gate.py`

检查根路径改为 `apps/reader-desktop`，说明注释同步；结果 `app.slint=741 行；errors=0 warnings=0`。

## 5. CI 清单与本机等价执行

### 5.1 `.github/workflows/ci.yml`

- 根 workspace：`cargo fmt --all -- --check`、`cargo test --workspace`。
- 独立桌面壳：`cd apps/reader-desktop && cargo fmt -- --check && cargo build && cargo test`。
- `xy-doctor`：`cargo fmt -p xy-doctor -- --check`、`cargo build -p xy-doctor`、`cargo test -p xy-doctor`。
- 门禁：`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`。
- 夹具：仅当 `corpus/private/unique.json` 存在时执行 `python3 tools/engine_fixture.py --check`，否则明确 `skip`。
- 基准：`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --test`。
- 顶部注释明确：**仓库仍无托管 GitHub Actions 实跑，不得写成“已由 CI 验证”**；本机等价命令日志见 `remote-m5-6-ci-*.txt`。

### 5.2 本机逐条等价执行结果

| CI 步骤 | 命令 | 本机结果 | 证据 |
|---|---|---|---|
| 根 fmt | `cargo fmt --all -- --check` | EXIT=0 | `remote-m5-6-ci-root-fmt-test.txt`、`remote-m5-6-fmt-root-doctor.txt` |
| 根 test | `cargo test --workspace --offline -j 1` | 88 目标 **402 passed / 1 failed**（root 权限环境）；`nobody` 复验失败二进制 7 passed，有效 **403 passed / 0 failed** | `remote-m5-6-root-test-full.txt`、`remote-m5-6-root-test-nonroot.txt`、`remote-m5-6-ci-root-fmt-test.txt` |
| 桌面壳 fmt/build/test | `cd apps/reader-desktop && cargo fmt -- --check && cargo build --offline -j 1 && cargo test --offline -j 1` | fmt EXIT=0；build EXIT=0（Slint 基线 11 行告警、Rust 0 告警）；**24 passed / 0 failed / 2 ignored** | `remote-m5-6-desktop-build.txt`、`remote-m5-6-desktop-test.txt`、`remote-m5-6-ci-desktop-fmt-build-test.txt` |
| doctor fmt/build/test | `cargo fmt -p xy-doctor -- --check`、`cargo build/test -p xy-doctor --offline -j 1` | 全部 EXIT=0；**7 passed / 0 failed** | `remote-m5-6-ci-doctor-fmt-build-test.txt`、`remote-m5-6-doctor-build.txt`、`remote-m5-6-doctor-test.txt` |
| ui_gate / engine_gate | `python3 tools/ui_gate.py`、`python3 tools/engine_gate.py` | ui_gate 741 0/0；engine_gate v1.6 15 members 0/0 | `remote-m5-6-ci-gates-fixture.txt`、`remote-m5-6-gates.txt` |
| 夹具 | `python3 tools/engine_fixture.py --check` | 环境受限（缺 `corpus/private/unique.json`，exit 2）；CI 等价步骤走 `skip` 分支 | `remote-m5-6-fixture.txt`、`remote-m5-6-ci-gates-fixture.txt` |
| bench | `cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --test` | EXIT=0；`rule_eval/new/*` 7 项 + `rule_compile/new/*` 2 项 Success（既有 1 条 unused import 告警） | `remote-m5-6-ci-bench.txt` |

## 6. 验收结果汇总

| # | 检查 | 结果 | 证据 |
|---|---|---|---|
| 1 | UI 清单 SHA-256 前后比对与 `diff -r` | 49/49 一致、`DIFF_R_EMPTY`、`app.slint=741`、`layout.rs` 字节一致 | `remote-m5-6-ui-compare.txt` |
| 2 | 三处 fmt（根、桌面壳、xy-doctor） | 全部 EXIT=0 | `remote-m5-6-fmt-root-doctor.txt`、`remote-m5-6-fmt-desktop.txt` |
| 3 | 根 workspace 全量测试 | 88 目标 402 passed / 1 failed（root 权限）；`nobody` 复验 7 passed → 有效 **403 passed / 0 failed**；不低于基线 396 passed / 84 目标 | `remote-m5-6-root-test-full.txt`、`remote-m5-6-root-test-nonroot.txt` |
| 4 | 桌面壳 build/test | build EXIT=0（Slint 基线 11 行告警）；**24 passed / 2 ignored**（与基线一致） | `remote-m5-6-desktop-build.txt`、`remote-m5-6-desktop-test.txt` |
| 5 | `xy-doctor` build/test | EXIT=0；**7 passed / 0 failed** | `remote-m5-6-doctor-build.txt`、`remote-m5-6-doctor-test.txt` |
| 6 | `tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0` | `remote-m5-6-gates.txt` |
| 7 | `tools/engine_gate.py` | v1.6、members=15、target_crates=11/11、2 壳、errors=0 warnings=0、旧边 0 | `remote-m5-6-gates.txt` |
| 8 | `cargo metadata` / `cargo tree` | metadata EXIT=0 无环；members 15；app 默认内部依赖仅 `xy-reader-model`；workspace 旧 `xy-*` 命中 0 | `remote-m5-6-metadata-tree.txt` |
| 9 | schema / 旧路径 | migrations 仅 `0001`～`0011`（11 个，无 `0012+`）；`apps/reader-slice` 不存在；旧 `xy-*` 目录不存在；`xy-doctor` 只读测试通过 | `remote-m5-6-doctor-test.txt`、`remote-m5-6-gates.txt` |
| 10 | fixture 200 源 | 环境受限（缺私有语料，exit 2），未伪造通过 | `remote-m5-6-fixture.txt` |
| 11 | Android NDK check | 环境受限（主机无 NDK），未执行 | 见 §7.3 |
| 12 | `git diff --check` 与改动范围 | 通过（见 §10 / 提交清单） | 见证据报告 |

### 6.1 测试数量变化

- 基线（M5-5 后）：根 workspace 84 目标 396 passed / 0 failed（root 下 1 项权限失败由 `nobody` 复验），桌面壳（原切片壳）24 passed / 2 ignored。
- 本任务后：根 workspace **88 目标**（新增 `apps/xy-doctor` 的 3 个测试目标及 1 个既有目标变化）**403 passed / 0 failed**（含 `xy-doctor` 7 项，root 权限 1 项由 `nobody` 复验）；桌面壳 **24 passed / 2 ignored**；未删除任何既有断言。

## 7. 环境受限项、失败项与复现命令

1. **root 权限导致 1 项测试失败（非代码缺陷）**：`-p xy-reader-app --test e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 在 root 下失败（`crates/xy-reader-app/tests/e_basic_maintenance.rs:356`），因为 root 忽略 `chmod 0o555`，使「缓存清理失败」前提不成立；同一测试二进制以 `nobody` 运行 7 passed / 0 failed。复现：
   ```bash
   cargo test --workspace --offline -j 1
   bin=$(find target/debug/deps -maxdepth 1 -type f -name "e_basic_maintenance-*" -executable | head -1)
   su -s /bin/bash nobody -c "cd /workspace/xingyue-review && $bin"
   ```
2. **fixture 200 源重算未执行**：`corpus/private/unique.json` 已 gitignore、不入库；在持有该语料的主机运行 `python3 tools/engine_fixture.py --check`。本轮本机 exit 2（缺语料），CI 清单按 `skip` 处理。
3. **Android NDK check 未执行**：主机无 `ANDROID_NDK_HOME` 与 NDK 工具链；需在具备 NDK 的主机执行 10 个核心 crate 的 `aarch64-linux-android` check。
4. **托管 GitHub Actions 未实跑**：仓库无托管 CI 运行记录；§5.2 为本机逐条等价执行日志，不得表述为 GitHub Actions 已验证。
5. **桌面壳构建告警**：`cargo build --offline -j 1` EXIT=0，但存在 11 行 Slint 基线告警（`ui/pages/ReaderPage.slint:49` `ReaderAction` 未使用/未导出），改名前后一致（UI 零改动约束下保留），Rust 编译告警 0。
6. **bench 既有告警**：`tools/engine-bench/benches/engine_baseline.rs:13` 一条 `unused import: serde_json::json`（既有，不影响 EXIT=0）。

## 8. 未完成项与风险

| 项 | 状态 | 说明 / 处置 |
|---|---|---|
| fixture 200 源重算 | 环境受限 | 需持有私有语料主机复验；清单与历史验收未改动 |
| Android NDK check | 环境受限 | 需具备 NDK 主机执行；本轮不宣称通过 |
| 托管 CI 实跑 | 环境受限 | CI 清单已更新，但只在本机执行等价命令；首次启用托管 CI 后须回填实际结果 |
| root 权限测试 | 环境受限（非代码缺陷） | `nobody` 复验通过；建议 CI/验收以非 root 运行 |
| 数据目录/DB 命名变更 | 已记录风险 | 旧开发数据目录需显式设置 `XINGYUE_DESKTOP_DATA_DIR` 或改名 `reader-slice.db` → `reader-desktop.db`；未写兼容别名，避免扩大壳层改动 |
| 依赖矩阵与计划口径差异 | 已披露 | `render`/`platform` 实际依赖 `text`（M5-4 既有）；`platform` 计划允许的 `net/store` 仅在 allowlist，未实际启用；未放宽实现依赖 |
| 文档旧路径残留 | 未改历史 | `docs/adr/*`、历史 `XY-IMPL-*`、`XY-PLAN-007/008/010/015/016`、`XY-SPEC-*`、`XY-AUDIT-*`、`0001_reader_slice_baseline.sql` 等历史/归档内容保留 `apps/reader-slice`/`reader_slice` 旧名；当前状态文档已同步改名说明。历史变更记录/旧证据未改写 |
| 归档 tag | 仅候选 | `archive-e6-m5-6-shells` → `8fe4252`（基线提交），本任务未创建/未推送 tag，交主线审查后统一处理 |
| M5-7 / G0-B | 未开始 | 属后续任务，不在 M5-6 范围 |

## 9. 文档同步清单

- 新增：本记录 `XY-IMPL-057`、`remote-m5-6.md` 及 `remote-m5-6-*` 附件。
- 同步当前状态/追加记录：`README.md`（顶部 M5-6 摘要、Quick start、仓库结构、实现记录表）、`00-项目文档总索引.md`（v4.82）、`docs/guide/XY-OVERVIEW-001`（补记 14）、`docs/design/XY-ARCH-007 §2.6/§2.8`、`XY-ARCH-005 §8.1`、`XY-ARCH-008`、`XY-ARCH-009`、`docs/engineering/XY-ENG-001`、`XY-ENG-002`（目标矩阵/门禁 v1.6/CI 口径）、`docs/plan/XY-PLAN-009/013/014`、`docs/runbook/XY-RUNBOOK-001`（v0.3 第 9 节：桌面壳构建测试与 `xy-doctor` 只读命令/故障处置）。
- 历史数字、旧哈希、旧证据与历史变更记录内容保留；批量路径替换误改的历史行已逐项恢复为原 `apps/reader-slice` 表述。

## 10. 提交与回传

- 分支：`task/m5-6-8fe4252`（基于 `origin/main` `8fe4252`；仅推送本分支，不推 main、不 force、不创建/推送 tag）。
- 提交拆分（回填）：
  1. `090f660` — 实现提交：壳改名、`apps/xy-doctor`、platform 字体选择器、`engine_gate` v1.6、`ui_gate`、CI、测试 `common→support`、Cargo/lock；
  2. `4c43e66` — 测试/证据提交：`XY-IMPL-057`、`remote-m5-6.md`、`remote-m5-6-*`；
  3. `cbc04da` — 文档同步提交：README/总索引/OVERVIEW/ARCH/ENG/RUNBOOK/PLAN 当前状态同步；
  4. 文档回填提交（即本记录所在提交）— 回填提交号（不改写已有提交）。
- 归档 tag 候选：`archive-e6-m5-6-shells` → `8fe4252`（未创建/未推送）。
- 详细验证日志、命令与原始结果见 `docs/test/evidence/collab/20261227/remote-m5-6.md`。
