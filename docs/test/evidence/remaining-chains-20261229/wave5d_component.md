# Wave 5D 可选浏览器验证组件首版验证（2026-12-29）

> 历史证据注记（2026-12-29）：本文件记录当时验证范围；后续 `XY-IMPL-064/065/066` 已补齐挑战回注、WebView2 sidecar 本体与 CHAIN-05 阅读页内嵌图片（均待真机复核），“未实现/未启动”为当时状态。
- 用户口径：按插件/可选组件讨论——默认不安装、不运行；需要时安装并开启，遇到验证临时启动，完成/超时/取消立即关闭，可卸载。
- 已落地：
  - `xy-reader-platform::browser::assist`：组件状态/安装（本地文件 ≤50 MiB 原子复制）/卸载、`SidecarBrowserSolver`（stdin/stdout JSON、http(s) 校验、超时 30s 上限+10s、取消 kill、stdout 2 MiB 上限）、`webview2_runtime_available`（Windows 检查常见目录，非 Windows false）。
  - 测试 `cargo test -p xy-reader-platform --offline browser::assist`：3/3 通过（生命周期/大小校验、mock sidecar 解析与取消、缺失组件与 file:// 拒绝）。
  - `NetworkSettings.browser_assist_enabled` 默认 false；`set_browser_assist` 持久化；维护页网络卡片新增开关/状态/安装/卸载与中文提示；`XY-ARCH-013` 协议契约。
  - 门禁：`ui_gate` 0/0（app.slint=759）、`engine_gate` 0/0、桌面 `cargo check --offline --tests` 通过（仅既有 fonts_live_tests unused 警告）、模型 network_settings 3/3、商店 network_settings_roundtrip 1/1。
- 未完成（待后续/Windows 真机）：
  - Windows WebView2 sidecar 可执行文件本体（尚未新增 WebView2 crate/未写 COM/WebView2 实现）；
  - 网络层遇到 Challenge 后调用 solver → Cookie 合并 → 重放一次并限制次数 的自动回注；
  - Windows 真机安装/开启/临时启动/内存 CPU 占用/退出回收/运行时缺失提示与截图证据；
  - CHAIN-05 尚未启动。
