# ADR-0021：WebView 页面执行能力纳入 1.0 与 Windows 受控边界

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0021 |
| 日期 | 2027-01-01 |
| 状态 | 已接受（用户 2026-12-31 决策：WebView 是 1.0 内能力、MVP 不止 `webView:true`、仅支持 Windows） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-PLAN-033` Part B、`XY-ARCH-010`、`XY-ARCH-013`、`XY-COMPAT-001`、`XY-SPEC-003`、`XY-SPEC-005`、`XY-ADR-0017`、`XY-ARCH-008/011` |

## 背景

`XY-COMPAT-001 v0.5` 将 `webView:true`、`ruleContent.webJs`、`java.webView*`/`startBrowser*`/`getVerificationCode` 全部列为 1.0 不生效；`browser-assist` 已具备 Windows WebView2 sidecar 与挑战回注（`XY-ADR-0017`/`XY-ARCH-013`），但只用于反爬挑战 clearance。3000 源测试中 `webView:true` 仍是最主要可识别缺口之一（197 个字段级错误，Part B 范围），而用户已明确 WebView 属于 1.0 能力、MVP 不止 `webView:true`、仅 Windows。需要将“挑战 clearance”与“书源主动页面执行”拆成两个独立能力，并冻结 MVP 最小范围，避免无界扩大为通用浏览器自动化。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A：维持 1.0 不支持，仅后置 | 沿用 v0.5 边界 | 实现最少 | 与用户 1.0 内决策冲突，`webView:true`/`webJs` 源持续不可用 |
| B：MVP 仅 `webView:true` | 只做 URL 选项页面取回 | 范围最小 | 不满足“MVP 不止 `webView:true`”，`webJs`/`webView*` 源仍不可用 |
| C：Windows 复用 sidecar，纳入受控最小页面执行集合（选定） | `webView:true` + `webJs` + `java.webView*`/`startBrowser*` URL 模式；验证码/登录态后置 | 复用既有 sidecar 与门禁，边界可控，覆盖主要规则调用 | Windows 真机需验证；sidecar 协议与 JS 宿主端口需扩展 |

## 决策

1. **1.0 内能力、仅 Windows**：WebView 页面执行纳入 1.0；仅 Windows 通过既有 `browser-assist` WebView2 sidecar 提供；Linux/其他平台固定 `Unsupported`/`Unavailable`，不伪造成功、不新增 WebKitGTK 等第二套 WebView 技术栈。
2. **两类能力分离**：挑战 clearance（`ChallengePageSolver`，Cookie 回注重放一次）与书源页面执行（`WebPageFetcher`，返回页面 HTML/最终 URL/脚本结果）是两个独立端口，不复用结果缓存、不互相冒充；均复用 sidecar 并发门禁（桌面 2 / 低配 1）。
3. **MVP 范围（W1）**：
   - URL options `webView:true`：GET/模板 URL 页面加载，返回渲染后的 HTML 与最终 URL 交给现有五阶段规则解析；支持 URL 模板/请求头来源沿用书源 header（MVP 不保证自定义请求头注入页面，先冻结为仅 URL + 等待 + 可选页面脚本，避免伪造能力）；`method`/`body` 在 `webView:true` 下不支持并显式诊断或保守拒绝。
   - `ruleContent.webJs`：页面加载后在该页面执行一次脚本，返回字符串作为正文规则输入（脚本为空返回渲染后 HTML）；执行受 sidecar 总超时与取消约束。
   - `java.webView(html, url, js)` / `java.webViewGetSource(html, url, js, sourceRegex)` / `java.webViewGetOverrideUrl(html, url, js, overrideUrlRegex)` / `java.getWebViewUA()`；`java.startBrowser` / `startBrowserAwait` 在 MVP 以隐藏页面加载返回 HTML（不弹交互窗口、不等待人工验证）；`html` 非空时支持页面 HTML 载入，`url` 非空时加载 URL，二者至少一个。
   - **排除（W2/后置）**：`java.getVerificationCode`（需人工交互 UI）、登录态/Cookie 持久化注入、`sourceRegex` 媒体嗅探、真实外部浏览器人工验证、页面内任意宿主能力开放。调用被排除 API 必须显式返回 `Unsupported`（不静默空成功）。
4. **资源与取消**：单页超时取 `min(源剩余预算, 10s)`（与 `XY-ARCH-010 §3.2.2` WebView 10s 一致）；单页 HTML 与 HTTP 响应上限一致（sidecar stdout ≤2 MiB、正文与现有截断规则一致）；父会话取消/停止/软截止立即 kill 并回收 sidecar，不等待导航自然结束；失败不重试（挑战回注仍沿用原一次重放语义）。页面任务计入单源共享预算，不占 HTTP host gate。
5. **失败与诊断**：端口错误区分 `Unsupported`/`Unavailable`/`Timeout`/`Cancelled`/`TooLarge`/`Protocol`/`Failed`，映射到既有 `SourceFailure`；超时设置 `timeout_stage=webview`；组件未安装/未开启/缺运行时反馈明确原因，不静默回退 HTTP；不记录页面正文/Cookie 到日志/备份/诊断。
6. **UI 边界**：遵守 `XY-ARCH-008`，不新增 Route/Overlay/页面 ID/global，`app.slint ≤760`；仅在既有设置卡片/状态条/行内状态投影能力状态与失败文案，文案先入规格/设计文档再改 Slint。
7. **规则编译边界**：`webView:true` 不再作为 `unsupported_url_option` 诊断；`ruleContent.webJs` 不再作为 `unsupported_field` 告警并进入内容执行；`sourceRegex` 保持不支持诊断；`java.webView*` 在 JS 宿主存在 WebView 端口时执行，缺失端口时返回 `webview_unavailable`/`Unsupported`。

## 理由

- 满足用户三项决策，同时沿用 `XY-ADR-0017` 的 sidecar 隔离与默认关闭安全模型，不把 WebView2 依赖带入主程序。
- 通过独立 `WebPageFetcher` 端口保持 `xy-reader-net` HTTP-only、`xy-reader-source` 不依赖平台 crate；sidecar 协议可 mock，Linux CI 可覆盖全部错误分支。
- 将验证码/登录态排除在 MVP 外，避免把“页面执行”扩大为不可验收的通用浏览器自动化；核心 `webView:true`/`webJs`/`webView*` 可静态、协议级与 Windows 真机分别验收。

## 后果

- 正面：BookSource 规则缺口中的 WebView 类可在 Windows 1.0 版本执行；Linux 行为稳定为显式不支持；测试可控。
- 负面 / 成本：`browser-assist` 协议需兼容新旧字段（旧输入 `{url,wait_ms}` 仍可用）；Windows WebView2 宿主需支持可选页面脚本/HTML 载入；需 Windows 真机验证 script 执行、取消回收与真实书源；`getVerificationCode`/登录态仍不可用。
- 后续行动：先按本 ADR 同步 `XY-COMPAT-001`/`XY-ARCH-010/013`/`XY-SPEC-003/005`，再实施 W1 与测试；Windows 真机验收前不得宣称达标。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2027-01-01 | 新建并接受：WebView 纳入 1.0、仅 Windows、MVP 含 `webView:true`/`webJs`/`java.webView*`/`startBrowser*`，验证码与登录态后置；独立 `WebPageFetcher` 与挑战 clearance 分离 |
