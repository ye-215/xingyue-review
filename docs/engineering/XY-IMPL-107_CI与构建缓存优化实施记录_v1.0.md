# XY-IMPL-107：CI 与构建缓存优化实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-107 |
| 日期 | 2027-01-02 |
| 状态 | 已实施并推送；GitHub Actions 首轮实跑全部成功；构建标签缓存命中与热缓存耗时待后续运行验证 |
| 关联 | `XY-ENG-002 v2.3`、`XY-DOC-000 v1.0`、`XY-ENG-001 v2.1` |
| 约束 | 只在 `.github/workflows/` 与配套现行文档/门禁路径内修改；不改业务代码、依赖、版本号、产物契约与门禁等级 |

## 1. 范围与背景

依据用户要求，将 GitHub 上 CI 与编译优化一起落地，减少重复编译、重复运行与冷启动耗时，同时保持既有测试覆盖与产物契约不变：

- `ci.yml`：从单 job 串行改为并行 job（`fast-gates`、`root-test`、`desktop-test`、`heavy-smoke`）；增加按 ref 的 `concurrency` 取消；增加 Rust 工具链、Cargo registry 与 target 缓存；关闭测试构建 debug 信息与增量；删除 xy-doctor 重复 build/test 与桌面重复 build；将纯文档提交分流到独立轻量 `docs-ci.yml`。
- `linux-build.yml`：增加 Rust 工具链、Cargo registry 与桌面 release target 缓存；`CARGO_INCREMENTAL=0`；移除无用 `mesa-utils`；移除与 release profile `strip = true` 重复的 strip。
- `windows-build.yml`：增加 Rust 工具链、Cargo registry 与 `.`/`apps/reader-desktop`/`apps/browser-assist` 三个 release target 缓存；`CARGO_INCREMENTAL=0`；保留既有 artifact/test pack/rolling release 契约不变。
- 文档：`XY-ENG-002` 升 v2.3（旧 v2.2 归档）；同步 `XY-DOC-000`、总览、索引、`XY-RUNBOOK-002` 与 `tools/doc_gate.py` 现行路径。

## 2. 改动清单

### 2.1 `.github/workflows/ci.yml`

- 触发：`push` 分支 + PR + `workflow_dispatch`；路径过滤改为 `**/*.rs`、`**/build.rs`、根及嵌套 `Cargo.toml`/`Cargo.lock`、`apps/reader-desktop/ui/**`、`tools/**`、`.github/workflows/ci.yml`；不再包含 `docs/**` 与总索引（由 `docs-ci.yml` 承接）。
- `concurrency: ci-${{ github.ref }}`，`cancel-in-progress: true`。
- 新增 `fast-gates`（`ubuntu-latest`，纯 Python）：`ui_gate.py`、`engine_gate.py`、`doc_gate.py`。
- `root-test`：`actions/cache@v4` 缓存 `~/.rustup/toolchains/1.100.1-*`；`Swatinem/rust-cache@v2` 缓存根 workspace target/registry；`CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`；保留根 fmt + `cargo test --workspace --locked` 与失败摘要、200 源夹具条件检查；移除单独的 xy-doctor build/test（根 workspace 已覆盖）。
- `desktop-test`：同工具链缓存；`Swatinem/rust-cache@v2` 缓存 `apps/reader-desktop` target/registry；保留桌面 fmt + `cargo test --locked --no-fail-fast` 与失败摘要；移除重复 `cargo build --locked`。
- `heavy-smoke`：同工具链缓存；缓存 `.` 与 `tools/engine-bench` target/registry；保留 criterion bench 冒烟与 ADR-0020 Phase 6 711 源示例；该 job 不安装桌面系统依赖。
- 所有 job 设置 `timeout-minutes`。

### 2.2 `.github/workflows/docs-ci.yml`（新增）

- 触发：`push` 分支 + PR + `workflow_dispatch`，路径限定 `docs/**`、`00-项目文档总索引.md`、`tools/doc_gate.py`、自身 workflow。
- `concurrency: docs-ci-${{ github.ref }}`；单 job `doc-gate`（`ubuntu-latest`）只运行 `python3 tools/doc_gate.py`，不安装系统依赖、不编译 Rust。

### 2.3 `.github/workflows/linux-build.yml`

- job 级 `CARGO_INCREMENTAL: "0"`。
- 增加工具链缓存（`actions/cache@v4`，`~/.rustup/toolchains/1.100.1-*`）与 release 缓存（`Swatinem/rust-cache@v2`，workspaces `apps/reader-desktop`，key `linux-release-<desktop Cargo.lock hash>`）。
- apt 列表移除 `mesa-utils`；打包步骤移除重复 strip（`apps/reader-desktop/Cargo.toml` release profile 已 `strip = true`）。
- 构建命令、版本/SHA 生成、tar.gz、artifact 与 `linux-build-latest` 发布逻辑不变。

### 2.4 `.github/workflows/windows-build.yml`

- job 级 `CARGO_INCREMENTAL: "0"`。
- 增加工具链缓存与 release 缓存（`Swatinem/rust-cache@v2`，workspaces `.`、`apps/reader-desktop`、`apps/browser-assist`，key `windows-release-<三处 Cargo.lock hash>`）。
- 其余版本校验、打包、测试包、artifact 与 `windows-build-latest` 发布逻辑不变。

### 2.5 文档与门禁路径

- `docs/archive/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.2.md`：由 `docs/engineering/` 归档。
- `docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.3.md`：更新 §1 CI job 组成与缓存/并发/文档分流、§1.1 Windows 缓存与去重、新增 §1.2 Linux 构建工作流；变更记录补 v2.3；规则目录不变。
- `docs/archive/README.md`：登记 v2.2 归档。
- `tools/doc_gate.py`：`ACTIVE_DOCS` 中 `XY-ENG-002` 路径改为 v2.3。
- `docs/engineering/XY-DOC-000_文档体系与维护规范_v1.0.md`、`docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v2.0.md`、`00-项目文档总索引.md`：同步现行路径、门禁口径与 CI 说明。
- `docs/runbook/XY-RUNBOOK-002_GitHub桌面构建按需触发与发布操作手册_v1.0.md`：同步 `ci.yml`/`docs-ci.yml` 职责与分支保护说明。

## 3. 验证

本地（2027-01-02）：

- `python3 -c "import yaml; yaml.safe_load(...)"` 解析四个 workflow：4/4 通过。
- 提取所有 bash `run` 步骤执行 `bash -n`：全部 0 错误（PowerShell 步骤不在 Linux 本地语法校验范围内）。
- `python3 tools/doc_gate.py`：`active_docs=8 supplementary=9 docs=18 links=47 rules=18 errors=0 warnings=0`。
- `python3 tools/ui_gate.py`：通过（errors=0，带既有规模 warning）。
- `python3 tools/engine_gate.py`：通过（errors=0，13 项既有规模 warning）。
- `git diff --check`：通过。

### 3.1 GitHub Actions 实跑

提交 `02a27e8` 已推送 `github` 与 `origin`，触发并完成两轮运行（2027-01-01T17:40Z，北京时间 2027-01-02 01:40）：

- `docs-ci` run `53174780170`（#1）：成功；job `doc-gate` 完成成功。
- `ci` run `53174780172`（#146）：全部 4 个并行 job 成功，整体 17:40:20Z 创建、17:44:00Z 完成，约 3 分 40 秒：
  - `fast-gates`：17:40:23Z–17:40:31Z，约 8 秒；
  - `root-test`：17:40:26Z–17:42:54Z，约 2 分 28 秒；
  - `desktop-test`：17:40:26Z–17:44:00Z，约 3 分 34 秒（本轮临界路径）；
  - `heavy-smoke`：17:40:29Z–17:42:20Z，约 1 分 51 秒。
- 三个 Rust job 均执行了工具链缓存恢复/保存、`rust-cache` 恢复/保存步骤且成功；因是优化后首轮，缓存命中率（首次通常未命中并写入）与热缓存耗时待下一次代码提交运行日志核实。
- `linux-build.yml`、`windows-build.yml` 本轮未触发标签构建；其缓存恢复与 release 构建耗待下一次实际构建验证。

## 4. 证据路径

- workflow 文件：`.github/workflows/ci.yml`、`.github/workflows/docs-ci.yml`、`.github/workflows/linux-build.yml`、`.github/workflows/windows-build.yml`。
- 文档与门禁路径：见 §2.5。

## 5. 未验项与风险

- 已实跑首轮 `ci`/`docs-ci` 全部成功；`Swatinem/rust-cache@v2` 与 `actions/cache@v4` 的热缓存命中率、缓存体积、10GB 配额压力需看下一次运行日志确认。
- `linux-build.yml`/`windows-build.yml` 标签构建未在本轮触发，缓存/工具链恢复与 Windows 三个 workspace target 体积待下一次实际构建验证（不主动打标签覆盖 rolling release）。
- 并行拆分后总 runner 分钟数可能增加，但临界路径预计下降；如配额敏感可合并 job。
- `fast-gates` 使用 `ubuntu-latest`，其 Python 3.12+ 自带 `tomllib`；若 `ubuntu-latest` 镜像变更需复核 `engine_gate.py` 兼容性。
- 纯文档提交改由 `docs-ci.yml` 运行 `doc_gate.py`；如仓库配置分支保护，需按当前 `ci.yml` 四个 job 名称与 `docs-ci` 重新配置必需检查。
