# ADR-0017：Windows WebView2 可选验证组件独立 sidecar 与依赖边界

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0017 |
| 日期 | 2026-12-29 |
| 状态 | 已接受（用户 2026-12-29 批准可选组件方案并确认“先完成这个”） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-ARCH-013`、`XY-PLAN-023` Wave 5D、`XY-IMPL-063`/`064`/`065`、`XY-IMPL-064`、`S-WV-01` |
| 参考实现 | `apps/browser-assist`（本仓独立 sidecar crate）、Microsoft WebView2 SDK / `webview2-com` 0.39 |

## 背景

`XY-PLAN-023` Wave 5D 的可选浏览器验证组件已完成默认关闭开关、组件安装/卸载、sidecar JSON 协议与挑战自动回注联网，但缺少真正的 Windows WebView2 可执行文件本体：没有它，开关开启也无法加载挑战页或提取 Cookie。约束同时要求：普通书源链路不依赖 WebView2；主程序不把 WebView2 依赖带入共享平台 crate；组件平时不安装、不运行，需要时临时启动、用完立即退出；真实失败不伪造成功。

## 决策

1. **独立 sidecar workspace**：新建 `apps/browser-assist` 作为独立 `[workspace]` crate（不加入根 workspace 成员白名单），只产出 `browser-assist.exe`；不随主程序默认分发/安装，由平台组件管理按用户选择的本地文件安装到应用私有目录。平台 crate `xy-reader-platform` 与主程序保持跨平台、不引入 WebView2 依赖。
2. **依赖隔离**：`serde`/`serde_json` 用于 stdin/stdout JSON 协议；WebView2 依赖仅在 Windows target 生效：`webview2-com = 0.39` 与 `windows = 0.62`（Foundation/Gdi/Com/LibraryLoader/Threading/WindowsAndMessaging）。根 `Cargo.lock` 不改，独立 `apps/browser-assist/Cargo.lock` 入库。
3. **单次会话与隐藏宿主**：每次调用由父进程临时启动 sidecar；Windows 侧在 COM STA 下创建 1×1 隐藏 Win32 窗口与 WebView2 环境，使用 `%TEMP%` 下本次随机用户数据目录（运行后尽力清理并重试），禁用默认上下文菜单/DevTools/状态栏/缩放，不写日志/诊断/备份。
4. **导航等待与提取口径**：输入仅接受 `http://`/`https://`，`wait_ms` 限制 500–30000ms；轮询消息泵并在导航完成后提取 `location.href`、`document.readyState`、`document.documentElement.outerHTML`（≤1,200,000 字节，按 UTF-8 边界截断）与 `CookieManager.GetCookies`；命中常见挑战标记（如 `Just a moment`、`cf-challenge`、`captcha`）时坚持等到 `wait_ms` 截止，避免页面尚未跳转就提前返回；不绕过验证码、不伪造成功，失败由非零退出码/空输出/非法 JSON 交父进程映射。
5. **组件包与加载器**：Windows 组件包由 `browser-assist.exe` 与同目录 `WebView2Loader.dll` 组成（后者由 `webview2-com-sys` 构建产物提供）。平台 `install_component` 在复制 exe 时同步复制同目录加载器（≤16 MiB）；Windows 上组件状态要求两者同时存在，缺失时拒绝安装并提示组件包不完整；卸载删除整个应用私有组件目录。组件来源仍只允许用户本地选择，不自动下载执行；远程分发/签名/哈希校验留待后续。
6. **失败与清理**：缺少 WebView2 Runtime、创建环境/控制器失败、JSON 非法等均明确失败；父进程超时/取消 kill 并等待回收；输出上限与 Cookie 清洗沿用 `XY-ARCH-013` 契约。

## 后果

- 正面：主程序零 WebView2 依赖、默认零常驻；组件可独立构建/升级/卸载；挑战求解链路从“只有协议与调度”补齐为可执行实体；依赖边界与打包要求有明确记录。
- 负面 / 成本：Windows 组件需分发两个文件（exe + `WebView2Loader.dll`），安装入口选 exe 时依赖同目录 DLL；Windows 真机/Release 链接与运行时内存 CPU、退出回收、真实挑战通过仍需真机复核；尚未提供官方组件包/签名/哈希校验。
- 后续：Windows 真机复核（安装、开关、真实挑战、超时/取消、缺 Runtime 提示、内存/CPU、退出回收）；CHAIN-05 仍按 `XY-PLAN-024` 独立阶段推进。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-29 | 新建并接受：确定 WebView2 可选验证组件使用独立 sidecar workspace、Windows 目标依赖隔离、隐藏单次会话与双文件组件包契约 |
