# XY-ARCH-013：可选浏览器验证组件（WebView2 Sidecar）契约 v1.0
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-013 |
| 日期 | 2026-12-29 |
| 状态 | 已实现（Windows target check 通过）·待 Windows 真机复核；组件管理/开关/协议/自动回注/WebView2 sidecar 本体均已落地；2027-01-01 按 `XY-ADR-0021` 扩展为同时承载 WebView 页面执行（协议/端口补充见 §6，待真机验收） |
| 关联 | `XY-PLAN-023` Wave 5D、`XY-PLAN-033 Part B`；`XY-ADR-0017`、`XY-ADR-0021`、`XY-ARCH-009/010/011`、`XY-IMPL-063/064/065`、`XY-IMPL-098` |

## 1. 形态与生命周期

- 主程序**默认不安装、不启动**浏览器验证组件；普通 HTTP 书源链路完全不依赖 WebView2。
- 组件为独立可执行文件 sidecar，安装到应用私有目录 `browser-assist/browser-assist.exe`（非 Windows 为 `browser-assist`），不写系统目录、不需管理员权限。
- 维护页“网络代理”卡片内提供：总开关（默认关闭）、状态（未安装/已安装/运行时就绪/缺少运行时）、安装组件（本地文件选择，≤50 MiB，原子替换）、卸载组件（删除组件目录）。Windows 组件包由 `browser-assist.exe` 与同目录 `WebView2Loader.dll` 组成，安装时一并复制 loader（≤16 MiB），Windows 状态要求两者齐全；见 `XY-ADR-0017`。
- 仅当开关开启、组件已安装、Windows WebView2 Runtime 可用且遇到站点挑战/显式 WebView 时，才临时启动 sidecar；单次会话，完成/超时/取消立即 kill 并等待回收，不驻留。
- 组件文件只从用户本地选择导入，不自动下载执行；未通过签名/哈希分发前不接远程安装源。

## 2. Sidecar 协议

- 输入（stdin，UTF-8 JSON）：`{"url":"https://...","wait_ms":30000}`
- 输出（stdout，UTF-8 JSON，≤2 MiB）：`{"final_url":"https://...","body":"...","cookies":[["name","value"]]}`
- 约束：仅接受 `http://`/`https://`；URL 不进入命令行参数（避免进程列表泄露）；stderr 丢弃；非零退出/空输出/超限/非法 JSON → `BrowserError::Failed`；取消 → kill 返回 `Cancelled`；`wait_ms` 上限 30s，总等待上限 `wait_ms + 10s`。
- 组件内部要求：临时用户数据目录/内存会话、Cookie 仅回传内存、不写日志/备份/诊断、关闭即释放；不得绕过验证码或伪造成功。

## 3. 当前首版落位

- `crates/xy-reader-platform/src/browser/assist.rs`：`component_status/install_component/uninstall_component/SidecarBrowserSolver/component_browser_solver/webview2_runtime_available` 与 3 项测试（安装/卸载生命周期、mock sidecar JSON/取消、缺失/非法 scheme 拒绝）；**当前落位注记（2026-12-31，`XY-IMPL-088`）**：为满足 `XY-ARCH-007` 单文件 ≤400 行，3 项测试迁至 `browser/assist/tests.rs`，生产函数、公开 API 与 `browser::assist::*` 路径保持不变。
- `BrowserError` 增 `Timeout`/`Failed`；`NetworkSettings.browser_assist_enabled`（默认 false，复用 `network.settings` 键，不需要 schema/迁移）。
- `NetworkSettingsFeature::set_browser_assist` 保存开关；`NetworkSettingsCard.slint` 增开关/状态/安装/卸载；`composition/browser_assist.rs` 承接平台调用（bindings 不直接引用 platform）。
- **已补齐（2026-12-29，`XY-ADR-0017`/`XY-IMPL-065`）**：独立 workspace crate `apps/browser-assist` 实现 sidecar 本体——协议校验/截断、Windows 隐藏窗口 + WebView2 环境/控制器、导航轮询、`ExecuteScript` 提取 URL/HTML、`CookieManager.GetCookies`、挑战标记等待至 `wait_ms` 截止、临时用户目录清理重试；`webview2-com 0.39`/`windows 0.62` 仅 Windows target 依赖，根 `Cargo.lock` 不改。
- **待做（不得宣称）**：Windows 真机复核（Release 构建/链接、真实挑战通过、超时/取消退出、缺 Runtime 提示、内存/CPU、组件安装与卸载）；官方签名/哈希组件包与远程分发未启用。

## 4. 网络挑战自动回注（2026-12-29 续）

- 端口：`xy-reader-model::ports::ChallengePageSolver`（`ChallengePage`/`ChallengeSolveError`），网络层不依赖平台或 WebView。
- 注入：`BrowserAssistControl`（`xy-reader-platform::browser::assist_control`）共享 `AtomicBool` 开关；桌面组合根在 `native_source`（搜索/发现/详情/目录/正文）、`subscription_ports`（feed/文章正文）、`dictionary_router`、远程封面客户端注入 `solver()`；默认关闭时返回 `Unsupported`，不启动进程。
- 触发与次数：`NetClient::fetch` 仅在收到 `Challenge` 且已注入 solver 且未求解过时触发；在 `spawn_blocking` 调用（不阻塞 tokio worker），`wait_ms=30000`；成功后把返回 Cookie 合并进内存 CookieJar 并**只重放原请求一次**；若再次遇到挑战直接返回原挑战错误，不循环求解。求解耗时不占用原 HTTP deadline，重放前重置 deadline。
- 失败语义：`Cancelled`→取消、`Timeout`→超时；`Unsupported`/`Failed`/任务失败→不重放，保留原挑战错误（不伪造成功页面）。
- 安全：Cookie 名/值含 CR/LF/`;`/`=` 时忽略；Cookie 仅存内存，不落盘、不写日志；仅接受 http(s)。
- 当前状态：自动回注已由 mock SOLVER/本地 403 回环测试证明；Windows WebView2 sidecar 可执行文件本体已实现并通过 Windows target check（`XY-IMPL-065`），但 Windows 真机验证（安装、开关、实际验证码/JS 挑战通过、内存/CPU、退出回收）仍待真机复核。


## 5. 组件构建与版本（2026-12-30 追加，初始版本 0.1）

- 初始产品版本统一为 `0.1.0`（对外显示 `0.1`）：根 workspace 内部 crate、`apps/reader-desktop`、`apps/browser-assist` 的 `Cargo.toml`/`Cargo.lock` 版本条目同步；桌面通过 `env!("CARGO_PKG_VERSION")` 注入 `with_app_version`，组件支持 `browser-assist.exe --version` 输出 `browser-assist 0.1.0`。
- `.github/workflows/windows-build.yml` 在桌面 release 之外构建 `apps/browser-assist` release（`--locked`），从 `webview2-com-sys` 构建产物定位 `x64/WebView2Loader.dll`，与 `browser-assist.exe` 一同放入 `dist-win/browser-assist/`，打包 `xingyue-browser-assist-windows.zip`，并生成包含桌面/组件版本、commit、tag 的 `VERSION.txt` 与覆盖四类文件的 `SHA256.txt`。
- 产物：桌面 artifact `xingyue-reader-desktop-windows` 包含 `dist-win/`（含 `browser-assist/` 子目录）；组件独立 artifact `xingyue-browser-assist-windows`；`windows-build-latest` 预发布提供桌面 exe、组件 zip、`VERSION.txt`、`SHA256.txt`。
- 约束不变：组件仍仅由用户本地选择导入，不自动下载执行；安装后必须 `browser-assist.exe` 与同目录 `WebView2Loader.dll` 并存才视为已安装（§1）。Windows 真机 release 构建、组件安装/挑战/退出回收与版本校验待 GitHub runner + 真机复核后回写状态；不宣称 PE VERSIONINFO 已嵌入。

## 6. WebView 页面执行扩展（2027-01-01，`XY-ADR-0021`）

- **定位**：同一 sidecar 同时提供两类独立能力——挑战 clearance（原 `{url,wait_ms}` 输入，结果只回注 Cookie）与页面执行（`mode:"render_page"`，返回渲染后 HTML/最终 URL/可选脚本结果）；二者端口分离、不复用缓存。
- **协议 v2（向后兼容）**：
  - 输入字段：`url`（可选，http(s)）、`html`（可选，与 `url` 至少一个）、`wait_ms`（钳制 500–30000）、`mode`（缺省 `"challenge"`，页面执行显式 `"render_page"`）、`script`（可选页面脚本，空表示不执行）。
  - 输出字段：既有 `final_url`/`body`/`cookies`/`user_agent`，新增 `script_result`（可选字符串，脚本返回值；旧组件缺省为空）。
  - 校验：仍限制输入 ≤64 KiB、URL ≤2048、仅 http(s)（`html` 模式除外）；`script` 总长度受输入上限约束；输出仍 ≤2 MiB、UTF-8 截断；非法输入/脚本失败/超时按既有退出码/错误映射，不静默空成功。
- **宿主行为**：`html` 非空时用 `NavigateToString` 载入，否则导航 `url`；页面稳定后若 `script` 非空执行一次并捕获字符串结果（非字符串转 JSON 字符串），`script_result` 作为 `body` 的替代输入由调用方决定；脚本执行不开放任何宿主文件/进程能力。
- **平台与门禁**：仅 Windows WebView2 可用；Linux 等平台 sidecar 返回 `webview2_requires_windows`（映射 `Unsupported`/`Unavailable`）。复用 `BrowserAssistControl` 开关与并发门禁 2/1；单页超时取 `min(源剩余预算, 10s)`；父取消/停止立即 kill 回收。
- **端口**：`xy-reader-model::ports::WebPageFetcher`（请求 `WebPageRequest{url,html,wait_ms,script,cancel}`，响应 `WebPageResponse{final_url,body,script_result,cookies,user_agent}`；错误 `WebPageError{Unsupported,Unavailable,Cancelled,Timeout,TooLarge,Protocol,Failed}`）；`BrowserAssistControl` 实现该端口，桌面组合根同时注入源引擎与 JS `EnginePorts.web_page`。
- **UI**：沿用设置卡片组件状态/开关，不新增 Route/Overlay/页面 ID/global；能力状态（已就绪/未安装/缺少运行时/未开启/非 Windows 不支持）只读投影；`app.slint ≤760`。
- **测试与边界**：Linux 以 mock sidecar 覆盖协议成功/超时/取消/超大/缺组件/脚本结果；Windows 真机覆盖真实 `webView:true`/`webJs`/`java.webView*`、取消回收与组件关闭路径；`getVerificationCode`/登录态/`sourceRegex` 不在本扩展（W2 后置）。