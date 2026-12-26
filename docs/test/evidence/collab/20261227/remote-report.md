# 远程重任务执行报告（task/heavy-4581b51）

- 基线提交：`4581b51be15b4407f91a4c5b7da976f5dba45bf4`（`main`，文档同步后的干净基线）
- 任务分支：`task/heavy-4581b51`（从基线新建，未修改/未推送 `main`）
- 执行日期：2026-12-27（+08）
- 执行环境：Ubuntu 容器（cubebox-，内核 6.6.69-cube.guest），x86_64，5 核可见 / cgroup 4 核，8.2 GiB 内存（无 Swap），119 GB 可用磁盘
- 工具链：rustc 1.99.1 / cargo 1.99.1，Python 3.11
- 说明：本次为只读证据型任务，未修改依赖、未改 lockfile、未修改源码、未通过改代码掩盖任何失败

## 一、各项任务状态总览

| # | 任务 | 状态 | 关键结果 | 证据文件 |
|---|------|------|---------|---------|
| 1 | `apps/reader-slice` 测试 | **通过** | 24 passed / 0 failed / 2 ignored | `remote-evidence-tests.md` |
| 1 | `xy-local` 独立测试 | **通过** | 15 passed / 0 failed（跨 3 个测试二进制） | `remote-evidence-tests.md` |
| 1 | `cargo fmt --check`（根 + slice） | **通过** | 两处均 rc=0，无差异 | `remote-evidence-tests.md` |
| 2 | `tools/ui_gate.py` | **通过** | `app.slint=741` 行；errors=0 warnings=0 | `remote-evidence-gates.md` |
| 2 | `tools/engine_gate.py` | **通过** | `members=22`；errors=0 warnings=0 | `remote-evidence-gates.md` |
| 3 | 滚动模式 `scroll_bench` + 5k/10k 长章节布局/滚动压力 | **通过** | 见第三节，>16.7ms 帧 0，内存峰值 104.9 MiB | `remote-evidence-perf.md` |
| 4 | Android NDK 与 10 核心 crate `aarch64-linux-android` check | **未执行（环境受限）** | 无 NDK、无 `aarch64-linux-android` target | 见第四节 |
| 5 | 依赖 / 许可证 / NOTICE / 过时依赖 / 安全公告审计 | **完成（含发现）** | 见第五节与 `remote-evidence-audit.md` | `remote-evidence-audit.md` |

**总体结论**：可执行项（1、2、3）全部通过，无测试失败；任务 4 因环境无 Android NDK 标注为「未执行」；任务 5 审计发现若干第三方依赖的已知安全公告与过时项（属依赖治理范畴，本次按约束不修改依赖/lockfile，交主工作区评估）。

## 二、任务 1 / 2 复现命令与结果

```bash
# 格式检查（根工作区与独立 UI 切片）
cargo fmt --check
(cd apps/reader-slice && cargo fmt --check)

# xy-local 独立测试
cargo test -p xy-local

# apps/reader-slice 测试
(cd apps/reader-slice && cargo test)

# 门禁
python3 tools/ui_gate.py
python3 tools/engine_gate.py
```

- `cargo fmt --check`：根、slice 均 rc=0，输出为空（无格式差异）。
- `xy-local`：`test result: ok` 共 15 个通过（6 + 7 + 2；另 0 个 doc-test），0 failed。
- `apps/reader-slice`：`test result: ok. 24 passed; 0 failed; 2 ignored`（2 个 ignored 为标注的 live network 下载与 Phase 6 性能基准，属预期跳过）。
- `ui_gate`：`app.slint=741 行；errors=0 warnings=0`。
- `engine_gate`：`members=22`，6 个 engine crate 行数上限检查 `errors=0 warnings=0`。

> 网络说明：沙箱代理在 `index.crates.io` 上间歇返回 HTTP 502，cargo 自动重试后成功完成依赖拉取；不影响任何一项最终结果，原始日志中的 502 重试告警已如实保留在 `remote-evidence-tests.md`。

## 三、任务 3：滚动模式与 5k/10k 压力测试

复现命令：

```bash
cargo run --release -p xy-render --example scroll_bench -- --runs 11
```

`scroll_bench` 覆盖 5000 字与 10000 字长章节连续布局、视口切片、锚点换算、512px 瓦片冷渲染、首屏渲染、以及 10k 字章 16px/步连续滚动模拟（4521 步，48 MiB LRU 缓存）。关键实测（本机 4 核 / 8 GiB，release 构建，硬件与基线证据主机不同，数值仅作本机参考）：

| 指标 | 5000 字 | 10000 字 |
|------|---------|----------|
| 连续布局 p50 / p90 | 1.765 / 1.794 ms | 3.492 / 3.514 ms |
| 视口切片 p50 | 0.0019 ms | 0.0022 ms |
| 锚点换算 p50 | 0.00034 ms | 0.00059 ms |

- 瓦片冷渲染：12 次，p50 1.257 ms / p90 1.349 ms / max 1.393 ms；首屏冷渲染 1.139 ms（900x640）。
- 滚动模拟：4521 步，tile_misses=144，p50 0.013 ms / p90 0.015 ms / max 1.382 ms，**>16.7ms 帧 = 0**，缓存 21 项 / 48,384,000 字节（48 MiB）。
- 内存峰值：**VmHWM = 104.9 MiB**（VmRSS = 104.9 MiB，cache_limit=48 MiB）。
- 完整输出见 `remote-evidence-perf.md`。
- 边界：不含窗口合成/GPU/显示帧率；无显示环境，人工视觉与手感验收未执行（与 Phase 8 边界一致）。

## 四、任务 4：Android NDK 检查（未执行）

```bash
echo "ANDROID_NDK_HOME=$ANDROID_NDK_HOME ANDROID_NDK_ROOT=$ANDROID_NDK_ROOT"
rustup target list --installed
find / -maxdepth 4 \( -name "ndk-build" -o -name "aarch64-linux-android*-clang" \) 2>/dev/null
```

- `ANDROID_NDK_HOME` / `ANDROID_NDK_ROOT` / `ANDROID_HOME` 均为空；
- 未发现 `ndk-build` 或 `aarch64-linux-android*-clang`；
- `rustup target list --installed` 仅 `x86_64-unknown-linux-gnu`，无 `aarch64-linux-android`。

**结论：未执行**。原因：环境未安装 Android NDK 与 `aarch64-linux-android` Rust target，无法进行 10 个核心 crate 的 `cargo check --target aarch64-linux-android`。按约束未通过降级测试或改代码规避。如需补做，需在主工作区具备 NDK 的环境中执行。

## 五、任务 5：依赖、许可证、NOTICE、过时依赖与安全公告审计

- **依赖规模**：`Cargo.lock` 共 410 个包（388 个 registry 包 / 367 个不同名称 + 22 个本地 workspace 包）；直接第三方依赖 44 个。20 个包存在多版本并存（如 `windows-sys` 3 个版本、`syn`/`rand`/`hashbrown`/`base64`/`png` 等 2 个版本）。
- **许可证**：项目 GPL-3.0-or-later（`LICENSE` 全文存在）；`NOTICE` 含第三方组件、参考资料与合规声明，与主要依赖许可一致。抽样核对 34 个核心直接依赖的 crates.io 许可字段，均为 MIT / Apache-2.0 / BSD-3-Clause / ISC / GPL-3.0-only(Slint) 等宽松或合规许可，无 GPL 传染性冲突项（Slint 以 GPL-3.0 口径使用，与项目一致）。`cargo-deny` / `cargo-audit` / `cargo-outdated` 未安装，未做 deny 白名单自动化校验（见下）。
- **过时依赖**：对 44 个直接依赖查询 crates.io 最新稳定版，17 个存在更新版本（含 `zip` 2.6.1→9.10.1、`rusqlite` 0.32.1→0.44.0、`rquickjs` 0.13.0→0.15.0、`reqwest` 0.12.28→0.13.5、`scraper` 0.24.0→0.29.0、`cbc`/`des`/`hmac`/`md-5`/`sha2` 等）。多数为跨大版本升级，需在功能兼容性前提下评估。
- **安全公告**：基于 RustSec `advisory-db`（1674 条公告，2026-12 快照）对 `Cargo.lock` 做包名+版本区间匹配，包名命中 130 条，其中版本落入未修复区间的 **13 条**（含 9 条实际安全漏洞公告与 4 条 unmaintained 信息性公告），另 21 条 `unsound`/`unmaintained` 信息性告警。需要重点关注的实际漏洞（9 条）：

  - `zip 2.6.1`（6 条）：RUSTSEC-2026-0367/0368/0369/0429/0545/0548（SUID/SGID、符号链接越界、DoS、AES 认证绕过、局部头名称不一致；修复 ≥9.0.0 / 9.0.5），另 `zip` 在 0367/0368/0369/0429/0545 的修复版本为 ≥9.0.0，0548 为 ≥9.0.5
  - `sevenz-rust 0.6.1`（1 条）：RUSTSEC-2026-0245（解压路径遍历导致任意文件写入，无 patched 版本）；另 `RUSTSEC-2026-0246` unmaintained
  - `libsqlite3-sys 0.30.1`（1 条）：RUSTSEC-2026-0459（bundled SQLite CVE-2026-119375，未初始化内存暴露；修复 ≥0.39.0）
  - `rquickjs-sys 0.13.0`（1 条）：RUSTSEC-2026-0709（vendor 的 quickjs-ng 快照存在 UAF；修复 ≥0.15.0）
  - 13 条中的 4 条 unmaintained（信息性）：`ring 0.17.14`、`fxhash 0.2.1`、`sevenz-rust 0.6.1`（0246）、`chrono 0.4.46`；另 21 条仅信息性告警中包括 `rand 0.8.8` RUSTSEC-2026-0097 unsound（需自定义 logger + `rand::rng()` 条件）等，不计入上述 13 条受影响公告。
  - 分类修正说明（主工作区合并时核对）：`remote-evidence-audit.md` 列出 13 条受影响公告 = 9 条实际安全漏洞（`sevenz-rust` 1、`zip` 6、`libsqlite3-sys` 1、`rquickjs-sys` 1）+ 4 条 unmaintained（`ring`、`fxhash`、`sevenz-rust`、`chrono`）；原稿误写为“8 条实际安全漏洞 + 4 条 unmaintained”，已按明细更正，证据原文未改。
- 原始匹配明细与许可证抽样见 `remote-evidence-audit.md`。

## 六、失败项日志路径与 evidence 文件

本次**无测试失败项**。所有 6 项任务的证据均以精简形式提交于 `docs/test/evidence/collab/20261227/`：

- `remote-report.md`（本文件）
- `remote-evidence-tests.md`（fmt + xy-local + reader-slice 完整输出，含代理 502 重试告警）
- `remote-evidence-gates.md`（ui_gate + engine_gate 完整输出）
- `remote-evidence-perf.md`（scroll_bench 完整输出）
- `remote-evidence-audit.md`（依赖清单、直接依赖、过时依赖、许可证、安全公告明细）

## 七、是否发现需要主工作区另行修复的代码问题

- **代码缺陷：未发现**。任务 1/2/3 全部通过，`apps/reader-slice` 与 `xy-local` 测试、fmt、双门禁、滚动压力基准均无失败，无需另开代码修复提交。
- **需主工作区另行评估的非代码事项**（本次按约束不修改依赖或 lockfile，未做任何改动）：
  1. 上述 9 条实际安全漏洞公告对应的第三方依赖升级（尤其 `zip` 6 条、`sevenz-rust` 1 条、`libsqlite3-sys` 1 条、`rquickjs-sys` 1 条），其中 `zip` 与 `sevenz-rust` 涉及解压路径安全，建议评估是否触及实际调用路径并安排升级；
  2. `cargo-deny` / `cargo-audit` / `cargo-outdated` 未安装且仓库无 `deny.toml`，`NOTICE` 中「CI 使用 cargo-deny 做许可白名单检查」目前无对应 CI 步骤/配置落地，建议主工作区核实该声明与实际配置是否一致；
  3. 若需 Android 交叉编译验证，请在具备 NDK 与 `aarch64-linux-android` target 的环境补做任务 4。
