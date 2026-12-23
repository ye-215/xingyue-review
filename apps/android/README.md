# 星阅 Android 壳（Alpha.3 / T22.1）

基于 `spikes/s1-slint-android` 升级的独立应用工程（独立 `[workspace]`，不进入根 workspace、不参与根 `cargo test`）；包名 `com.xingyue.reader`，应用名「星阅」，`minSdk 26 / targetSdk 35`，arm64 release + debug 签名。

> **当前版本 `0.1.0-alpha.3`（T22.1）**：底栏仍为现行 v0.7 顺序 **书架 / 发现 / 订阅 / 设置 / 首页**（首页可隐藏）；MD3 新壳（推荐 书架/发现/订阅/首页/我的）见 `docs/design/XY-DESIGN-003_MD3重设计_全界面规范_v0.4.md`（5 主 + 19 二级 + 4 三级 = 28 全屏；书架无续读卡/FAB/管理入口、分组下划线 Tabs，「我的」按 MD3 重做），待确认后由 `XY-PLAN-005 v1.2` T26/T35 迁移。当前真机清单 `PHASE1B-T22-DEVICE-CHECKLIST.md`，最新 APK `dist/星阅Alpha-v0.1.0-alpha.3-arm64.apk`。

## 1. 当前页面与能力（Alpha.3）

| 页面 | 当前能力 | 数据/核心 | 后续任务 |
|---|---|---|---|
| 书架 | 列出 SQLite `books`（书名/来源/章数/阅读进度）；首次启动生成并登记示例书《星阅示例书》（3 章 TXT）；点击进入独立全屏阅读页并恢复进度；`刷新书架` | `xy-storage` + `xy-local` | T27 书架 v2（继续阅读卡/分组/列表网格/布局菜单/选择模式） |
| 阅读（独立全屏，不占页签） | 真实 `xy-reader::ReadingService`：`open_resumed` 恢复；`xy-render` 1080×2400 RGBA8 页图全屏显示；上一页/下一页/上一章/下一章；500ms 定时 tick，切章/切后台/返回书架 flush；返回键首次拦截、2.5s 内再按回书架；末页 100% | `xy-reader` / `xy-text` / `xy-render` | T29 阅读 chrome 与设置（目录/书签/书内搜索/三主题/Aa 面板） |
| 发现（占位） | 显示空态「当前没有发现源！」 | — | T30 来源手风琴/分类 Chip/8 项筛选/分类书单 |
| 订阅（占位） | 显示空态「还没有订阅源」 | — | T32–T33 RSS/Atom 存储、订阅页与文章阅读 |
| 设置（临时承载） | 版本/数据信息；显示首页开关（`ui_show_home` 持久化，关闭后底栏 4 项并回退书架）；阅读主题三选（纸张/护眼/深色，选中态）；**书源管理二级页**（列表/状态标签/启停/删除/导出/粘贴 JSON 导入）；搜索测试（`SearchField` + IME JNI 0/120/280ms 重试 + 后台 `search_batch` + 200ms 轮询） | `xy-storage` / `xy-source` / `xy-js` / `xy-net` | T26 改为「我的」（Web 服务卡 + 规则/设置/其它）；T28 搜索/详情独立页；T31 书源管理 v2；T35 二级/三级设置页 |
| 首页（可隐藏） | 统计卡 0 分钟/0 天占位 +「未选择任何书源集」空态 | `NavState::show_home` | T34 阅读统计与最近阅读；T35 显示首页开关迁「我的 → 设置 → 外观」 |

**书源管理二级页（T22.1 新增）**

- 全屏页，标题固定，顶栏返回；摘要「共 N 条 · 启用 M 条」。
- 空态 + 粘贴 JSON 导入（数组或 `{"bookSource":[...]}`）；「填入示例」可生成占位示例源。
- 列表项：名称（单行省略）、分组/URL、状态标签（已启用/已停用、无搜索规则/无发现规则/占位源等）、启用开关、删除；支持导出 JSON 到文本框。
- 返回手势先关闭二级页回设置；阅读页返回规则沿用 S1。

**已知待清理（列入计划）**：当前界面仍残留「T24/T25/T26/T27 接入…」等开发任务号文案，T26 统一改为用户可读的功能文案；发现/订阅/首页占位、在线书源闭环尚未接通（T25/T30/T32–T34）。

## 2. 复用 S1 的关键修复

- **安全区**：`safe-area-insets.top/bottom` 避让状态栏与手势条；底栏含 `safe-bottom` padding；系统栏颜色由 `apply_system_bars` 同步（阅读页跟随当前主题）。
- **输入法**：`SearchField` / `JsonField` 为自绘 `TextInput`（修复 std-widgets 白底）；`search-focus` 触发 Android JNI `InputMethodManager.showSoftInput` 0/120/280ms 重试；`window_soft_input_mode="adjustResize"`。
- **返回手势**：`FocusScope` 拦截 `Key.Back`，纯逻辑 `NavState`（可注入 `Instant` 单测）：
  1. 浮层/二级页打开 → 先关闭；
  2. 阅读页 → 首次拦截并底部提示（2.5s）；2.5s 内再按 → flush 并回书架；
  3. 其它页签 → 回书架；
  4. 书架 → 允许退出。
- **配色**：`Palette.color-scheme = ColorScheme.light` 避免浅底白字；暖纸 Token 在 `ui/tokens.slint`；输入框深色文字。

## 3. 结构与测试

```
apps/android/
├── Cargo.toml / Cargo.lock     # 独立 workspace；slint 1.19.1、jni 0.22.5、核心 crates path
├── build.rs                    # slint_build::compile("ui/app.slint")
├── res/                        # 自适应图标 + 各密度 mipmap
├── scripts/build-alpha.sh      # 环境检查→release 构建→apksigner/体积校验→dist/ + sha256/info
├── ui/tokens.slint             # 暖纸/MD3 Token（Slint 只读）
├── ui/app.slint                # 五页签壳 + 阅读独立全屏 + 书源管理二级页
├── ui/icons/*.png              # 10 张底栏线性图标（普通/选中）
├── src/app_core.rs             # UI 无关逻辑：书架/示例书、书源导入/启停/删除/导出、搜索装配、主题、NavState、ReaderSession
├── src/lib.rs                  # UiContext、IME JNI、系统栏 JNI、android_main、Slint 绑定
├── assets/sample_book.txt      # 示例书正文（3 章）
├── PHASE1A-T19-DEVICE-CHECKLIST.md
└── PHASE1B-T22-DEVICE-CHECKLIST.md   # Alpha.3 11 项清单
```

- `ui/app.slint` 只接收纯数据 property/回调；业务状态在 `UiContext`，不把核心 trait 对象传入 Slint。
- 搜索工作线程只持有 `Vec<BookSource>` 与关键词，经有界 `mpsc` 回 UI 线程；HTTP/JS 不阻塞 UI 线程。
- 当前页图排版/光栅在 UI 线程同步执行（K40 v2 光栅 P90 10.2ms 历史基线）；大章/预取优化后续处理。

## 4. 验证（2026-12-23 复跑）

| 项目 | 命令 | 结果 |
|---|---|---|
| 根 workspace | `cargo test --workspace` | **131 passed / 0 failed**（11 crate，不含 apps/android） |
| Android 壳主机测试 | `cd apps/android && cargo test --lib` | **14 passed / 0 failed**（`app_core` 10 + `lib.rs` 4） |
| Android 交叉构建 | `bash apps/android/scripts/build-alpha.sh` | Alpha.3 成功；`dist/星阅Alpha-v0.1.0-alpha.3-arm64.apk`，21,833,114 字节 / 20.82 MiB，sha256 `97d4aa97f0b81faca740c8e5b5c3ec5e7a598c13ac78e22e36fc481a52b6d9c7` |
| 真机 | 用户 K40 手工验收 | Alpha.1 安装/启动/图标/版本已确认；**Alpha.3 待按清单回传**（无 adb） |

主机测试覆盖：示例书注册/阅读、书架进度、书源导入与错误、书源启停/删除/导出、末页 100%、主题持久化、返回手势、显示首页与回退、设置文案、来源管理页返回、搜索前置条件等。

## 5. 构建

标准入口（仓库根）：

```bash
cd /home/user/Doubao/chats/38461405970773506
bash apps/android/scripts/build-alpha.sh
```

脚本自动设置 JDK 17 / Android SDK / NDK r30 / debug keystore 环境并执行 `cargo apk2 build --target aarch64-linux-android --lib --release`、`apksigner verify`、≤25MiB 检查，输出 `dist/星阅Alpha-v<版本>-arm64.apk` + `.sha256` + `.info.txt`。完整环境变量与手动命令见 `docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.2.md`。

- 版本号：`apps/android/Cargo.toml` 当前 `0.1.0-alpha.3`；下一里程碑版本按 `XY-PLAN-005` 递增。
- 依赖已在本地 cargo 缓存，可离线构建；拉新依赖时去掉 `CARGO_NET_OFFLINE=true`。

## 6. 已知限制（Alpha.3）

- 仅书架本地 TXT 可读；未接 Android SAF 文件选择器；在线书详情/目录/正文未接入阅读页。
- 搜索依赖用户导入的可用 Legado 书源；内置示例源为 `example.invalid` 占位，只验证导入/错误处理。
- 发现/订阅/首页为占位；替换净化/TXT 规则/字典/备份/WebDAV 尚未接入。
- 单字体（`assets/fonts/XingYueTestSans.otf`，约 11MB，OFL），未做子集化/多字体回退；APK 余量约 4.18MiB。
- 设置页/占位页仍含内部任务号文案（T24/T25/T27），计划 T26 清理。
- 未做 30 分钟 PSS 长测；Windows 桌面壳延期 Phase 2。
