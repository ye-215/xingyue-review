# XY-PLAN-014 M5-6 壳改名、`xy-doctor` 与门禁/CI 扩写远程执行报告（remote-m5-6）

## 0. 基本信息

| 项目 | 值 |
|------|-----|
| 基线提交（`origin/main`） | `8fe42525a4e5f3765a4fa411662c7cd8bfdc2f2b`（`8fe4252`，`git fetch origin --prune --tags` 后确认） |
| 任务分支 | `task/m5-6-8fe4252`（从 `origin/main` 新建；仅推送本分支） |
| 执行日期 | 2026-12-27（+08） |
| 主机参数 | Ubuntu 24.04.5 LTS，x86_64，内核 `6.6.69-cube.guest.3.3.1.2`；AMD EPYC 9K65（cgroup 硬限 4 核 `400000/100000`）；内存 8.2 GiB（cgroup 硬限 8 GiB，无 Swap）；rustc/cargo `1.99.1`、Python 3.11；root（uid=0） |
| 实现提交 | `090f660`（`refactor(m5-6): 壳改名 reader-desktop、新增只读 xy-doctor 并扩写门禁 v1.6`） |
| 测试/证据提交 | `4c43e66`（`docs(m5-6): 记录壳改名与 xy-doctor 实施记录及验证证据`） |
| 文档同步提交 | `cbc04da`（`docs(m5-6): 同步当前状态文档、门禁规范与运行手册`） |
| 归档 tag 候选 | **`archive-e6-m5-6-shells`**，应指向基线提交 **`8fe42525a4e5f3765a4fa411662c7cd8bfdc2f2b`**（本任务**未创建/未推送任何 tag**，交主线审查后统一处理） |

证据附件（同目录，均入库）：`remote-m5-6-ui-compare.txt`、`remote-m5-6-desktop-build.txt`、`remote-m5-6-desktop-test.txt`、`remote-m5-6-doctor-build.txt`、`remote-m5-6-doctor-test.txt`、`remote-m5-6-root-test-full.txt`、`remote-m5-6-root-test-nonroot.txt`、`remote-m5-6-fmt-root-doctor.txt`、`remote-m5-6-fmt-desktop.txt`、`remote-m5-6-gates.txt`、`remote-m5-6-fixture.txt`、`remote-m5-6-metadata-tree.txt`、`remote-m5-6-ci-root-fmt-test.txt`、`remote-m5-6-ci-desktop-fmt-build-test.txt`、`remote-m5-6-ci-doctor-fmt-build-test.txt`、`remote-m5-6-ci-gates-fixture.txt`、`remote-m5-6-ci-bench.txt`。

---

## 1. 强制 Git 约束执行记录

1. `git fetch origin --prune --tags`：确认 `origin/main = 8fe42525a4e5f3765a4fa411662c7cd8bfdc2f2b`；据此新建 `task/m5-6-8fe4252`。
2. 仅推送 `task/m5-6-8fe4252`；**未推送 main、未使用 `git push --force`、未改写已有提交**。
3. **未创建、未修改、未推送任何 tag**；`pre-e6-m5` 与 `archive-e6-m5-5-old-engine` 保持不动；归档 tag 候选见 §0。
4. 工作区按实现提交 / 测试证据提交 / 文档同步提交拆分，提交前 `git status` 干净；未混入旧分支或无关改动。
5. 未恢复旧 APK 或任何旧 `xy-*` crate；`apps/android` 不在 workspace，按约束保持原位不动。
6. 未升级依赖：根 `Cargo.lock` 仅新增 `xy-doctor` 本地包条目（10 行），`apps/reader-desktop/Cargo.lock` 仅包名 `xingyue-reader-slice` → `xingyue-reader-desktop` 一行变化。

---

## 2. 主体改动

### 2.1 壳改名 `apps/reader-slice` → `apps/reader-desktop`

| 项 | 改名前 | 改名后 |
|---|---|---|
| 目录 | `apps/reader-slice/` | `apps/reader-desktop/`（旧目录已不存在） |
| Cargo 包名 / 二进制名 | `xingyue-reader-slice` | `xingyue-reader-desktop` |
| workspace 归属 | 独立 workspace（`[workspace]`） | 保持独立 workspace |
| 数据目录环境变量 | `XINGYUE_SLICE_DATA_DIR` | `XINGYUE_DESKTOP_DATA_DIR` |
| 默认数据库文件名 | `reader-slice.db` | `reader-desktop.db` |
| 其他数据命名 | `xingyue-reader-slice`/`xingyue-reader-slice-data`/`XINGYUE_SLICE_SEED_*`/`reader-slice-ui` | `xingyue-reader-desktop`/`xingyue-reader-desktop-data`/`XINGYUE_DESKTOP_SEED_*`/`reader-desktop-ui` |

- `git mv` 级改名全部 `src/**` 与 `ui/**`；随后只对 `Cargo.toml`、`Cargo.lock`、`src/main.rs`、`src/composition/bootstrap.rs`、`src/composition/mod.rs`、`README.md` 做包名/路径/环境变量同步；UI 文件内容零修改。
- `tools/ui_gate.py` 路径切到 `apps/reader-desktop`；`tools/engine_gate.py` G9 校验 `apps/reader-slice` 旧目录不存在。

### 2.2 UI 零改动与字节等价（`remote-m5-6-ui-compare.txt`）

| 检查 | 实际结果 |
|---|---|
| 文件清单与 SHA-256 | `before_files=49 after_files=49 same_keys=True hash_mismatch=0`（49/49 一致） |
| `diff -r` 迁移前副本 vs 迁移后 `ui/` | `DIFF_R_EMPTY`（无差异） |
| `app.slint` | 741 行；SHA-256 `7518de4b2a18c45e51531835d1343268151b2ce1649a3222224357d1454bbaef` |
| `src/layout.rs` | 改名前/后均为 `c2e610fd435a033a9a68080d69d32cd17294fb9ffdc5b9db597691b97baf4bd0` |
| `tools/ui_gate.py` | `ui_gate: app.slint=741 行；errors=0 warnings=0` |

结论：UI 视觉、交互、路由、浮层与 AsyncTasks 行为未改动；`app.slint=741`。

### 2.3 新建 `apps/xy-doctor`（根 workspace 成员）

- 根 `Cargo.toml` 新增成员 `"apps/xy-doctor"`；`Cargo.toml` 包名/二进制名 `xy-doctor`；依赖 `xy-reader-model`、`xy-reader-app`、`xy-reader-store`；dev 依赖 `tempfile`（既有）。
- 构建/测试命令：`cargo build -p xy-doctor`、`cargo test -p xy-doctor`、`cargo run -p xy-doctor -- --data-dir <DIR> <command>`。
- 命令面（`apps/xy-doctor/src/lib.rs`）：`env | schema | migrations | cache | sources | diagnostics`；公共参数 `--data-dir`、`--output/-o`（仅显式指定时写文件且拒绝写业务数据库）、`--help`。
- 数据路径：`DoctorPaths::resolve` 与桌面壳一致（`XINGYUE_DESKTOP_DATA_DIR`、`APPDATA`、`XDG_DATA_HOME`、`HOME`、可执行文件旁）；数据库 `reader-desktop.db`、缓存 `cache/`。
- 只读能力：`xy-reader-store` 新增 `SqliteReaderStore::open_read_only`（`OpenFlags::SQLITE_OPEN_READ_ONLY` + `PRAGMA query_only = ON`，文件不存在直接报错不建库）、`Database::applied_migrations()`、`schema_tables()`、`schema_version()`，以及 `LATEST_SCHEMA_VERSION = 11`、`known_migrations()`；未改变原打开/迁移行为，无新表/无新迁移。
- 诊断脱敏：`sources` 仅输出 id/name/type/启用状态/分组数，不输出 URL 与规则正文；`diagnostics` 输出 `status: ok` 与 `read_only: true` 及聚合计数。
- 冒烟测试（`tests/smoke.rs`，7 项全部通过）：环境、schema v11、11 个迁移、缓存统计、书源脱敏、诊断快照、只读不修改数据库（前后字节一致、缺失 DB 不创建文件）。

### 2.4 平台判断收口

原桌面壳 `src/composition/font_picker.rs` 整体迁入 `crates/xy-reader-platform/src/fonts/picker.rs`，公开 `pick_font_file`；`platform` 重导出；桌面壳 `composition/mod.rs` 改为 `pub(crate) use xy_reader_platform::pick_font_file;`。`cfg(target_os)` 现仅存在于 `xy-reader-platform`（`apps/android` 不在 workspace）。

### 2.5 `tools/engine_gate.py` v1.6 与测试目录整理

- v1.6 检查：G1 members 白名单；G2 依赖矩阵（`render → model+text`、`platform → model+net+store+text`，`app → model` + optional 仅 `test-support`）；G3 内部 dev 白名单；G4 平台外无 `cfg(target_os)`；G5 新文件 ≤400 行 + 迁移旧文件棘轮 33 项；G6 禁万能文件；G7 旧 `xy-*` 边 0；G8 目标 crate/`xy-doctor` 落位；G9 旧 crate 目录与 `apps/reader-slice` 不存在；G10 壳包名与旧依赖检查。
- `crates/xy-reader-app/tests/common/` 因 G6 改名为 `tests/support/`（`git mv`），相关测试 `mod common`/`use common::*` 同步改 `support`。
- **依赖矩阵差异披露**：任务计划口径为 `render → model`、`platform → model+net+store`；M5-4 后实际依赖为 `render → model+text`、`platform → model+text`（字体注册表）。门禁登记的是基线实际依赖，并保留计划允许的 `platform → net/store` 方向；未新增实现依赖，也不声称 `platform` 已启用 net/store。

### 2.6 `.github/workflows/ci.yml`

- 根 workspace fmt/test；`apps/reader-desktop` fmt/build/test；`xy-doctor` fmt/build/test；`tools/ui_gate.py`；`tools/engine_gate.py`；夹具条件检查（无私有语料则 skip）；`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --test`。
- **仓库无托管 GitHub Actions 实跑**；本机逐条执行等价命令见 §3 与 `remote-m5-6-ci-*.txt`，不得声称已由 CI 验证。

---

## 3. 强制验证结果汇总

| # | 验证项 | 命令 | 结果 | 关键输出 / 退出码 | 证据 |
|---|---|---|---|---|---|
| 1 | UI 哈希前后比对与 `diff -r` | Python 哈希清单比对 + `diff -r` | **通过** | 49/49 一致、`DIFF_R_EMPTY`、`app.slint=741`、`layout.rs` 字节一致 | `remote-m5-6-ui-compare.txt` |
| 2 | 三处 fmt | `cargo fmt --all -- --check`；`cargo fmt -p xy-doctor -- --check`；`cd apps/reader-desktop && cargo fmt -- --check` | **通过** | 均 EXIT=0 | `remote-m5-6-fmt-root-doctor.txt`、`remote-m5-6-fmt-desktop.txt` |
| 3 | 根 workspace 全量测试 | `cargo test --workspace --offline -j 1` | **通过（非 root 复验）** | 88 目标 **402 passed / 1 failed / 0 ignored**；唯一失败为 root 忽略 `chmod 0o555` 的 `e_basic_maintenance`；同一二进制 `nobody` 下 **7 passed / 0 failed** → 有效 **403 passed / 0 failed** | `remote-m5-6-root-test-full.txt`、`remote-m5-6-root-test-nonroot.txt` |
| 4 | 桌面壳构建 | `cd apps/reader-desktop && cargo build --offline -j 1` | **通过** | EXIT=0；Rust 0 告警；11 行 Slint 基线告警（`ui/pages/ReaderPage.slint:49` `ReaderAction` 未使用/未导出，改名前既有） | `remote-m5-6-desktop-build.txt`、`remote-m5-6-ci-desktop-fmt-build-test.txt` |
| 5 | 桌面壳测试 | `cd apps/reader-desktop && cargo test --offline -j 1` | **通过** | **24 passed / 0 failed / 2 ignored**（与 M5-5 基线一致；2 ignored 为预期 live network 与 P015 Phase 6 性能基准） | `remote-m5-6-desktop-test.txt` |
| 6 | `xy-doctor` 构建/测试 | `cargo build -p xy-doctor --offline -j 1`；`cargo test -p xy-doctor --offline -j 1` | **通过** | EXIT=0；**7 passed / 0 failed** | `remote-m5-6-doctor-build.txt`、`remote-m5-6-doctor-test.txt`、`remote-m5-6-ci-doctor-fmt-build-test.txt` |
| 7 | `tools/ui_gate.py` | `python3 tools/ui_gate.py` | **通过** | `app.slint=741 行；errors=0 warnings=0` | `remote-m5-6-gates.txt` |
| 8 | `tools/engine_gate.py` | `python3 tools/engine_gate.py` | **通过** | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，`errors=0 warnings=0`，旧边 0 | `remote-m5-6-gates.txt` |
| 9 | `cargo metadata` / `cargo tree` | `cargo metadata --offline --format-version 1`；`cargo tree -p xy-reader-app --offline`；`cargo tree --workspace --offline` | **通过** | metadata EXIT=0（无环）；members=15；app 默认内部依赖仅 `xy-reader-model`；旧 `xy-*` 命中 0 | `remote-m5-6-metadata-tree.txt` |
| 10 | schema / 旧路径 / 平台判断 | migrations 列表、`test -e apps/reader-slice`、grep | **通过** | migrations 仅 `0001`～`0011`（11 个，无 `0012+`）；`apps/reader-slice` 不存在；旧 `xy-*` 目录不存在；`cfg(target_os)` 仅 `xy-reader-platform` | `remote-m5-6-gates.txt`、`remote-m5-6-metadata-tree.txt` |
| 11 | fixture 200 源 | `python3 tools/engine_fixture.py --check` | **环境受限（未执行重算）** | 缺 `corpus/private/unique.json`（gitignore），EXIT=2；CI 等价步骤走 skip 分支 | `remote-m5-6-fixture.txt`、`remote-m5-6-ci-gates-fixture.txt` |
| 12 | Android NDK check | 10 核心 crate `aarch64-linux-android` check | **未执行（环境无 NDK）** | 无 `ANDROID_NDK_HOME`/NDK 工具链，未伪造结果 | — |
| 13 | bench 骨架 | `cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --test` | **通过** | EXIT=0；`rule_eval/new/*` 7 项 + `rule_compile/new/*` 2 项 Success；1 条既有 unused import 告警 | `remote-m5-6-ci-bench.txt` |
| 14 | 改动范围与空白 | `git diff --check`、`git status` | **通过**（见 §8） | 无空白错误；提交拆分干净 | — |

### 3.1 测试数量变化

- 基线（M5-5 后）：根 workspace 84 目标 396 passed / 0 failed（root 下 1 项权限失败由 `nobody` 复验）；桌面壳 24 passed / 2 ignored。
- 本任务后：根 workspace **88 目标 403 passed / 0 failed**（含 `xy-doctor` 7 项；root 权限 1 项已复验）；桌面壳 **24 passed / 2 ignored**。未删除任何既有断言。

---

## 4. 环境受限项、失败项与复现命令

1. **root 权限导致 1 项测试失败（非代码缺陷）**
   - 失败用例：`-p xy-reader-app --test e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（`crates/xy-reader-app/tests/e_basic_maintenance.rs:356`）。
   - 原因：root（uid=0）忽略 `chmod 0o555`，「缓存目录清失败应保留旧值并带警告」前提不成立；非 root 下同一测试二进制通过。
   - 复现：
     ```bash
     cargo test --workspace --offline -j 1
     bin=$(find target/debug/deps -maxdepth 1 -type f -name "e_basic_maintenance-*" -executable | head -1)
     su -s /bin/bash nobody -c "cd /workspace/xingyue-review && $bin"
     # test result: ok. 7 passed; 0 failed
     ```
2. **fixture 200 源重算未执行**：`corpus/private/unique.json` 不入库；需在持有该语料主机运行 `python3 tools/engine_fixture.py --check`。
3. **Android NDK check 未执行**：主机无 NDK 工具链；需在具备 NDK 主机执行。
4. **托管 GitHub Actions 未实跑**：仓库无托管 CI 记录；仅在主机逐条执行等价命令（§3、`remote-m5-6-ci-*.txt`）。
5. **桌面壳 Slint 基线告警**：build 输出 11 行 `ReaderPage.slint:49` `ReaderAction` 未使用/未导出告警，改名前既有；UI 零改动约束下保留；Rust 编译 0 告警。
6. **bench 既有告警**：`tools/engine-bench/benches/engine_baseline.rs:13` unused import（既有）。

---

## 5. 文档与证据同步

- 新增实现记录：`docs/engineering/XY-IMPL-057_M5-6壳改名与xy-doctor及门禁扩写实施记录_v1.0.md`。
- 新增证据：本文件与 `remote-m5-6-*`（17 个精简附件）。
- 同步当前状态（只改当前状态/追加记录，不改写历史数字、旧哈希与旧证据）：`README.md`、`00-项目文档总索引.md`（v4.82）、`docs/guide/XY-OVERVIEW-001`（补记 14）、`docs/design/XY-ARCH-007 §2.6/§2.8`、`XY-ARCH-005 §8.1`、`XY-ARCH-008`、`XY-ARCH-009`、`docs/engineering/XY-ENG-001`、`XY-ENG-002`、`docs/plan/XY-PLAN-009/013/014`、`docs/runbook/XY-RUNBOOK-001`（v0.3 第 9 节）。
- 历史变更记录中曾被批量替换的 `apps/reader-slice` 旧名已逐项恢复原文；ADR/历史实现记录/旧迁移 `0001_reader_slice_baseline.sql` 等保持旧名。

---

## 6. 未完成项与风险

| 项 | 状态 | 处置 |
|---|---|---|
| M5-6 实现/门禁/UI/schema/验证/证据 | **完成** | 见 §2–§3 |
| fixture 私有语料重算 | 环境受限 | 需持有私有语料主机复验；清单与历史验收未改 |
| Android NDK check | 环境受限 | 需具备 NDK 主机执行，不宣称通过 |
| 托管 CI 实跑 | 环境受限 | CI 清单已更新；首次启用后须回填真实结果 |
| root 权限测试 | 环境受限（非代码缺陷） | `nobody` 复验通过；建议 CI/验收以非 root 运行 |
| 数据目录/DB 命名变更 | 风险已登记 | 旧开发数据需设置 `XINGYUE_DESKTOP_DATA_DIR` 或手工改名 `reader-slice.db` → `reader-desktop.db`；未写兼容别名 |
| 依赖矩阵口径差异 | 已披露 | `render`/`platform` 实际依赖 `text`（M5-4 既有）；`platform → net/store` 仅 allowlist，未实际启用；未放宽实现依赖 |
| 文档历史旧路径 | 历史保留 | ADR、旧实现记录、旧计划/规范/审计等历史内容保留 `apps/reader-slice`；当前状态文档已同步 |
| 归档 tag `archive-e6-m5-6-shells` | 仅候选，未创建/未推送 | 目标 `8fe4252`，交主线审查后统一打 tag |
| M5-7 / G0-B | 未开始 | 后续任务 |

---

## 7. 提交列表与回传

1. `090f660` — `refactor(m5-6): 壳改名 reader-desktop、新增只读 xy-doctor 并扩写门禁 v1.6`（实现改动：壳改名、`apps/xy-doctor`、platform 字体选择器、`engine_gate` v1.6、`ui_gate`、CI、测试目录 `common→support`、Cargo/lock）
2. `4c43e66` — `docs(m5-6): 记录壳改名与 xy-doctor 实施记录及验证证据`（`XY-IMPL-057` + `remote-m5-6.md` + 17 个 `remote-m5-6-*` 附件）
3. `cbc04da` — `docs(m5-6): 同步当前状态文档、门禁规范与运行手册`（README、总索引 v4.82、OVERVIEW、ARCH-005/007/008/009、ENG-001/002、PLAN-009/013/014、RUNBOOK-001）
4. 文档回填提交（即本列表所在提交）— 回填本报告提交列表与提交号（不改写已有提交）

- 分支名：`task/m5-6-8fe4252`
- 最新提交号：最终回传中给出完整 HEAD 哈希
- 归档 tag 候选：`archive-e6-m5-6-shells` → `8fe42525a4e5f3765a4fa411662c7cd8bfdc2f2b`（未创建/未推送 tag）
