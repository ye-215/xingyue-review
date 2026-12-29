# XY-IMPL-065：Wave 5D Windows WebView2 Sidecar 本体 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-065 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-023` Wave 5D；`XY-ARCH-013` §1–§4；`XY-ADR-0017` |
| 状态 | 已实现（Windows target check 通过）·待 Windows 真机复核 |

## 改动

- 新增独立 sidecar crate `apps/browser-assist`（独立 `[workspace]`，不加入根 workspace 白名单；根 `Cargo.lock` 不改）：
  - `src/protocol.rs`：stdin 输入大小/JSON/URL scheme/控制字符校验，`wait_ms` 限制在 500–30000ms；`body` 按 UTF-8 边界截断至 1,200,000 字节；Cookie 名称/值过滤 CR/LF/`;`/`=`；输出编码；2 项协议单测。
  - `src/main.rs`：stdin 读取上限保护 → `parse_input` → Windows `windows_host::solve` → stdout 输出；输入/求解/输出失败分别以退出码 2/3/4 结束；非 Windows 明确返回 `webview2_requires_windows`。
  - `src/windows_host.rs`：COM STA 初始化；1×1 隐藏 Win32 窗口；WebView2 环境使用临时用户数据目录（`%TEMP%/xingyue-browser-assist-{pid}-{nanos}`）；控制器 1×1、加固设置（关闭默认菜单/DevTools/状态栏/缩放）；导航并轮询消息泵，导航完成后用 `ExecuteScript` 提取 URL/readyState/outerHTML，用 `CookieManager.GetCookies` 提取 Cookie；命中挑战标记时坚持等待到 `wait_ms` 截止，否则页面稳定 1.2s 后可提前返回；结束关闭控制器、销毁窗口、重试清理临时目录。
  - `Cargo.toml`：`serde`/`serde_json` 全平台；`webview2-com = 0.39`、`windows = 0.62` 仅 Windows target。
- 平台组件安装加固（`xy-reader-platform/src/browser/assist.rs`）：
  - 安装 exe 时同步复制同目录 `WebView2Loader.dll`（≤16 MiB，缺失/非法大小明确错误）；Windows 上组件状态要求 exe + loader 同时存在；卸载仍删除整个组件目录。
  - 维护页安装提示同步为“browser-assist.exe，同目录需含 WebView2Loader.dll”；测试补充 loader 一并安装断言（browser 测试 7/7）。
- 文档：新增 `XY-ADR-0017` 并更新 ADR 索引 v1.7；更新 `XY-ARCH-013`、`XY-PLAN-023`、本记录、证据与总索引/README。

## 组件打包说明（Windows）

1. 在 Windows 上构建 sidecar：`cd apps/browser-assist && cargo build --release --target x86_64-pc-windows-msvc`。
2. 从 `webview2-com-sys` 构建输出（`target/x86_64-pc-windows-msvc/release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll`）取出 `WebView2Loader.dll`，与 `browser-assist.exe` 放入同一目录作为组件包；维护页选择 `browser-assist.exe` 即可连同 loader 安装。
3. 组件默认不安装、不启动；不自动下载。

## 验证

- `apps/browser-assist`：`cargo fmt --check` 通过；`cargo test --offline` 2/2 通过（协议校验/截断/Cookie 清洗）；`cargo check --target x86_64-pc-windows-gnu --offline` 通过（0 error / 0 warning）。
- 根 workspace：`cargo fmt --all --check` 通过；`xy-reader-platform` browser 测试 7/7 通过；`engine_gate` 0/0（members=15、target_crates=11/11、shells=`apps/reader-desktop`/`apps/xy-doctor`）；`ui_gate` 0/0（`app.slint=759`）。
- 桌面壳：`apps/reader-desktop` `cargo fmt --check`、`cargo check --offline --tests` 通过（仅既有 dead_code 警告）。
- 证据：`docs/test/evidence/remaining-chains-20261229/wave5d_sidecar.md`。

## 未完成（不得宣称）

- 未在 Windows 真机构建/链接 Release exe（当前环境为 Linux，仅 `cargo check --target x86_64-pc-windows-gnu`，未产出可运行 exe，未做 Windows 链接）。
- 未在 Windows 真机验证：组件安装、开关开启、真实 WebView2 页面加载、挑战通过/Cookie 回注、超时/取消退出、缺少 WebView2 Runtime 提示、内存/CPU 占用与进程回收。
- 未产出带签名/哈希校验的官方组件包/分发入口；远程安装仍不启用。
- CHAIN-05 未启动（当时状态；后续已由 `XY-IMPL-066` 实现并接入阅读页，见 `XY-ADR-0018` 的首期仅 PNG/限额口径）。
