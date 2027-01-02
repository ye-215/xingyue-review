# XY-IMPL-108：浏览器辅助 sidecar 启动 ETXTBSY 偶发失败修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-108 |
| 日期 | 2027-01-02 |
| 状态 | 已实施并推送；本地复现与修复验证通过；`ci #148` 全部通过 |
| 关联 | `XY-ADR-0021`、`XY-ARCH-013`、`XY-IMPL-098`、`XY-ENG-002 v2.3`、`XY-DOC-000 v1.0` |
| 约束 | 只修复平台 sidecar 启动瞬态错误处理与对应实现记录；不改协议、错误语义、依赖、版本号与 UI |

## 1. 问题与根因

`ci #147` 的 `root-test` 失败于：

- 用例：`crates/xy-reader-platform/src/browser/web_page.rs` 的 `browser::web_page::tests::invalid_output_is_protocol_error`
- 现象：`Unavailable("browser_assist_start_failed")`，断言原因为 `Protocol(_)` 未满足
- 位置：`SidecarPageExecutor::execute` 调用 `Command::spawn()` 启动 sidecar 处

本地以同提交循环执行 `cargo test -p xy-reader-platform --lib browser::web_page` 可复现：第 19 轮出现同样失败。临时打印 spawn 错误确认 `ErrorKind::ExecutableFileBusy`、`raw_os_error = Some(26)`，即 Linux `ETXTBSY`。

根因是测试并行运行时，一侧线程刚写入 mock sidecar 可执行脚本，另一侧线程 `fork` 出的子进程短暂继承了该文件的写文件描述符；脚本执行时内核返回 `ETXTBSY`。这是 Linux 多线程程序“写脚本后立即执行”的典型瞬态竞态，不是脚本内容、权限或 sidecar 协议问题。

## 2. 修复内容

- `crates/xy-reader-platform/src/browser/web_page.rs`
  - 新增 `spawn_sidecar(binary: &Path) -> Result<Child, WebPageError>`，封装原有 `Command::new(binary).stdin(...).stdout(...).stderr(...).spawn()`；
  - 仅当错误类型为 `std::io::ErrorKind::ExecutableFileBusy` 时执行有限重试：最多 5 次尝试、每次间隔 10ms；
  - 其他错误及最后一次失败仍返回原有 `WebPageError::Unavailable("browser_assist_start_failed")`，不改变对外错误语义与协议；
  - `SidecarPageExecutor::execute` 改为调用 `spawn_sidecar(&self.binary)?`。

## 3. 验证

本地（2027-01-02，Linux，Rust 1.100.1）：

| 检查 | 结果 |
|---|---|
| 修复前循环复现 `browser::web_page` | 40 轮内第 19 轮复现 `Unavailable("browser_assist_start_failed")`，确认 `ETXTBSY`（errno 26） |
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p xy-reader-platform --lib --locked` | 40 passed / 0 failed |
| `cargo test -p xy-reader-platform --lib browser::web_page --locked` 连续 120 轮 | 全部通过，0 次失败 |
| `cargo test --workspace --locked` | 全部通过 |
| `python3 tools/doc_gate.py` | 通过：`active_docs=8 supplementary=9 docs=18 links=52 rules=18 errors=0 warnings=0` |
| `python3 tools/ui_gate.py` | 通过：`errors=0 warnings=2`（既有页面行数告警） |
| `python3 tools/engine_gate.py` | 通过：`errors=0 warnings=13`（既有规模告警） |

GitHub Actions：

- 修复提交：`1f7e2af`（`fix(platform): retry browser-assist spawn on transient ETXTBSY`）
- `ci #148`（run `53261474466`）：`fast-gates`、`root-test`、`desktop-test`、`heavy-smoke` 全部成功，整体状态 Success。

## 4. 未验项与风险

- 本次修复未改变 sidecar 协议、Windows WebView2 宿主或产物契约；未重新打 Windows 构建标签，现有 `build-win-wp3-20270102b` 测试包对应 `361d81d`，不包含此内核启动重试改动。
- 重试仅覆盖 `ETXTBSY` 瞬态错误，不掩盖权限、路径缺失、输出损坏等其他启动失败；其他错误仍按原错误语义返回。
- Windows 目标编译与真机未在本轮重跑；后续如需让 Windows 包包含此改动，应重新触发 Windows 构建并按 `XY-PLAN-038` 验证。
