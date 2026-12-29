# Wave 5D 挑战自动回注验证（2026-12-29）

> 历史证据注记（2026-12-29）：本文件记录当时验证范围；后续 `XY-IMPL-064/065/066` 已补齐挑战回注、WebView2 sidecar 本体与 CHAIN-05 阅读页内嵌图片（均待真机复核），“未实现/未启动”为当时状态。
- 范围：模型端口 + 平台 `BrowserAssistControl` + 网络 `NetClient::with_challenge_solver` + 桌面组合根注入（Native 源、订阅、词典、封面）。
- 离线测试：
  - `xy-reader-net/tests/challenge_assist.rs` 3/3：solver 返回 Cookie 后重放一次成功（hits=2、solver calls=1）；持续 403 仅重放一次保留 Challenge；Unsupported 不重放（hits=1）保留原 Challenge。
  - `xy-reader-platform` browser 测试 7/7：禁用/未安装不启动、mock sidecar 在开启时映射 `ChallengePage`。
  - 模型 `network_settings` 3/3 通过。
- 门禁：ui_gate 0/0（app.slint=759）；engine_gate 0/0；桌面 `cargo check --offline --tests` 通过；`git diff --check` 通过。
- 已知限制：桌面壳实际触发路径与会话执行未做真机联网验证；Windows WebView2 sidecar 可执行文件本体未实现，因此 Windows 上目前开启开关并在有组件文件时也只会执行外部 sidecar（尚无官方组件包）；CHAIN-05 未启动。
