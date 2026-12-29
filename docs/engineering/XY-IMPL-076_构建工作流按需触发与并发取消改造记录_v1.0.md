# XY-IMPL-076：构建工作流按需触发与并发取消改造记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-076 |
| 日期 | 2026-12-30 |
| 依据 | `XY-IMPL-075`、GitHub Actions 触发/并发约定、用户确认方案 |
| 范围 | 仅调整 `.github/workflows/{windows-build,linux-build,ci}.yml` 触发方式与并发策略，更新构建/测试文档；不改业务代码/依赖/schema |
| 状态 | 已推送并验证：`3c3ad2e` 后仅新增 `ci`；`ci #63/#66/#69` 全流程通过；标签按需构建 `linux-build-007/008` 成功 |

## 1. 背景

`XY-IMPL-075` 已给三类工作流加路径过滤，但仍存在两个资源浪费点：

1. `windows-build`/`linux-build` 跟随 `task/**` 每次源码提交自动重建；纯 rustfmt 提交 `9c2ca98` 也触发 `windows-build #11` 与 `linux-build #5`。
2. 连续提交同一分支会排队多次构建，旧运行不自动取消。

## 2. 调整内容

### 2.1 `windows-build.yml` / `linux-build.yml`

- 触发方式改为**按需**：
  - `workflow_dispatch`（GitHub 页面「运行工作流」或在有 `gh` 认证的机器上 `gh workflow run`）；
  - `push.tags`：Windows 为 `build-win-*`、`v*`；Linux 为 `build-linux-*`、`v*`；
  - 移除 `push.branches: ['task/**']`。
- 新增顶层并发控制：
  ```yaml
  concurrency:
    group: windows-build-${{ github.ref }}
    cancel-in-progress: true
  ```
  Linux 使用 `linux-build-${{ github.ref }}`。同一分支重复 `workflow_dispatch` 会取消旧运行；不同标签 ref 不同，互不取消（发版构建不互杀）。
- 保留 `ubuntu-22.04`（Linux）与 `windows-latest`（Windows）及既有构建/打包/发布逻辑。

### 2.2 `ci.yml`

- 保持自动触发（push + pull_request），作为唯一常规必需检查；仍只跑 fmt、测试、门禁等轻量项。
- 路径过滤补充：`**/*.rs`、`**/build.rs`、`Cargo.toml`、`Cargo.lock`、`apps/reader-desktop/Cargo.toml`、`apps/reader-desktop/Cargo.lock`、`apps/reader-desktop/ui/**`、`tools/**`、`.github/workflows/ci.yml`；纯文档/其他 workflow 变更不触发。
- `runs-on` 由 `ubuntu-latest` 改为 `ubuntu-22.04`，与 Linux 构建和本地验证环境一致，避免系统库差异。`ci #58` 的桌面壳失败并非系统库差异，后续定位为桌面壳单元测试断言/夹具问题（图片资产 2 项 + 搜索 1 项），已分别在 `5cd8149`、`593ccce` 修复；切换 22.04 也暴露了 `engine_gate.py` 在 Python 3.10 下缺少 `tomllib`，已由 `49c49fc` 回退 `tomli` 修复。最终 `ci #63`（`49c49fc`）全流程通过。

### 2.3 不使用 `workflow_run`

按要求暂不引入 `workflow_run` 自动接 CI：当前仍在 `task/windows-build-plan026-20261230` 特性分支开发，`workflow_run` 依赖默认分支工作流定义且 head SHA/PR 解析易出错；`workflow_dispatch + tag` 最稳。

### 2.4 分支保护

因无仓库管理员认证，本轮无法核实 GitHub 分支保护规则。**需用户在 GitHub → Settings → Branches 确认**：必需检查只保留 `ci`，不要保留 `windows-build`/`linux-build` 为 PR 必需项，否则改按需后 PR 会被卡住。

## 3. 使用约定

本地 GitHub 远程名为 `github`（`git@github.com:ye-215/xingyue-review.git`；`origin` 为 Gitee）。

```bash
# 手动触发 Windows 构建（在指定分支最新提交）
gh workflow run windows-build.yml --ref task/windows-build-plan026-20261230

# 手动触发 Linux 构建
gh workflow run linux-build.yml --ref task/windows-build-plan026-20261230

# 标签触发（Windows）
git tag build-win-001 && git push github build-win-001

# 标签触发（Linux）
git tag build-linux-001 && git push github build-linux-001

# 正式版本标签（默认同时触发 Windows 与 Linux）
git tag v1.0.0 && git push github v1.0.0
```

- 无 `gh` 认证时可在 GitHub 手机/网页：Actions → 选择工作流 →「运行工作流」→ 选择分支。
- 完整操作/排障速查见 [`XY-RUNBOOK-002`](../runbook/XY-RUNBOOK-002_GitHub桌面构建按需触发与发布操作手册_v1.0.md)。
- `v*` 同时触发两端；若发版只需要单端，可改用 `build-win-*`/`build-linux-*` 或后续拆分 tag 规则。

## 4. 验证与边界

- YAML 结构已人工核对；`3c3ad2e` 推送后 Actions 列表核实**只新增 `ci #59`**，`windows-build`/`linux-build` 无新运行，证明按需触发生效（旧 `windows-build #11` 已取消、`linux-build #5` 成功）。
- 未实际创建测试 tag 触发两端构建（避免额外 runner 消耗）；首次发版 tag 时需确认两端发布步骤成功。
- `ci #59`~`#62` 连续暴露并修复桌面测试与门禁兼容问题（`5cd8149`、`593ccce`、`49c49fc`）；`ci #63`（run `52591946789`，`ubuntu-22.04`，commit `49c49fc`）全流程成功，作为本改造最终验证结果。
- 注意：`ci.yml` 已为桌面测试失败增加 step summary 与错误注解摘录（`dc6bfab`），未登录 GitHub 也可在 Checks 页看到失败测试/断言摘要。
- `ci` 路径新增 Slint UI 目录，保证界面改动至少跑门禁；纯文档仍不触发。

## 5. 续：标签构建实测与 `--locked` 锁文件注意

- `build-linux-006`（`b6afec0`）：标签触发生效，但 `cargo build --release --locked` 失败，原因是根 `Cargo.lock` 与独立桌面壳 `apps/reader-desktop/Cargo.lock` 不同步——`fancy-regex` 已加入根锁并已存在桌面锁的 package 条目，但桌面锁中 `xy-reader-store` 的 `dependencies` 列表漏了 `"fancy-regex"`；`1af1843` 补 1 行后 `build-linux-007` 成功。
- `build-linux-008`（`31cf5b2`）：成功并发布 `linux-build-latest`；该标签推送也触发了 `ci #68`，其根 workspace 步骤失败（原因未确认）；为根 workspace 步骤增加失败摘要后，`5533250` 触发的 `ci #69`（run `52603821307`）全流程成功，同一代码树根步骤通过。纯文档提交仍不触发 `ci`。
- 操作约定：凡改动根 workspace 依赖并生成根 `Cargo.lock` 后，需同步检查并提交 `apps/reader-desktop/Cargo.lock`；标签构建保留 `--locked`，避免构建时漂移。
