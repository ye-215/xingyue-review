# XY-ARCH-013：可选浏览器验证组件（WebView2 Sidecar）契约 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-013 |
| 日期 | 2026-12-29 |
| 状态 | 设计中（首版组件管理/开关/协议已落地；Windows WebView2 组件本体与挑战自动回注待真机阶段） |
| 关联 | `XY-PLAN-023` Wave 5D；`XY-ARCH-009`、`XY-ARCH-011`、`XY-IMPL-063` |

## 1. 形态与生命周期

- 主程序**默认不安装、不启动**浏览器验证组件；普通 HTTP 书源链路完全不依赖 WebView2。
- 组件为独立可执行文件 sidecar，安装到应用私有目录 `browser-assist/browser-assist.exe`（非 Windows 为 `browser-assist`），不写系统目录、不需管理员权限。
- 维护页“网络代理”卡片内提供：总开关（默认关闭）、状态（未安装/已安装/运行时就绪/缺少运行时）、安装组件（本地文件选择，≤50 MiB，原子替换）、卸载组件（删除组件目录）。
- 仅当开关开启、组件已安装、Windows WebView2 Runtime 可用且遇到站点挑战/显式 WebView 时，才临时启动 sidecar；单次会话，完成/超时/取消立即 kill 并等待回收，不驻留。
- 组件文件只从用户本地选择导入，不自动下载执行；未通过签名/哈希分发前不接远程安装源。

## 2. Sidecar 协议

- 输入（stdin，UTF-8 JSON）：`{"url":"https://...","wait_ms":30000}`
- 输出（stdout，UTF-8 JSON，≤2 MiB）：`{"final_url":"https://...","body":"...","cookies":[["name","value"]]}`
- 约束：仅接受 `http://`/`https://`；URL 不进入命令行参数（避免进程列表泄露）；stderr 丢弃；非零退出/空输出/超限/非法 JSON → `BrowserError::Failed`；取消 → kill 返回 `Cancelled`；`wait_ms` 上限 30s，总等待上限 `wait_ms + 10s`。
- 组件内部要求：临时用户数据目录/内存会话、Cookie 仅回传内存、不写日志/备份/诊断、关闭即释放；不得绕过验证码或伪造成功。

## 3. 当前首版落位

- `crates/xy-reader-platform/src/browser/assist.rs`：`component_status/install_component/uninstall_component/SidecarBrowserSolver/component_browser_solver/webview2_runtime_available` 与 3 项测试（安装/卸载生命周期、mock sidecar JSON/取消、缺失/非法 scheme 拒绝）。
- `BrowserError` 增 `Timeout`/`Failed`；`NetworkSettings.browser_assist_enabled`（默认 false，复用 `network.settings` 键，不需要 schema/迁移）。
- `NetworkSettingsFeature::set_browser_assist` 保存开关；`NetworkSettingsCard.slint` 增开关/状态/安装/卸载；`composition/browser_assist.rs` 承接平台调用（bindings 不直接引用 platform）。
- **待做**：Windows WebView2 sidecar 本体（建议后续独立 crate/ADR 记录依赖）、挑战失败→solver→Cookie 合并→重放一次的网络自动回注、Windows 真机 Spike 内存/CPU/退出验证。未接自动回注前，组件只提供管理/开启/安装/卸载与可复用的 sidecar solver，不宣称自动通过挑战。

## 4. 网络挑战自动回注（2026-12-29 续）

- 端口：`xy-reader-model::ports::ChallengePageSolver`（`ChallengePage`/`ChallengeSolveError`），网络层不依赖平台或 WebView。
- 注入：`BrowserAssistControl`（`xy-reader-platform::browser::assist_control`）共享 `AtomicBool` 开关；桌面组合根在 `native_source`（搜索/发现/详情/目录/正文）、`subscription_ports`（feed/文章正文）、`dictionary_router`、远程封面客户端注入 `solver()`；默认关闭时返回 `Unsupported`，不启动进程。
- 触发与次数：`NetClient::fetch` 仅在收到 `Challenge` 且已注入 solver 且未求解过时触发；在 `spawn_blocking` 调用（不阻塞 tokio worker），`wait_ms=30000`；成功后把返回 Cookie 合并进内存 CookieJar 并**只重放原请求一次**；若再次遇到挑战直接返回原挑战错误，不循环求解。求解耗时不占用原 HTTP deadline，重放前重置 deadline。
- 失败语义：`Cancelled`→取消、`Timeout`→超时；`Unsupported`/`Failed`/任务失败→不重放，保留原挑战错误（不伪造成功页面）。
- 安全：Cookie 名/值含 CR/LF/`;`/`=` 时忽略；Cookie 仅存内存，不落盘、不写日志；仅接受 http(s)。
- 当前仍未完成：Windows WebView2 sidecar 可执行文件本体、Windows 真机验证（安装、开关、实际验证码/JS 挑战通过、内存/CPU、退出回收）仍待后续；自动回注目前仅由 mock SOLVER/本地 403 回环测试证明。
