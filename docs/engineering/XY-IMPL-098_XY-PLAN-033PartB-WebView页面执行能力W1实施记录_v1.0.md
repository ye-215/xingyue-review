# XY-IMPL-098：XY-PLAN-033 Part B / XY-ADR-0021 WebView 页面执行能力（W1 核心）实施记录 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-IMPL-098 |
| 版本 | v1.0 |
| 日期 | 2027-01-01 |
| 关联 ADR | `XY-ADR-0021`（WebView 1.0 内、仅 Windows、MVP 不止 `webView:true`） |
| 关联方案/规格 | `XY-PLAN-033 Part B`、`XY-COMPAT-001 v0.5（补充 3）`、`XY-ARCH-010 v1.2`（§11）、`XY-ARCH-013 v1.0`（§6）、`XY-SPEC-003 v2.2（补充 1）`（§2.18）、`XY-SPEC-005 v0.2（校订 3）` |
| 状态 | P0 文档闸门完成；B1～B4 已实现并通过 Linux mock/单测与门禁；Windows 真机与 GitHub CI 待验 |

## 1. 范围与约束

- 仅实施 `XY-ADR-0021` MVP：`webView:true`、`ruleContent.webJs`、`java.webView(html,url,js)`/`webViewGetSource`/`webViewGetOverrideUrl`/`startBrowser`/`startBrowserAwait`；`getVerificationCode`、登录态/Cookie 持久化、`sourceRegex` 与 Linux/其他平台页面执行显式不支持。
- 复用既有 `browser-assist` sidecar 与开关/并发门禁（桌面 2/低配 1），不新增依赖、不改 schema/迁移/Route/Overlay/global、`app.slint` 仍 757 行；不新增第二套 WebView 技术栈。
- 先修订 ADR/契约/架构/规格，再改代码（本记录对应提交同时包含文档与代码）。

## 2. 文档闸门（P0）

- 新增 `XY-ADR-0021`（并登记 `XY-ADR-0000`）：WebView 纳入 1.0、仅 Windows；挑战 clearance（`ChallengePageSolver`）与页面执行（`WebPageFetcher`）端口分离；MVP 与 W2 边界、超时/取消/错误/UI 约束。
- `XY-COMPAT-001` v0.5（补充 3）：废止“WebView 全部 1.0 不生效”，更新 §3.6 注、§12.2 L2a/L2b 与覆盖行、§12.3、B-8、§12.6 URL/登录行，新增 §12.8 MVP 边界。
- `XY-ARCH-010 v1.2` 新增 §11：端口分离、sidecar/管线/JS 接入、错误与观测；`XY-ARCH-013` 新增 §6：sidecar 协议 v2、宿主行为、门禁与测试边界。
- `XY-SPEC-003 v2.2（补充 1）` 新增 §2.18 `WebPageFetcher` 契约；`XY-SPEC-005 v0.2（校订 3）`：`webView:true` 不再编译期诊断，`ruleContent.webJs` 纳入内容阶段（页面脚本原文不经规则 JS 静态校验），`sourceRegex`/`getVerificationCode` 仍不支持。

## 3. 实现内容（B1～B4）

| 层 | 文件 | 改动 |
|---|---|---|
| 模型端口 | `crates/xy-reader-model/src/ports/web_page.rs`（新）、`ports/mod.rs` | 新增 `WebPageFetcher`/`WebPageRequest`/`WebPageResponse`/`WebPageError`；与挑战端口独立。 |
| sidecar 协议 | `apps/browser-assist/src/protocol.rs`、`main.rs` | 输入兼容旧 `{url,wait_ms}`，新增可选 `html`/`mode`/`script`；`mode=render_page` 校验（url/http 或 html、非法 mode、脚本上限）；输出兼容新增 `script_result`；单测覆盖 HTML/脚本/非法 mode。 |
| Windows 宿主 | `apps/browser-assist/src/windows_host.rs` | `html` 非空用 `NavigateToString`，否则导航 URL；页面稳定后执行可选脚本并抽取 JSON 值转字符串作为 `script_result`；`solve(&SidecarInput)` 适配挑战/页面两类请求。**未在 Windows 真机编译/运行，待 CI/真机复核。** |
| 平台端口 | `crates/xy-reader-platform/src/browser/web_page.rs`（新）、`assist.rs`、`assist_control.rs`、`mod.rs` | `SidecarPageExecutor`（启动/超时/取消 kill/输出上限/协议校验）实现页面请求；`BrowserAssistControl` 同时实现 `WebPageFetcher`（复用开关 + 并发门禁，非 Windows/未开启/缺运行时报 Unsupported/Unavailable）；新增 `page_fetcher()` 句柄；5 个 Linux mock sidecar 测试（成功脚本结果/缺组件/坏输出/预取消/运行取消回收）。 |
| 规则编译 | `crates/xy-reader-rule/src/ir/compile/url_rule.rs`、`compile/source.rs` | `webView:true` 不再产 `unsupported_url_option`；`ruleContent.webJs` 不再作为不支持字段告警，保存页面脚本原文（不参与规则 JS 静态校验，避免浏览器语法误报阻断整源）；`sourceRegex`/`canReName` 不支持不变；更新 `compile_ir`/`compat_plan033` 断言。 |
| 源引擎 | `crates/xy-reader-source/src/engine.rs`、`pipeline/request.rs`、`pipeline/fetch.rs`、`pipeline/web_fetch.rs`（新）、`pipeline/content.rs` | `SourceEngine` 增加可选 `web_page` 端口与 `with_parts_and_raw_http_web_page` 构造（旧构造保留 None）；`RequestSpec` 增加 `web_view`/`web_js`，`spec_from_options`/`spec_from_raw_options` 识别；`fetch_spec` 在 `web_view` 或 `web_js` 时走页面端口（`spawn_blocking`，单页超时 `min(源剩余预算,10s)`），缺失端口显式 `webview_unavailable` 不回退 HTTP；`webJs` 存在时把脚本传给页面执行并优先取 `script_result`；错误映射（Timeout→`webview` stage，Unsupported/Unavailable→Unsupported，TooLarge/Protocol/Failed 显式失败）。4 个集成测试（`webView:true` 不走 HTTP、`webJs` 脚本结果作为正文输入、缺端口显式失败不回退、超时映射 `webview`）。 |
| JS 宿主 | `crates/xy-reader-js/src/ports`（`pool.rs`/`worker.rs`/`job.rs`/`runtime_eval.rs`）、`host/webview.rs`（新）、`host/dispatch_io.rs`、`prelude.rs` | `EnginePorts.web_page` 可选注入；`java.webView*`/`startBrowser*` 走页面端口并兼容 Legado 3 参 `(html,url,js)` 与旧 `(url)`/`(url,js)` 调用；`webViewGetOverrideUrl` 返回 final URL；`startBrowser*` 隐藏加载不弹窗；`getVerificationCode`/`openUrl` 仍 `unsupported_api`，`webViewGetSource` 带 `sourceRegex` 显式 `webview_source_regex_unsupported`；无端口返回 `webview_unavailable`。2 个集成测试覆盖成功路径/兼容参数/后置 API/缺端口。 |
| 桌面装配与 UI | `apps/reader-desktop/src/composition/native_source/mod.rs`、`ui/components/NetworkSettingsCard.slint` | 同一 `BrowserAssistControl` 分别注入挑战端口与页面端口（共享开关/门禁）；设置卡片文案更新为“浏览器页面辅助（WebView2）”，说明仅 Windows 可选、默认关闭、用于书源页面执行与站点浏览器验证（未新增页面/路由/global，`app.slint=757`）。 |

## 4. 验证结果

- `cargo check -p xy-reader-model -p xy-reader-rule -p xy-reader-platform -p xy-reader-js -p xy-reader-source --offline`：通过（0 warning 收尾）。
- `cargo check -p xy-reader-app --offline`：通过。
- 单测/集成测试（本地 Linux）：
  - `cargo test -q -p xy-reader-rule --offline`：通过（含 `compile_ir`、`compat_plan033`）。
  - `cargo test -q -p xy-reader-js --offline`：通过（含新增 `web_page_host` 2 项）。
  - `cargo test -q -p xy-reader-source --test web_page_plan033 --offline`：4/4 通过。
  - `cargo test -q -p xy-reader-platform web_page --offline`：5/5 通过。
  - `cargo test -q --manifest-path apps/browser-assist/Cargo.toml --offline`（Linux 目标）：协议 8 项通过；Windows 宿主分支未在本机编译。
- 门禁：`python3 tools/engine_gate.py` errors=0 warnings=0；`python3 tools/ui_gate.py` app.slint=757 行，errors=0 warnings=0；`cargo fmt --check`、`git diff --check` 通过。
- GitHub CI：`ci.yml` #117（run `52999376914`，commit `26f48a3`）conclusion **success**；`build-linux-018`（tag 指向 `26f48a3`）构建成功并下载。Linux GUI 实测（Xvfb `:99`，隔离数据，普通源 + `webView:true` 源）：普通源搜索成功 1 条；`webView:true` 源显式失败“暂不支持该类型”，HTTP 夹具无 `/w` 请求（未静默回退 HTTP）；设置页卡片显示“浏览器页面辅助（WebView2）/ 仅 Windows 可选组件 / 组件未安装 / 已关闭”，点击“安装组件…”在无文件选择器的 Linux 上提示“无法打开文件选择器，请稍后重试”（观察项）。详见 `XY-TEST-005 §16` 与 `docs/test/evidence/linux-gui-20270101/plan033-partB/`。
- 3000 源静态复扫（2027-01-01，跳过 `webJs` 原文字面量；归档 `docs/test/evidence/yckceo-3000-20261231/static_support_plan033_partB.txt`）：至少一个字段 Error 源数 546 → **442**；`unsupported_url_option` 已清零；剩余主要 `css_invalid 404`、`xpath_unsupported 70`（S-4 冻结边界）、`connector_disallows_js_regex 55`、`connector_mixed_rule 38`、`js_directive_unsupported 25`、`regex_unsupported 21`、`url_options_invalid 17`、`regex_invalid 14` 等。口径与旧基线不完全同构，仅作趋势参考，不宣称 clean/warn 比例。

## 5. 未验与边界（不得写成达标）

- **Windows 真机未验**：`apps/browser-assist` Windows 宿主编译（`NavigateToString`/脚本 `ExecuteScript` 结果转换）、真实 WebView2 页面执行、`webView:true`/`webJs`/`java.webView*` 真实书源、组件开关/未安装/缺运行时文案、父取消/停止回收 sidecar、`min(源剩余预算,10s)` 端到端行为均待 Windows 真机与 GitHub Actions Windows 构建验证。
- GitHub CI #117 已 success；`XY-TEST-005 §15～§16` 已记录本地/静态结果与 `build-linux-018` Linux GUI 结果；Windows 构建与真机仍待验。
- W2 后置：`getVerificationCode`、登录态/Cookie 持久化注入、`sourceRegex` 媒体嗅探、真实外部浏览器人工验证。
- JS worker 内同步页面端口调用会占用 JS worker 至多单页超时（10s），池超时/取消后由端口取消令牌/sidecar kill 收口；后续若观测到池饥饿再评估异步端口拆分（不在本轮扩大改动）。
