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

## WIN-002（P1，UI 图标/跨平台字体）：阅读页多处图标显示为方框（缺字）

**现象**

Windows 真机打开阅读页并展开顶栏/阅读菜单后，顶栏右上角三点菜单、底栏「搜索 / 目录 / 设置」、阅读菜单内各操作图标均显示为方框（tofu），仅普通文字与部分基础符号（如 `←`、`×`）正常；见 `win002_003_reader_icons_back.png`。

**根因**

- 当前图标以 Unicode 符号文本绘制，而非矢量图形：`ReaderPage.slint` 中顶栏更多 `⋮`、底栏 `ReaderDockButton` 的 `⌕` / `☰` / `⚙`、阅读菜单的 `⇄ / ↻ / ✦ / ⇩ / ★ / ☆ / ¶ / ≡`，以及章节/书源箭头 `↗ / ⌄`、换源页 `⋮ / ⚙ / ☰ / ⚲` 等同族符号均直接写在 `Text { text: "..." }`。
- 这些图标 `Text` 使用 `Theme.font-ui`（`Noto Sans CJK SC`）且未指定符号回退字体；该字体不含上述多数 Unicode 符号字形，Windows 渲染时未完成逐字符回退，显示为缺字方框。截图仅 `←`、`×` 等字体覆盖符号正常，进一步印证是字形缺失而非布局遮挡。
- 属于图标实现/字体回退问题，不是图标逻辑未接线；相关按钮仍可点击。

**修复方案**

1. 新增共享 `PaperIcon` 矢量图标组件（Slint `Path` + SVG path 命令，几何形状对齐最新整合原型内联 SVG），按语义枚举绘制：more(⋮)、search、toc/list、settings、switch、refresh、purify、cache、bookmark/star、reparse、log、chevron-down、external-link 等。
2. 全面替换阅读页及阅读菜单/换源页/搜索框等处的 Unicode 图标 `Text`，避免依赖系统字体覆盖符号；按钮尺寸、命中区域（`TouchArea`）、激活态/禁用态配色保持不变。
3. 不新增第三方依赖、不改 `Cargo.lock`；不改 UI 信息层级与最新原型布局；替换后保持 `app.slint`/页面行数门禁不抬高。
4. Windows 真机复验：顶栏三点、底栏搜索/目录/设置、阅读菜单全部项、搜索/目录/设置/换源/缓存/日志浮层均不再出现方框；同步检查窄屏与 1280×800 布局无挤压。

**约束与边界**

- 遵守 `XY-DESIGN-004/006` 纸墨 token、`XY-PLAN-016/017/021` 与最新整合原型；仅替换图标承载方式，不改变功能/路由/后端。
- schema v11、无新依赖、不改 `Cargo.lock`、不重写历史。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-003（P1，交互/返回语义）：阅读页顶栏左上返回按钮点击后无法直接返回书架

**现象**

在阅读页点击左上角「←」按钮，不能直接回到书架；实际只收起/隐藏阅读顶栏，或提示“再按一次返回书架”，需要多次点击才能退出。用户期望顶栏返回按钮一次点击回到书架。

**根因**

- `ReaderPage.slint` 顶栏返回按钮 `back-hit := TouchArea { clicked => { root.reader-back(); } }` 与系统/Esc 返回共用同一个 `reader-back()` 回调。
- `apps/reader-desktop/src/bindings/reader.rs::reader_back` 实现了“统一覆盖浮层 → 清选区 → 阅读 chrome → 2.5 秒内二次确认返回书架”的多段语义：chrome 展开时首次点击只隐藏 chrome，再次点击只写入 `reader_exit_armed_until` 并弹“再按一次返回书架”，第三次才调用 `reader_back_to_shelf`。
- 顶栏可见返回箭头应与系统返回区分：用户显式点箭头即应退出阅读页回书架，多段确认只保留给系统返回/Esc，避免误退。

**修复方案**

1. 在 `ReaderPage.slint` 新增独立回调 `reader-exit-to-shelf()`，顶栏「←」按钮改为触发该回调；`ReaderUi` 与 desktop Binder 同步接线到新的 `reader_exit_to_shelf`。
2. Binder 中该回调直接复用 `reader_back_to_shelf(state, window)`（统一结束阅读会话、保存/刷新书架、清理 toast 与浮层、重置路由到书架）；保留 `reader_back()` 给系统返回/Esc 的既有“覆盖层→选区→chrome→二次确认”语义，不破坏 Android/桌面返回键行为。
3. 补验证：点击顶栏返回后当前路由为书架、阅读会话结束、书架刷新且无残留浮层；系统返回/Esc 的二次确认行为保持既有测试口径；不改 schema、依赖与后端布局。
4. Windows 真机复验：阅读页顶栏可见时单击「←」立即回到书架，重复打开阅读再返回一致。

**约束与边界**

- 遵守 `XY-ARCH-007/008`、`XY-DESIGN-006`、`XY-PLAN-016/017/021` 与最新整合原型；仅拆分顶层返回入口语义，不改章节保存/续读数据口径。
- schema v11、无新依赖、不改 `Cargo.lock`。

**状态**：已登记·待统一修复（2026-12-28）。