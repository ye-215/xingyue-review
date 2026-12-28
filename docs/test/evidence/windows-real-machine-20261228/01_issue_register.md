# 01 Windows 真机测试问题登记（2026-12-28）

- 测试产物：`xingyue-reader-desktop.exe`（GitHub Actions `windows-build` run `52286873860`，提交 `ebf523d`，SHA-256 `7c28bf2c...405766`）
- 测试环境：Windows 真机，用户本地路径 `D:\下载\xingyue-reader-desktop.exe\xingyue-reader-desktop.exe`
- 记录方式：先登记问题、根因与解决方案，待用户确认后统一修复；本轮不修改业务代码。

## WIN-001（P1，体验/打包配置）：Windows release 启动时出现黑色控制台窗口

**现象**

双击运行 `xingyue-reader-desktop.exe` 后，系统弹出黑色控制台窗口，标题栏显示 exe 完整路径 `D:\下载\xingyue-reader-desktop.exe\xingyue-reader-desktop.exe`，窗口内容全黑；见证据截图 `win001_console_window.png`。

**根因**

- `apps/reader-desktop/src/main.rs` 未声明 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`。
- Rust 在 Windows 默认按 console subsystem 链接，release 版同样分配控制台窗口，并由 Windows 将控制台标题设为可执行文件路径。
- 该问题属于桌面壳入口/链接子系统配置缺失，不是下载路径、解压目录或 UI 渲染问题；目录名以 `.exe` 结尾只是标题栏显示容易混淆。

**影响**

- release 用户启动即出现多余控制台窗口，主界面可能被其遮挡或需手动切到后台，影响首屏体验与验收判断。
- 不影响程序逻辑与数据读写；但若存在启动日志，控制台窗口会成为发布版默认输出面。

**修复方案**

1. 在 `apps/reader-desktop/src/main.rs` 文件顶部（模块注释之后、`use` 之前）增加：
   ```rust
   #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
   ```
2. 保持 debug 构建保留控制台，便于开发期查看日志与 panic；仅 release（`debug_assertions` 关闭）切换为 Windows GUI 子系统。
3. 重新触发 GitHub Actions `windows-build`，发布新的 `xingyue-reader-desktop.exe` 与 `SHA256.txt`；Windows 真机复验启动不再出现控制台窗口，且主窗口正常显示、可操作。
4. 验证口径：启动后任务栏/窗口列表仅出现星阅主窗口，无 `xingyue-reader-desktop.exe` 控制台窗口；不改变 UI 布局、交互、schema、依赖与 `Cargo.lock`。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型。
- 仅改桌面壳入口属性与构建产物验证，不改业务逻辑/UI 组件/schema；不新增依赖、不改 `Cargo.lock`。
- 修复后仍需重新下载 Windows 构建产物并做真机启动验收；本次只登记，不宣称已修复。

**状态**：已登记·待统一修复（2026-12-28）。