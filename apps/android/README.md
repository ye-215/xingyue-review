# 星阅 Android 壳（T22.1：v0.7 新五页签、暖纸 Token 与书源管理）

基于 `spikes/s1-slint-android` 升级的独立应用工程（独立 `[workspace]`，不进入根 workspace、不参与根 `cargo test`）；包名 `com.xingyue.reader`，应用名「星阅」，`minSdk 26 / targetSdk 35`，arm64 release + debug 签名。

## 1. 页面与能力（T22 导航壳）

当前底栏 5 项（顺序固定，首页可隐藏）：**书架 / 发现 / 订阅 / 设置 / 首页**。T22 起页面能力如下（1a 旧页面保留在设置页作为 T27 前临时入口）：

| 页面 | 能力 | 数据/核心 |
|---|---|---|
| 书架 | 列出 SQLite `books`（书名/来源/章数/阅读进度）；首次启动自动生成并登记内置示例书《星阅示例书》（3 章，TXT，UTF-8，应用私有目录）；点击进入独立全屏阅读页并恢复进度 | `xy-storage` + `xy-local`（`LocalBookSource`） |
| 阅读（独立全屏，不占页签） | 真实 `xy-reader::ReadingService`：`open_resumed` 恢复；`xy-render` 1080×2400 RGBA8 页图经 `slint::Image::from_rgba8` 显示；上一页/下一页/上一章/下一章；500ms 定时 tick、切章/切后台/返回书架 flush；返回键首次拦截、2.5s 内再按回书架 | `xy-reader` / `xy-text` / `xy-render` |
| 发现（占位） | T24 接入来源手风琴/分类 Chips/状态筛选；当前显示「当前没有发现源！」空态 | 待 T24 |
| 订阅（占位） | T25 接入订阅源网格与文章链路；当前显示「还没有订阅源」 | 待 T25 |
| 首页（可隐藏） | T26 接入统计卡/最近阅读；当前为 0 分钟/0 天占位与「未选择任何书源集」空态；设置关闭首页后底栏 4 项且 home 回退书架 | 待 T26 / `NavState::show_home` |
| 设置（含临时书源/搜索） | 版本/数据目录/书架书源计数；显示首页开关（`ui_show_home` 持久化）；阅读主题三选；T27 前保留 Legado 书源 JSON 导入与多源搜索（`LineEdit` + IME JNI 0/120/280ms 重试、后台 `search_batch`、200ms 轮询） | `xy-storage` / `xy-source` / `xy-js` / `xy-net` |


> **与 UI 原型的关系（2026-12-23）**：T22 已切到 v0.7 新壳的 Token 与导航壳（`ui/tokens.slint` 暖纸/MD3 Token；底栏 书架/发现/订阅/设置/首页）；发现/订阅/首页为占位页，书源/搜索暂放设置页，T23–T28 按 `XY-PLAN-004 v1.5` §7 逐页落地。当前版本 `0.1.0-alpha.3`，真机清单 `PHASE1B-T22-DEVICE-CHECKLIST.md`。用户确认的新版 UI 以 `docs/design/ui-prototype-phase1b.html` **v0.7** 与 `XY-DESIGN-002 v0.2` 为准（底栏 书架/发现/订阅/设置/首页、首页第 5 页可隐藏、书架默认列表+继续阅读卡、发现手风琴+状态筛选、分类书单、阅读页三主题），由 Phase 1b 任务 T22–T28（XY-PLAN-004 v1.5 §7）实现。

## 2. 复用 S1 修复

- **安全区**：`safe-area-insets.top/bottom` 避让状态栏与手势条；页面高度扣减底部导航 72px；底部导航含 `safe-bottom` padding。
- **输入法**：`search-input` 的 `changed has-focus` 触发 `search-focus` 回调；Android 侧 JNI `InputMethodManager.showSoftInput` 对当前焦点 View（空则 DecorView）兜底，0/120/280ms 重试；`window_soft_input_mode="adjustResize"`。
- **返回手势**：`FocusScope` 拦截 `Key.Back`，纯逻辑 `NavState`（可注入 `Instant` 单测）：
  1. 浮层打开 → 只关浮层（`CloseOverlay`，预留）；
  2. 阅读页 → 首次拦截并底部提示（2.5s），不退出、不离开阅读页；
  3. 2.5s 内再次返回 → flush 并关闭阅读会话、回书架（`GoShelf`），不退出 App；
  4. 其它页签 → 回书架；
  5. 书架 → 不拦截，允许退出。
- **配色**：`Palette.color-scheme = ColorScheme.light` 避免浅底白字；搜索/书源输入框深色文字。
- **生命周期**：`init_with_event_listener` 监听 `Pause`（flush 阅读进度）、`Destroy`（flush + 关闭会话）；`ui.run()` 返回后再次 flush 兜底；`ReadingService::Drop` 仍有兜底。

## 3. 结构

```
apps/android/
├── Cargo.toml                  # 独立 workspace；slint 1.19.1 (backend-android-activity-06)、jni 0.22.5、核心 crates path
├── Cargo.lock                  # 本工程锁文件
├── build.rs                    # slint_build::compile("ui/app.slint")
├── res/                        # Android 图标资源（自适应图标 + 各密度 mipmap；由 assets/icons/ink-book 导出）
├── scripts/build-alpha.sh      # T20 Alpha 构建脚本（环境检查→构建→签名/体积校验→dist/归档+sha256）
├── ui/tokens.slint             # T22 暖纸/MD3 UI Token（Slint 只读）
├── ui/app.slint                # 新五页签导航壳 + 阅读独立全屏（只收纯数据 property/回调）
├── src/
│   ├── app_core.rs             # UI 无关：示例书注册、书架行、书源导入、搜索装配、主题、NavState（tab/reader_open/show_home）、ReaderSession、8 项主机测试
│   └── lib.rs                  # UiContext（Slint 绑定/线程/生命周期）、IME JNI、android_main、3 项主机测试
├── assets/sample_book.txt      # 内置示例书正文（3 章）
├── PHASE1A-T19-DEVICE-CHECKLIST.md
└── PHASE1B-T22-DEVICE-CHECKLIST.md
```

- `ui/app.slint` 仅接收 `BookItem` / `SearchItem` / 页图 / 文本等纯数据；业务状态在 `UiContext`（UI 线程 `Rc<RefCell<...>>`），不把核心 trait 对象传入 Slint。
- 搜索工作线程只持有 `Vec<BookSource>` 与关键词，结果经有界 `mpsc` 回到 UI 线程；不阻塞 UI 线程做 HTTP/JS/排版/光栅。
- 页图渲染（`xy-render`）与排版在 UI 线程同步执行（当前单页约 3.8ms Linux release；K40 v2 实测光栅 P90 10.2ms），T19 1a 最小壳未引入独立渲染线程池/跨章预取（见 SPEC-003 v1.2 §7 待定）。

## 4. 构建（Linux 开发机，离线可用）

**标准入口（T20 起）**：在仓库根执行 `bash apps/android/scripts/build-alpha.sh`。脚本自动设置下方环境、`cargo apk2 build --target aarch64-linux-android --lib --release`、`apksigner verify`、≤25MiB 检查，并输出 `dist/星阅Alpha-v<版本>-arm64.apk` + `.sha256` + `.info.txt`。版本号取自本目录 `Cargo.toml`（当前 `0.1.0-alpha.3`）。详见 `docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.1.md`。T22.1 Alpha.3：`dist/星阅Alpha-v0.1.0-alpha.3-arm64.apk`（20.82 MiB，sha256 `97d4aa97…`），新增书源管理二级页、暖纸输入控件、线性底栏图标、主题选中态、阅读页满宽与末页 100%。

手动等价环境如下（脚本不可用时）：

环境（沿用 Phase 0 S1 流水线）：

- Rust stable + `cargo-apk2`（`cargo-apk2-apk2 1.6.0`）
- `rustup target add aarch64-linux-android`
- JDK 17：`JAVA_HOME=/home/user/android-build/jdk/jdk-17.0.12+7`
- Android SDK：`ANDROID_HOME=/home/user/android-build/sdk`（build-tools / platforms / platform-tools）
- NDK r30：`ANDROID_NDK_ROOT=/home/user/android-build/sdk/ndk/android-ndk-r30`
- debug 签名：`~/.android/debug.keystore`（`CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android`）

```bash
cd apps/android
export PATH="$HOME/.cargo/bin:$PATH"
export JAVA_HOME=/home/user/android-build/jdk/jdk-17.0.12+7
export ANDROID_HOME=/home/user/android-build/sdk
export ANDROID_NDK_ROOT=/home/user/android-build/sdk/ndk/android-ndk-r30
TRIPLE=$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64
export LIBCLANG_PATH=$TRIPLE/lib
export CC_aarch64_linux_android=$TRIPLE/bin/aarch64-linux-android26-clang
export AR_aarch64_linux_android=$TRIPLE/bin/llvm-ar
export BINDGEN_EXTRA_CLANG_ARGS="--target=aarch64-linux-android26 --sysroot=$TRIPLE/sysroot -isystem $TRIPLE/lib/clang/21/include"
export CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
cargo apk2 build --target aarch64-linux-android --lib --release
```

产物：`apps/android/target/release/apk/xingyue_android.apk`，由脚本复制到仓库根 `dist/`。

- **T20 Alpha（当前）**：`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`，21,833,114 字节 / 20.82 MiB，sha256 `3346c086695bea846afc2df37dbaf8df610e41738570cb7b94c233f9159bfa0b`；versionName `0.1.0-alpha.1` / versionCode 16777472；`application: label='星阅' icon='res/mipmap-anydpi-v26/ic_launcher.xml'`；minSdk 26 / targetSdk 35；debug 签名（内测）。
- **T19 历史**：`dist/星阅T19-shell.apk`（21,484,004 字节 / 约 20.5 MiB，sha256 `def54f8884c954769a8a2bc80019c021940e8183498f40a7ab19747a9ab3a37b`）。

> 依赖拉取需去掉 `CARGO_NET_OFFLINE=true`；当前依赖已在本地 cargo 缓存，可离线构建。

## 5. 验证

已执行（Linux 主机，2026-12-23）：

| 项目 | 命令 | 结果 |
|---|---|---|
| 主机单测 | `cargo test --lib`（本工程） | **10 passed**（T20 修改版本显示文案后复跑通过；`app_core` 8 + `UiContext` 2） |
| 主机 clippy | `cargo clippy --all-targets --no-deps -- -D warnings` | 通过（0 warning） |
| Android 交叉 check | `cargo check --lib --target aarch64-linux-android`（env 同上） | 通过 |
| Android release 构建（T20） | `bash apps/android/scripts/build-alpha.sh` | 成功；`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk` 21,833,114 字节 / 20.82 MiB，sha256 `3346c086695bea846afc2df37dbaf8df610e41738570cb7b94c233f9159bfa0b`；apksigner 验证通过；清单 `label='星阅' icon='res/mipmap-anydpi-v26/ic_launcher.xml'`；T19 构建 21,484,004 字节 |
| 根 workspace 回归 | `cargo test`（根 workspace，不含本独立工程） | **129 passed**（本轮未改动核心 crates） |

真机（红米 K40）**尚未验证**：当前执行环境无 adb 且无真机连接。已生成单 APK + `PHASE1A-T19-DEVICE-CHECKLIST.md`，待用户一次安装回传截图/文字反馈；在回传前不宣称 K40 DoD 通过。

## 6. 已知限制（T19 最小壳）

- 仅支持书架中的本地 TXT（示例书）；尚未实现 Android SAF 文件选择器与在线书详情/目录/正文加入书架（搜索仅展示结果列表，不落库/不打开在线书）。
- 搜索依赖用户导入的 Legado 书源；内置示例书源为占位 URL（`example.invalid`），只用于验证导入链路，不产生真实结果。为兼容大量 HTTP 书源，manifest 开启 `uses_cleartext_traffic=true`。
- 单字体：内嵌 `assets/fonts/XingYueTestSans.otf`（约 11MB，全字库测试字体，OFL），未做字体子集化/多字体回退；APK 体积目标 ≤25MB 在 T20 复核（若超限再换子集字体或压缩策略）。
- 应用图标：T20 起已接入 `res/`（自适应图标 + 传统 mipmap），当前采用「墨底白书」`assets/icons/xingyue-icon-ink-book.png` 导出；如需换 cream-gold / night-star 可替换 `res/` 后重跑构建脚本（待用户最终确认）。
- 未包含 Phase 0 的测试/基准/本地 100MB/S5 探针页；S3 基准已由 T17 `xy-render` 与 Phase 0 验证（1080×2400 P90 ≤30ms），T19 阅读页直接复用该渲染器。
- 排版在 UI 线程同步执行；切章首次排版在示例书规模下无可感知卡顿，大章/长书需后续移至排版线程池（SPEC-003 §7 已列待定）。
- Android 返回键/IME 依赖 S1 的 Slint 行为，需 K40 实测确认；Demo 书源无真实搜索结果，核心搜索需用户提供可用书源。
