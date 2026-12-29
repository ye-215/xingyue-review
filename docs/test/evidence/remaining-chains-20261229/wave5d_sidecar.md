# Wave 5D Windows WebView2 sidecar 本体验证（2026-12-29）

- 范围：新增独立 workspace crate `apps/browser-assist`（协议 + Windows WebView2 隐藏宿主 + exe 主入口）；平台组件安装同步复制 `WebView2Loader.dll` 并在 Windows 状态中要求两者齐全；维护页安装提示同步。
- 已执行（Linux 环境，2026-12-29）：
  - `cd apps/browser-assist && cargo fmt --check`：通过。
  - `cd apps/browser-assist && cargo test --offline`：2 passed / 0 failed（输入校验与 `wait_ms` clamp；body UTF-8 截断、Cookie 过滤、JSON round-trip）。
  - `cd apps/browser-assist && cargo check --target x86_64-pc-windows-gnu --offline`：通过（0 error / 0 warning；仅编译检查，未链接 exe）。
  - `cargo fmt --all --check`：通过；`cargo test -p xy-reader-platform --offline browser::`：7 passed / 0 failed。
  - `cd apps/reader-desktop && cargo fmt --check && cargo check --offline --tests`：通过（仅既有 dead_code 警告）。
  - `python3 tools/engine_gate.py`：errors=0 warnings=0（v1.6 members=15 target_crates=11/11 shells=`apps/reader-desktop`/`apps/xy-doctor`）。
  - `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`）。
  - `git diff --check`：通过。
- 未执行 / 待真机复核：
  - Windows 真机 Release 构建与链接、产出 `browser-assist.exe` 并验证 `WebView2Loader.dll` 同目录加载；
  - 维护页安装组件（exe + 同目录 DLL 一并复制）、开关开启、真实 WebView2 加载挑战页、Cookie 提取与网络自动回注重放成功；
  - 超时/取消 kill 回收、缺少 WebView2 Runtime 提示、临时目录清理、进程退出后无残留、内存/CPU 观测；
  - 官方签名/哈希组件包与远程分发未启用。
