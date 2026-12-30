# XY-ARCH-012：平台文件端口与 Android SAF 契约 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-012 |
| 日期 | 2026-12-29 |
| 状态 | 现行设计；承接 `XY-PLAN-023` Wave 3（`CHAIN-03`） |
| 上位依据 | `XY-ARCH-005`、`XY-ARCH-009`、`XY-ARCH-011`、`XY-SPEC-003` |

## 1. 端口与错误模型（`xy-reader-platform::files`）

| 符号 | 说明 |
|---|---|
| `FileDialogFilter { name, extensions }` | 扩展名过滤（小写、无点；空扩展名表示任意） |
| `FileDialogOptions { title, filters, allow_multiple, start_dir }` | 对话框公共选项，调用方不得拼平台路径 |
| `FileToolError::{Cancelled, Unsupported(String), NotFound, NotAFile, TooLarge{limit}, InvalidEncoding, Io{message,..}}` | 统一错误；文案为安全中文，不泄露内部路径/平台命令输出 |
| `pick_files / pick_single_file / pick_save_path / pick_directory` | 原生对话框；取消返回 `Cancelled`；不可用平台返回 `Unsupported` |
| `read_binary_limited(path, limit)` | 仅普通文件，超限 `TooLarge`，目录 `NotAFile`，缺失 `NotFound` |
| `write_atomic(path, bytes)` | 同目录临时文件+flush+rename 替换，失败清理临时文件；父目录缺失 `NotFound` |
| 兼容入口 | `pick_text_file / read_text_limited / decode_text / MAX_TEXT_FILE_BYTES`（≤10 MiB，UTF-8/BOM、UTF-16 LE/BE BOM） |

## 2. 桌面适配
- Windows：PowerShell STA 调用 WinForms 对话框，`-STA` 多选/打开/保存/目录；仅返回路径，读取仍走受限 IO。**2026-12-30（WIN-011）补充**：所有 PowerShell 文件/目录/字体选择子进程必须经 `xy-reader-platform` 统一辅助以 `CREATE_NO_WINDOW`（`0x0800_0000`，`CommandExt::creation_flags`）启动，防止 Windows GUI 壳弹出控制台窗口；对话框参数、UTF-8 输出与取消/错误语义不变。
- macOS：`osascript` 调用原生选择面板。
- Linux：`zenity`；不可用时返回 `Unsupported`。
- 拖拽：本轮不实现，见 `S-DnD-07`；UI 仅注记“拖拽文件暂未支持”。
- JSON 书源导入使用 `read_text_limited`；通用二进制/目录/保存对话框为后续导出/诊断/备份/本地书籍导入预留端口，调用方须走同一错误模型。

## 3. Android SAF 契约（待 Android 壳接入）
- 端口不变；Android 壳以 `ACTION_OPEN_DOCUMENT`/`ACTION_OPEN_DOCUMENT_TREE`/`ACTION_CREATE_DOCUMENT` 实现，替代路径式对话框；使用 `ContentResolver` 流式读取并强制字节上限（不可信任 `OpenableColumns.SIZE`）。
- 多选：`EXTRA_ALLOW_MULTIPLE` 逐 URI 返回，取消任何权限/读取失败均映射统一错误；不把 `content://` 当文件路径传入 `std::fs`。
- 权限：使用 persistent URI permission（`takePersistableUriPermission`）仅在需要跨会话访问目录时；不申请全盘存储权限。
- 当前 Linux 云主机/桌面实现遇到 Android 入口返回 `Unsupported("Android 文件选择器（SAF）尚未接入...")`；Android 壳与真机验证为独立任务（`XY-PLAN-010`）。
