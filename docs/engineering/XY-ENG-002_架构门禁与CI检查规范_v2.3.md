# XY-ENG-002：架构门禁与 CI 检查规范 v2.3

| 项目 | 内容 |
|---|---|
| 编号 | XY-ENG-002 |
| 版本 | v2.3 |
| 日期 | 2027-01-02 |
| 状态 | 生效 |
| 适用范围 | 根 workspace（11 个 `xy-reader-*` crate + `xy-doctor` + `spikes/*`）、`apps/reader-desktop` 独立 workspace、`apps/browser-assist`、`tools/*.py`、`.github/workflows/*.yml` |
| 上位依据 | `XY-DOC-000`、`XY-ADR-0022`、`XY-ADR-0023` |
| 替代 | `XY-ENG-002 v2.2`（已归档） |

---

## 0. 原则

1. **门禁脚本是执行事实源，规范是规则来源**：规范只声明规则编号和检查归属，不复制脚本里容易过期的逐文件基线、测试数量和旧行数；
2. **硬约束守住边界，规模只做信号**：依赖矩阵、平台隔离、旧 `xy-*`、禁用万能文件、吞错、token、Binder I/O 边界继续阻断；文件行数不再阻断；
3. **不再维护逐文件行数棘轮**：旧 `MIGRATED_OVER_400` 和 `app.slint` 760 行硬上限已撤销；
4. **告警必须可见但可合并**：门禁以 0 error 为通过条件，输出规模告警清单，由评审决定是否拆分；
5. **检查范围写清楚**：`engine_gate` 的壳层是 `apps/reader-desktop` 与 `apps/xy-doctor`；`apps/browser-assist` 是可选 Windows sidecar，按 `XY-ARCH-013` / `XY-ADR-0017` 单独管理，不混入本脚本的 SHELLS；Cargo target 依赖表不作为源码平台分支检查。

---

## 1. 当前门禁与 CI 组成

| 工具 | 版本 | 作用 | 阻断条件 |
|---|---|---|---|
| `tools/engine_gate.py` | v2.1 | 根 workspace + 两个壳的架构硬检查；平台条件与 Binder I/O 边界；Rust 文件规模报告 | 硬检查有 error 时失败；规模告警不失败 |
| `tools/ui_gate.py` | v2.0 | 桌面 UI 依赖/边界/token 硬检查；全部 Slint 文件规模报告 | 硬检查有 error 时失败；规模告警不失败 |
| `tools/doc_gate.py` | v1.1 | 核心与补充现行规范存在性、相对链接、规则编号唯一性 | 有 error 时失败 |
| `cargo fmt --check` | toolchain | 根 workspace 与桌面 workspace 格式检查 | 失败即阻断 |
| `cargo test --locked` | toolchain | 根 workspace、桌面壳、`xy-doctor` 测试；构建同样使用 `--locked` | 失败即阻断 |

当前 `.github/workflows/ci.yml` 不运行 `clippy`。`clippy` 在 `XY-ENG-001` 中作为报告项/待决策项，本文不把未接入的检查写成必过项。

CI 采用并行 job（`ci.yml`），普通分支推送与 PR 命中代码路径时触发；配置 `concurrency` 按 ref 取消旧运行：

1. `fast-gates`（`ubuntu-latest`）：`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`python3 tools/doc_gate.py`；纯 Python，无系统依赖，先于重型编译返回门禁结果；
2. `root-test`（`ubuntu-22.04`）：根 workspace `cargo fmt --all -- --check`、`cargo test --workspace --locked`（已含 `apps/xy-doctor` 成员，不再重复单独构建/测试 `xy-doctor`）与条件私有语料夹具校验；
3. `desktop-test`（`ubuntu-22.04`）：桌面独立 workspace `cargo fmt -- --check`、`cargo test --locked --no-fail-fast`（测试命令同时覆盖编译校验，不再重复执行 `cargo build`）；
4. `heavy-smoke`（`ubuntu-22.04`）：`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --test` 与 `cargo run -p xy-reader-source --example adr0020_phase6_bench -- --out /tmp/adr0020_phase6_bench.json`。

提速配置（不改变测试覆盖口径）：

- 三个 Rust job 使用 `actions/cache@v4` 缓存 Rust `1.100.1` 工具链目录，使用 `Swatinem/rust-cache@v2` 缓存 Cargo registry 与各自 target（按 `Cargo.lock` 与 job 区分 key）；
- 测试/smoke job 设置 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`，降低编译内存与缓存体积；
- 纯文档变更由 `.github/workflows/docs-ci.yml`（`ubuntu-latest`，仅 `python3 tools/doc_gate.py`）负责，不触发重型 Rust 编译；代码与文档同时变更时 `fast-gates` 仍运行 `doc_gate.py`；纯文档提交路径不进入 `ci.yml`。

`cargo fmt` 不使用 `--locked`；构建/测试命令必须带 `--locked`。

### 1.1 Windows 按需构建工作流（`windows-build.yml`）

- 触发方式：仅 `workflow_dispatch` 或 `build-win-*` / `v*` 标签推送；普通 `task/*` 分支提交仍由 `ci.yml` 执行上述门禁，不重复触发 Windows 构建；
- 缓存：`actions/cache@v4` 缓存 Rust `1.100.1` 工具链；`Swatinem/rust-cache@v2` 缓存根 workspace `.`、`apps/reader-desktop`、`apps/browser-assist` 的 release target 与 Cargo registry（key 同时包含三处 `Cargo.lock` 哈希）；`CARGO_INCREMENTAL=0`；
- 逐项执行：桌面壳 `apps/reader-desktop` release、`apps/browser-assist` release 与根 `xy-doctor` release 均使用 `--locked`；校验 `browser-assist --version`、桌面初始版本 `0.1.x` 与 `xy-doctor --help` 版本解析；
- 产物：`dist-win/xingyue-reader-desktop.exe`、`browser-assist` 两文件与 zip、`VERSION.txt`、`SHA256.txt`；同时由 `tools/windows-real-test/` 模板 + 上述二进制组装 `xingyue-windows-test-pack-<tag>.zip`（顶层目录 `xingyue-win-test-<版本>/`，包内独立 `SHA256.txt`，校验顶层目录存在），上传 artifact 并刷新 `windows-build-latest` prerelease；
- 职责边界：该工作流只负责构建与打包，不代表真机验收通过；测试包内容、运行命令、报告与故障处置见 `XY-RUNBOOK-001 v0.4 §10`，实施证据见 `XY-IMPL-106`。

### 1.2 Linux 按需构建工作流（`linux-build.yml`）

- 触发方式：仅 `workflow_dispatch` 或 `build-linux-*` / `v*` 标签推送；`concurrency` 按 `github.ref` 取消同 ref 旧运行；
- 环境：固定 `ubuntu-22.04`（glibc 2.35）；`actions/cache@v4` 缓存 Rust `1.100.1` 工具链，`Swatinem/rust-cache@v2` 缓存 `apps/reader-desktop` release target 与 Cargo registry；`CARGO_INCREMENTAL=0`；
- 构建与产物：`apps/reader-desktop` 执行 `cargo build --release --locked`；release profile 已配置 `strip = true`，打包步骤不重复 strip；生成 `dist-linux/xingyue-reader-desktop`、`SHA256.txt`、`VERSION.txt` 与 `xingyue-reader-desktop-linux-x86_64.tar.gz`，上传 artifact 并发布/刷新 `linux-build-latest` prerelease。

---

## 2. 硬检查与规模报告

### 2.1 `engine_gate v2.1`

**硬约束：**

- `G1` workspace members 白名单：11 个目标 `xy-reader-*` + `apps/xy-doctor` + 3 个 `spikes/*`；旧 `xy-*` 不得回潮；
- `G2` 目标 crate 默认依赖矩阵（唯一矩阵见 `XY-ARCH-007 v2.2`）；
- `G3` 内部开发依赖白名单；
- `G4` 平台源码条件仅允许在 `xy-reader-platform`：识别 `cfg(target_os = ...)`、`cfg(not(target_os = ...))`、`cfg!(target_os = ...)`、`cfg!(windows/macos/android/unix)`、`#[cfg(windows/...)]` 等平台形式；排除 `crates/xy-reader-platform/**` 与 `apps/browser-assist/**`（Windows sidecar）；Cargo `[target.'cfg(...)']` 依赖表不进入 G4；`#[cfg(test)]` 不触发；
- `G6` 禁止 `utils.rs` / `helpers.rs` / `common.rs` / `misc.rs` 及同名目录下的 `.rs`；
- `G7` 旧引擎/旧 `xy-*` 依赖边为零（根成员、`xy-doctor`、`reader-desktop` 均查）；
- `G8` 11 个目标 crate 与 `xy-doctor` 必须在 members 且目标 crate 位于 `crates/<name>/`；
- `G9` `crates/` 下不存在旧 `xy-*` 目录，`apps/reader-slice` 旧目录不存在；
- `G10` 两个壳只能依赖 11 个 `xy-reader-*`，不得依赖旧 `xy-*`；
- `G11` `ARCH-BINDER-001`：扫描 `apps/reader-desktop/src/bindings/**/*.rs` 生产文件（排除 `*_tests.rs`），禁止引用或调用 `xy_reader_net`、`NetHttpFetcher`、`NetClient`、`std::fs`、`std::net`、`File::`、`OpenOptions`；网络/文件 I/O 必须经 `src/composition/`。

**规模报告（`G5`，不阻断）：**

- 生产 Rust 文件 `>600` 行 → `SIZE-RS-001` warning；`>800` 行 → review；
- 测试/示例/基准（`tests/`、`benches/`、`examples/`）`>800` 行 → `SIZE-RS-002` warning；
- JSON 输出 `size_warnings`、`top_large_files`、`warnings_count`；退出码只看 `errors_count`。

### 2.2 `ui_gate v2.0`

**硬约束：**

- `Cargo.toml` 不允许依赖旧 `xy-text` / `xy-local` / `xy-render`；
- `src/` 不允许直接引用旧 `xy_text` / `xy_local` / `xy_render`；`xy_reader_platform` 仅允许在 `src/composition/` 引用；
- `src/bindings/` 不允许 `let _ =` 吞错；
- `src/` 不允许 `#![allow(dead_code)]`（测试支撑夹具在 `tests/**` 的边界见 `XY-ENG-001`）；
- 除 `ui/theme.slint` 外，页面/组件不得硬编码颜色或 `font-size: <N>px` 字面量；既有默认值/系统字体预览例外见 `XY-ARCH-008 §1`。

**规模报告（不阻断）：**

- `ui/app.slint >800` 行 → `SIZE-SHELL-001` warning；
- 任一 `ui/**/*.slint >800` 行 → `SIZE-UI-001` warning；`>1200` 行 → review；
- JSON 输出 `slint_sizes`、`size_warnings`、`warnings_count`；退出码只看 `errors_count`。

### 2.3 `doc_gate v1.1`

- 检查 `XY-DOC-000 §2` 列出的 8 份核心现行规范存在且非空；
- 检查核心现行规范、总览与总索引中的相对 Markdown 链接可解析；
- 检查规则编号在核心现行规范中只声明一次；
- 对全部现行补充文档检查存在性、相对链接与规则编号重复：`XY-ARCH-010`、`XY-ARCH-011`、`XY-ARCH-013`、`XY-SPEC-002`、`XY-SPEC-005`、`XY-SPEC-006`、`XY-SPEC-007`、`XY-COMPAT-001`、`XY-ADR-0000`；
- 对核心现行规范中出现的旧口径标记输出告警，便于人工复核；不对补充现行文档长正文执行旧标记告警；
- 不检查历史 `XY-IMPL-*`、旧 `XY-PLAN-*`、`docs/test/evidence/**` 中是否还包含旧阈值。

---

## 3. 规则目录（归属与检查方式）

等级定义见 `XY-DOC-000 §3`。每条规则的约束正文写在归属规范中，本表只登记检查归属，避免多处重复：

| 规则编号 | 归属规范 | 等级 | 检查方式 |
|---|---|---|---|
| `ARCH-DEP-001` | `XY-ARCH-007` | H | `engine_gate` G1/G2/G3/G7/G8/G10 |
| `ARCH-PLAT-001` | `XY-ARCH-007` | H | `engine_gate` G4 |
| `ARCH-BINDER-001` | `XY-ARCH-007` | H | `engine_gate` G11 |
| `ARCH-LEGACY-001` | `XY-ARCH-007` | H | `engine_gate` G7/G9 |
| `ARCH-SHELL-001` | `XY-ARCH-007` | H | `engine_gate` G10 + 评审 |
| `CODE-FILE-001` | `XY-ARCH-007` | H | `engine_gate` G6 |
| `SIZE-RS-001` | `XY-ARCH-007` | W | `engine_gate` `size_warnings` |
| `SIZE-RS-002` | `XY-ARCH-007` | W | `engine_gate` `size_warnings` |
| `UI-STATE-001` | `XY-ARCH-008` | H | 评审检查单（`.slint` 业务边界） |
| `UI-TOKEN-001` | `XY-ARCH-008` | H | `ui_gate` token 检查 |
| `UI-SHELL-001` | `XY-ARCH-008` | M | 评审检查单（`app.slint` 根壳职责） |
| `UI-ROUTE-001` | `XY-ARCH-008` | M | 评审检查单（Route/Overlay 归属） |
| `SIZE-UI-001` | `XY-ARCH-008` | W | `ui_gate` `size_warnings` |
| `SIZE-SHELL-001` | `XY-ARCH-008` | W | `ui_gate` `size_warnings` |
| `CODE-NAME-001` | `XY-ENG-001` | M | 评审 |
| `CODE-ERR-001` | `XY-ENG-001` | H | `ui_gate` |
| `CODE-FMT-001` | `XY-ENG-001` | H | `ci.yml` |
| `CODE-TEST-001` | `XY-ENG-001` | M | 评审 + CI 测试 |
| `DOC-LINK-001` | `XY-DOC-000` | H | `doc_gate` |
| `DOC-RULE-001` | `XY-DOC-000` | H | `doc_gate` |
| `DOC-ARCHIVE-001` | `XY-DOC-000` | M | 评审 |
| `DOC-FREEZE-001` | `XY-DOC-000` | T | 评审 / 计划检查 |
| `DOC-IMPL-001` | `XY-DOC-000` | M | 评审 |
| `DOC-INDEX-001` | `XY-DOC-000` | W | 编辑评审 |
| `GATE-CI-001` | `XY-ENG-002` | H | `.github/workflows/ci.yml` 实跑 |
| `GATE-WARN-001` | `XY-ENG-002` | W | 门禁 JSON / 日志输出告警，不阻断 |

---

## 4. 规模阈值与评审

| 对象 | 告警线 | 评审线 | 处理 |
|---|---:|---:|---|
| 生产 Rust `.rs` | 600 行 | 800 行 | 输出告警；超过评审线时在实现记录说明是否拆分或保留 |
| Rust 测试/示例/基准 | 800 行 | — | 输出告警，不强制拆测试 |
| Slint 页面/组件 | 800 行 | 1200 行 | 输出告警；超过评审线进入拆分评审 |
| `ui/app.slint` | 800 行 | — | 输出告警；仍要求只做根壳、路由与主题/浮层装配 |

阈值变化必须通过 ADR 或现行规范变更，并附当前门禁报告；不得在脚本里悄悄改阈值或恢复逐文件基线。

---

## 5. 门禁变更与例外

- 新增/删除硬检查、改变脚本覆盖范围、引入新门禁工具：更新本规范、`XY-ARCH-007/008`（如涉及边界）、脚本和实现记录；
- 任何 `[H]` 例外必须写入 ADR 或临时计划并带范围、原因、退出条件、到期日、负责人；到期后恢复原规则或显式改规则；
- 不允许用 `# noqa` 式注释、永久 allowlist、静默跳过路径绕过硬检查；确需分阶段迁移时，用**告警**而不是失效基线；
- 门禁脚本变更必须至少运行一次本地 JSON 输出，并在实现记录/CI 日志给出 `errors_count`、`warnings_count`。

---

## 6. 旧规则迁移对照

| 旧规则 | 现状态 |
|---|---|
| 新 `.rs` ≤400 行硬门禁 | 撤销；改为 `SIZE-RS-001/002` 告警 |
| `MIGRATED_OVER_400` 31 条逐文件棘轮 | 删除；不再保留逐行基线 |
| `app.slint` ≤760 行硬门禁 | 撤销；改为 `SIZE-SHELL-001` 800 行告警 + 根壳职责评审 |
| 仅检查 `app.slint` 行数 | 扩展到全部 `ui/**/*.slint` 的 `SIZE-UI-001` 告警 |
| 依赖矩阵写在多份文档/脚本 | 以 `XY-ARCH-007 v2.2` 正文与 `engine_gate` 实现为准；本规范只登记映射 |
| 无限期“不新增 Route/Overlay/global” | 不再作为长期规范；需要时按 `DOC-FREEZE-001` 写入计划/ADR 并带期限 |
| 仅匹配 `cfg(target_os` 字面量 | G4 扩展到 `cfg!`/平台名称形式，并排除平台 crate 与 Windows sidecar；Cargo target 表不进 G4 |
| Binder 网络/文件 I/O 无机械检查 | 新增 `ARCH-BINDER-001` 与 `engine_gate` G11 |
| CI 构建/测试未统一 `--locked` | 构建/测试命令统一补 `--locked`（`fmt` 不加） |

---

## 7. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 / v1.1 | 2026-12-24 / 2026-12-25 | 初版与引擎门禁补充（已归档）。 |
| v2.0 | 2027-01-01 | 按 `XY-ADR-0022` 重写：纳入 `engine_gate v2.0`、`ui_gate v2.0`、`doc_gate v1.0`；行数改告警；删除旧矩阵/旧基线正文；补规则目录与迁移对照。 |
| v2.1 | 2027-01-01 | 按 `XY-ADR-0023` 升级：`engine_gate v2.1`（G4 覆盖 `cfg!`/平台名称、排除项、G11 Binder I/O）、`doc_gate v1.1`（补充现行文档）、CI `--locked`；规则目录补 `ARCH-BINDER-001`。 |
| v2.2 | 2027-01-01 | 补充 §1.1 Windows 按需构建工作流（`windows-build.yml`）的触发、构建/校验、测试包打包上传与职责边界；规则目录不变。 |
| v2.3 | 2027-01-02 | CI 并行 job 化（`fast-gates`/`root-test`/`desktop-test`/`heavy-smoke`）、并发取消、Rust 工具链/Cargo/target 缓存、关闭测试调试信息与增量、删除 xy-doctor 重复构建/测试与桌面重复 build、纯文档由 `docs-ci.yml` 运行轻量 `doc_gate`；补充 §1.2 `linux-build.yml`；Windows 按需构建增加工具链/target 缓存与 `CARGO_INCREMENTAL=0`、Linux 去掉重复 strip 与无用 `mesa-utils`；门禁规则与规则目录不变。 |
