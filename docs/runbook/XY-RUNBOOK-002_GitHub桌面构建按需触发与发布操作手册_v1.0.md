# XY-RUNBOOK-002：GitHub 桌面构建按需触发与发布操作手册 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-RUNBOOK-002 |
| 日期 | 2026-12-30 |
| 依据 | `XY-IMPL-076`、`.github/workflows/{ci,windows-build,linux-build}.yml` |
| 适用仓库 | `github` 远程：`git@github.com:ye-215/xingyue-review.git`（`origin` 为 Gitee，勿混用） |
| 状态 | 生效；`ci #63/#66` 通过；`linux-build #7/#8` 标签构建成功 |

## 1. 三类工作流触发规则

| 工作流 | 自动触发 | 手动/标签触发 | 用途 |
|---|---|---|---|
| `ci.yml` | push / pull_request / workflow_dispatch 且命中代码路径 | 不需要 | 并行 `fast-gates`（ui_gate/engine_gate/doc_gate）、`root-test`（fmt + workspace test，含 `xy-doctor`）、`desktop-test`、`heavy-smoke`（bench/711 源）；工具链/Cargo/target 缓存；按 ref 取消旧运行 |
| `docs-ci.yml` | push / pull_request / workflow_dispatch 且仅命中文档路径 | 不需要 | 纯文档提交的轻量 `doc_gate`，不编译 Rust |
| `windows-build.yml` | **不随分支 push 自动触发** | `workflow_dispatch`；`push` 标签 `build-win-*`、`v*` | 构建 Windows release exe，上传 artifact，发布 `windows-build-latest` |
| `linux-build.yml` | **不随分支 push 自动触发** | `workflow_dispatch`；`push` 标签 `build-linux-*`、`v*` | 构建 Ubuntu 22.04（glibc 2.35）release 二进制，上传 artifact，发布 `linux-build-latest` |

`ci.yml` 的 `push`/`pull_request` 路径过滤：`**/*.rs`、`**/build.rs`、根及嵌套 `Cargo.toml`/`Cargo.lock`、`apps/reader-desktop/ui/**`、`tools/**`、`.github/workflows/ci.yml`。纯文档提交不触发 `ci.yml`，由 `docs-ci.yml` 运行 `doc_gate.py`。

## 2. 并发与取消规则

- `windows-build`：`concurrency.group = windows-build-${{ github.ref }}`，`cancel-in-progress: true`。
- `linux-build`：`concurrency.group = linux-build-${{ github.ref }}`，`cancel-in-progress: true`。
- 同一分支连续手动触发：旧运行被新运行取消，只保留最新。
- 不同标签：`github.ref` 分别为 `refs/tags/build-win-xxx`、`refs/tags/v1.0.0`，互不取消，适合发版并行构建。
- 当前没有 GitHub 管理员认证，无法用 API 取消旧运行；需要时在 GitHub 手机/网页 Actions 对应运行右上角 Cancel。

## 3. 常用命令

### 3.1 手动触发指定分支

```bash
# 触发 Windows 构建
gh workflow run windows-build.yml --ref task/windows-build-plan026-20261230

# 触发 Linux 构建
gh workflow run linux-build.yml --ref task/windows-build-plan026-20261230

# 查看最近运行状态（需 gh 认证）
gh run list --limit 10
gh run watch <run-id>
```

无 `gh` 认证时：GitHub 手机/网页 → Actions → 选择 `windows-build` 或 `linux-build` →「运行工作流」→ 选择分支 → Run。

### 3.2 标签触发

```bash
# Windows 单端测试构建
git tag build-win-001 && git push github build-win-001

# Linux 单端测试构建
git tag build-linux-001 && git push github build-linux-001

# 正式版本标签（默认同时触发 Windows 与 Linux）
git tag v1.0.0 && git push github v1.0.0
```

### 3.3 获取产物

- Windows：
  - `https://github.com/ye-215/xingyue-review/releases/download/windows-build-latest/xingyue-reader-desktop.exe`
  - `.../SHA256.txt`、`.../VERSION.txt`
- Linux：
  - `https://github.com/ye-215/xingyue-review/releases/download/linux-build-latest/xingyue-reader-desktop-linux-x86_64.tar.gz`
  - `.../SHA256.txt`、`.../VERSION.txt`
- 同名 artifact 在 Actions 运行页 Artifacts 区域保留 14 天。
- 产物仅用于测试；Windows 真机验收仍不可由 Linux 虚拟显示替代。

## 4. 分支保护注意事项

需在 GitHub → Settings → Branches 确认：

- 如需分支保护，必需检查按 `ci` 的当前 job 名称配置（`fast-gates`/`root-test`/`desktop-test`/`heavy-smoke`）并确认 `docs-ci`；
- 不要保留 `windows-build` / `linux-build` 为 PR 必需检查，否则按需触发后 PR 可能一直等待。

## 5. 历史验证记录

| 运行 | 说明 |
|---|---|
| `linux-build #3`（commit `b663fdb`） | Ubuntu 22.04 产物构建/发布成功，本地 Xvfb 实测通过（`XY-IMPL-075`） |
| `windows-build #11`（commit `9c2ca98`） | 旧规则下最后一次源码提交触发；运行中已被取消，未完成 |
| `linux-build #5`（commit `9c2ca98`） | 旧规则下最后一次源码提交触发；全部步骤成功，更新 `linux-build-latest` |
| `ci #58`（commit `9c2ca98`） | 根 workspace 成功；桌面壳步骤失败，切 `ubuntu-22.04` 后由 `ci #59` 复验（`XY-IMPL-076`） |
| `ci #59`（commit `3c3ad2e`） | 按需规则推送后**仅触发 ci**，证明 windows/linux 不再随分支 push 自动运行 |
| `linux-build #6`（`b6afec0`） | 标签按需触发成功；`--locked` 因桌面壳 `Cargo.lock` 缺 `xy-reader-store` 的 `fancy-regex` 依赖失败 |
| `linux-build #7`（`1af1843`） | 成功并发布 `linux-build-latest`，Xvfb 实测 `XY-PLAN-026` 与替换净化通过 |
| `linux-build #8`（`31cf5b2`） | 成功；复验多行替换输入保存 `$0\n` 与实际分段通过 |
| `ci #63` / `ci #66` / `ci #69` | 全流程成功；`ci #68` 根 workspace 步骤失败原因未确认，`ci #69`（`5533250`）同代码树通过；根 workspace 步骤已补失败摘要便于后续排查 |

## 6. 排障速查

| 现象 | 处理 |
|---|---|
| 提交后 windows/linux 没跑 | 正常：按需触发，需 `workflow_dispatch` 或标签推送 |
| `gh workflow run` 报 404/未认证 | 先 `gh auth status`；或改用 GitHub 页面手动运行 |
| `linux-build` 产物无法运行 `GLIBC_2.43 not found` | 确认 workflow `runs-on: ubuntu-22.04`，不要改回 `ubuntu-latest` |
| `ci` 缺 fontconfig / Noto CJK | `ci.yml` 必须保留 `libfontconfig1-dev`、`fonts-noto-cjk` 安装步骤 |
| 同一分支连续触发只看到最新运行 | `concurrency` 取消了旧运行，属预期 |
| `cargo build --release --locked` 报 `Cargo.lock` 需更新 | 根 workspace 改依赖后根 `Cargo.lock` 会更新，但独立桌面壳 `apps/reader-desktop/Cargo.lock` 需同步（含成员 `dependencies` 列表）；`cargo metadata --offline` 可定位一致性差异，修正后提交并重新打 `build-linux-*` 标签 |
| 标签推送后 `ci` 也在运行 | 当前 `ci.yml` 无 tags 过滤；标签提交含代码路径改动时会同时触发 `ci`，属现状 |
| 不同 tag 构建同时存在 | 不同 `github.ref`，标签构建不互杀，属预期 |

## 2026-12-30 修正：ci 不再因构建标签重复触发

- 现象：推送 `build-win-002` 标签后，同一提交同时出现 `ci #90`（分支 push）与 `ci #91`（tag push），两次运行内容完全相同。
- 原因：`ci.yml` 的 `on.push` 未声明 `branches` 过滤；GitHub Actions 对 tag push 不使用 `paths` 过滤，导致构建标签也触发完整 CI。
- 修正：`ci.yml` 的 `on.push` 增加 `branches: ['**']`，仅分支推送按路径过滤触发 CI；`build-win-*`/`build-linux-*`/`v*` 标签只触发对应的 `windows-build.yml`/`linux-build.yml`。
