# XY-IMPL-063：Wave 5D 可选浏览器验证组件首版记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-063 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-023` Wave 5D；`XY-ARCH-013` |
| 状态 | 组件管理/开关/sidecar 协议首版已实现（历史记录）；Windows WebView2 本体与挑战自动回注已由 `XY-IMPL-064/065` 补齐，真机待复核 |

- 平台层新增 `browser/assist.rs`（364 行）：组件目录与原子安装/卸载（≤50 MiB）、状态查询、WebView2 Runtime 目录检测、`SidecarBrowserSolver`（按需启动子进程，stdin JSON→stdout JSON，仅 http(s)，取消/超时 kill 回收，输出 2 MiB 上限）；`BrowserError` 增 `Timeout`/`Failed`。
- 设置：`NetworkSettings.browser_assist_enabled`（serde default=false，复用 `network.settings`，schema v11 不变）；`NetworkSettingsFeature::set_browser_assist` 保留代理配置并持久化。
- UI：`NetworkSettingsCard.slint` 新增“浏览器验证辅助（WebView2）”默认关闭开关、组件状态、安装组件…/卸载组件按钮与中文消息/错误；`MaintenanceUi`/`MaintenancePage` 绑定；`composition/browser_assist.rs` 封装平台调用，bindings 不直接引用 platform（ui_gate 通过）。
- 未完成（当时状态）：Windows WebView2 sidecar 实现与依赖、自动挑战回注、Windows 真机验证、CHAIN-05。

## 后续状态（2026-12-29）

- 自动挑战回注已由 `XY-IMPL-064` 实现；Windows WebView2 sidecar 本体与 `WebView2Loader.dll` 同步安装已由 `XY-IMPL-065` 实现（Windows target check 通过，真机待复核）；CHAIN-05 已由 `XY-IMPL-066` 实现并接入阅读页。官方签名/哈希组件包与 Windows 真机验证仍未完成。
