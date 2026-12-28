# S-WV-01：WebView/JS 挑战求解能力 Spike 与门槛评估

| 项目 | 内容 |
|---|---|
| 编号 | S-WV-01 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-023` §6.4.5；`XY-ARCH-009` 浏览器挑战回注（L2）；`XY-ADR-XXXX` 待立 |
| 状态 | 首轮评估完成（未实现、未改 `Cargo.lock`） |

## 结论

**Wave 5D 暂不实施**；维持 `xy-reader-platform::browser` 的 `UnsupportedBrowserSolver`/`degraded_browser_solver()` 显式 `Unsupported`/`Cancelled` 降级，不伪装通过验证。

## 依据与风险

- 1.0 平台矩阵明确“不引入 WebView 依赖、不实现 L2 回注”；启用需新增 Windows WebView2（如 `webview2-com`/`wry`）等平台依赖并改变安装体积、运行线程模型与安全边界，必须独立 ADR 与用户批准。
- 需真实语料统计触发挑战的站点比例与挑战类型（JS 计算/cookie 挑战、跨域跳转、滑块/人机验证），当前无固定语料证明投入产出比。
- 实现需覆盖：受控临时浏览器配置、仅加载目标挑战页、禁下载/弹窗/持久 Cookie、超时/取消、提取 Cookie 回注、凭据脱敏、进程/内存上限、失败中文提示、不存在绕过验证码/伪造成功；安全与合规审查成本高。
- Android 端 WebView 与桌面差异大，不能以 Windows 首版证明跨平台能力。

## 后续门槛

1. 用户批准依赖与 ADR；2. 语料/证据门槛达标；3. 仅 Windows 先行受控 Spike（mock/受控页面），完成后更新 `XY-ARCH-009`、`XY-COMPAT-001`、`api-list.json` 与真机验收。未获批前保持明确 Unsupported，不阻塞 Wave 1–4。
