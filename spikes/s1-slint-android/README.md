# S1 · Slint Android 真机原型

用于 Phase 0 的 S1 验证（Slint 在 Android 真机上的页图展示、翻页手势、输入法、生命周期、返回手势）。

## 结构

- `ui/app.slint`：4 个页签——书架占位 / 阅读页（1080×2400 测试页图）/ 搜索（输入法）/ 测试结果汇总
- `src/lib.rs`：Slint Android 入口（`android_main` + `init_with_event_listener`）、翻页切图、统计、页码持久化、生命周期计数
- `assets/pages/page1..4.jpg`：1080×2400 测试页图（同时作为 APK assets 打入）
- `scripts/s1_metrics.sh`：可选 adb 自动采集（冷启动、PSS、gfxinfo framestats、logcat）
- `TEST-CHECKLIST.md`：红米 K40 真机测试步骤
- `dist/星阅S1.apk`：可直接安装的 release 测试包（arm64-v8a，Android 8.0+，targetSdk 35，debug 签名，9.3MB）

## 构建环境

- Android SDK：platform 35/36、build-tools 35/36、platform-tools（本机路径 `/home/user/android-build/sdk`）
- Android NDK：r30（Slint 1.19 预编译 Skia 要求 NDK r30+）
- JDK 17
- Rust：`aarch64-linux-android` target，`cargo-apk2 1.6.0`
- Slint `=1.19.1`（feature `backend-android-activity-06`，Skia 渲染）

```bash
export JAVA_HOME=/home/user/android-build/jdk/jdk-17.0.12+7
export ANDROID_HOME=/home/user/android-build/sdk
export ANDROID_NDK_ROOT=/home/user/android-build/sdk/ndk/android-ndk-r30
export CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
cargo apk2 build --target aarch64-linux-android --lib --release
# 产物：target/release/apk/xingyue_s1.apk（约 9.3MB）
```

说明：
- 仅打 `arm64-v8a`；红米 K40（骁龙 870）匹配。
- Slint 1.19 在 Android 侧通过内嵌 DEX 的 Java helper 接入系统输入法，因此 NativeActivity 声明 `has_code=false` 也能弹出软键盘。
- `min_sdk_version=26`，`target_sdk_version=35`；Activity 配置变更由系统自行处理（不重建 Activity）。
- 翻页统计中的 P50/P95 是“回调→切图请求”耗时，不含 GPU/上屏；真实帧耗时用 `dumpsys gfxinfo` 或录屏核对。

## 当前状态

- 原型与 release APK 已构建完成，**尚未在真机运行**；等待红米 K40 回传 `TEST-CHECKLIST.md` 结果后写 `docs/plan/spike-reports/S1.md`。