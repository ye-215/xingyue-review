# 星阅 Windows 桌面端（W1 / W2）

同一套 Rust 核心 + Slint MD3 UI 编译的原生桌面程序，**不依赖 WebView2**。视觉保留星阅蓝灰暖纸，布局和信息架构参考 `hadc188/reader`（Legado 桌面移植）。

## 已完成

- **桌面入口**：`cargo run --bin xingyue`，原生窗口 1280×800、最小 960×640；数据目录优先级 `XINGYUE_DATA_DIR` → `%APPDATA%\XingYue` → `$XDG_DATA_HOME/xingyue`。
- **宽屏壳**：顶部品牌 + 居中搜索胶囊 + 常用入口；底部 520×64 悬浮胶囊导航；书架 1040 宽内容列；发现与「我的」居中列；搜索页 920 宽居中列。
- **订阅双栏工作台**：左侧 336 宽订阅源管理与分组筛选；右侧文章列表/正文阅读，正文 780 宽居中，支持收藏/全部已读。
- **书源管理双栏**：左侧 360 宽筛选列表；右侧概览/规则/测试详情（820 宽居中）；导入等弹层改为桌面居中模态卡片。
- **桌面阅读**：整窗纸张背景、1120×760 版心；`←/→/Space/Backspace` 翻页、`Esc` 退出浮层、`F11` 屏蔽。
- **细节修复**：修正 8 位色值透明度顺序（遮罩与阴影正确生效）；书源开关不再误触发行点击；空态按钮居中；切换详情不再挤压左侧工具栏。

## 截图（Linux 桌面实跑，1280×800）

`docs/design/windows-preview/` 下 01–07 为真实窗口截图。

## 在 Windows 上构建

要求：Rust stable（含 `x86_64-pc-windows-msvc` 目标）、Visual Studio Build Tools（C++ 链接器）。

```powershell
cd apps/android
cargo build --release --bin xingyue
# 产物：target/release/xingyue.exe
```

或直接运行：

```powershell
powershell -ExecutionPolicy Bypass -File apps/android/scripts/build-windows.ps1
```

脚本会以较低并发构建 release，生成 `dist/starread-windows-x64/`（`xingyue.exe` + 使用说明）并打包为 `dist/星阅Windows-v<版本>-x64.zip`。首次启动会在 `%APPDATA%\XingYue` 创建数据库，可把 `xingyue.exe` 与 `xingyue-data` 放在同一目录实现便携数据。

## 说明

- 当前云主机为 Linux，已完成桌面端真实窗口实跑与界面验证；Windows 可执行文件尚未在本机产出，需要在 Win10/11 真机或 Windows CI 按上述命令构建后验收。
- W3 平台能力（系统托盘、文件选择器、自动更新等）尚未开始。
