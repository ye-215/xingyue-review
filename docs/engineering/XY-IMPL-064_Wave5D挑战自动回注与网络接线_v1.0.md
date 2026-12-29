# XY-IMPL-064：Wave 5D 挑战自动回注与网络接线 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-064 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-023` Wave 5D；`XY-ARCH-013` §4 |
| 状态 | 已实现并通过离线测试（历史记录）；Windows WebView2 sidecar 本体已由 `XY-IMPL-065` 补齐，真机验证待做 |

## 改动

- 模型层新增 `ports/challenge.rs`：`ChallengePage`、`ChallengeSolveError`、`ChallengePageSolver`，端口与平台/WebView 解耦。
- 平台层新增 `browser/assist_control.rs`：`BrowserAssistControl` 共享开关（`AtomicBool`），仅开启 + 组件存在 + Windows 运行时可用时创建 `SidecarBrowserSolver` 调用；2 项单测（关闭/未安装拒绝、mock sidecar 映射）。
- 网络层：
  - `NetClient::with_challenge_solver` 注入可选 solver；`challenge_solve.rs` 负责 `spawn_blocking`、Cookie 合并与失败映射；`fetch` 在挑战后只求解一次并只重放一次，重放前重置 HTTP deadline；`Unsupported/Failed` 保留原挑战错误。
  - `should_retry` 从 `client.rs` 移至 `retry.rs::should_retry_error`（逻辑不变），保持 `client.rs` ≤400 行。
  - 新增 `tests/challenge_assist.rs` 3 项：求解成功→Cookie 重放一次成功（2 次 HTTP 请求、1 次求解）；持续挑战→只重放一次并保留挑战；solver 不支持→不重放保留原挑战。
- 桌面壳：
  - 组合根构建 `BrowserAssistControl`（初始值读取 `network.settings.browser_assist_enabled`），经 `composition::browser_assist::BrowserAssistHandle` 暴露给壳层（bindings/AppState 不直接引用平台 crate）。
  - 注入到 Native 源引擎、订阅 feed/正文、词典、远程封面 `NetClient`；维护页切换开关时同步 `set_enabled`。
  - 为满足 `bootstrap.rs` 旧文件行数棘轮，将启动夹具种子拆到新文件 `composition/seed.rs`、`composition/seed_subscription.rs`（内容不变），`bootstrap.rs` 由 748 行降至 356 行。

## 验证

- `cargo test -p xy-reader-net --offline --test challenge_assist`：3/3 通过。
- `cargo test -p xy-reader-platform --offline browser::`：7/7 通过。
- `cargo test -p xy-reader-model --offline network_settings`：3/3 通过。
- `cargo check -p xy-reader-app -p xy-reader-net -p xy-reader-platform --offline --tests` 通过。
- 桌面 `cargo fmt --check`、`cargo check --offline --tests` 通过（仅既有 unused 警告）。
- `python3 tools/ui_gate.py`：0/0；`python3 tools/engine_gate.py`：0/0；`git diff --check` 通过。

## 未完成（不得宣称）

- Windows WebView2 sidecar 可执行文件本体（未引入 WebView2 crate、未实现 COM/WebView2 加载页面/提取 Cookie）；
- Windows 真机验证（安装/开关/真实挑战/内存 CPU/退出回收/运行时缺失提示）；
- CHAIN-05 尚未启动（当时状态；后续已由 `XY-IMPL-066` 实现并接入阅读页）。
- Windows WebView2 sidecar 本体（当时未完成；后续已由 `XY-IMPL-065` 实现，Windows target check 通过，真机待复核）。
