# XY-RUNBOOK-001：星阅构建、发布与故障处置手册 v0.2

| 项目 | 内容 |
|---|---|
| 编号 | XY-RUNBOOK-001 |
| 版本 | v0.2（2026-12-23 重整回填：Alpha.3/T22.1 基线） |
| 状态 | 评审中（随构建链演进更新） |
| 日期 | 2026-12-23 |
| 关联 | XY-PLAN-005 v1.0；`apps/android/scripts/build-alpha.sh`；`apps/android/README.md`；XY-OVERVIEW-001 v1.4；XY-AUDIT-001 v1.0；`NOTICE` |

## 1. 适用范围

- Android（arm64-v8a，K40 / Android 12–13）Alpha/内测 APK：构建、签名、体积检查、归档、交付、回滚。
- Windows 桌面壳延期 Phase 2，构建步骤届时再补。
- 当前只使用 **Android debug 签名**（内测）；正式签名证书与发布渠道在 1.0 前完成（Phase 2）。

## 2. 构建环境（Linux 开发机）

| 组件 | 路径/版本 | 说明 |
|---|---|---|
| Rust | stable + `cargo-apk2` 1.6.0 | `~/.cargo/bin`；`rustup target add aarch64-linux-android` |
| JDK | `/home/user/android-build/jdk/jdk-17.0.12+7` | 17 |
| Android SDK | `/home/user/android-build/sdk` | build-tools 35/36（脚本取最高版本）、platforms |
| NDK | r30：`$ANDROID_HOME/ndk/android-ndk-r30` | clang/llvm-ar 工具链 |
| 调试签名 | `~/.android/debug.keystore` | 密码 `android`；`keytool` 可重建 |
| 字体 | `assets/fonts/XingYueTestSans.otf` | 编译期内嵌（约 11MB，OFL，见 NOTICE） |

> shell 默认可能找不到 cargo：所有命令先 `export PATH="$HOME/.cargo/bin:$PATH"`。
> 依赖在本机 cargo 缓存中可离线构建；若需拉依赖，去掉 `CARGO_NET_OFFLINE`。

## 3. Android Alpha 构建（标准步骤）

```bash
cd /home/user/Doubao/chats/38461405970773506
bash apps/android/scripts/build-alpha.sh
```

脚本自动完成：设置 NDK/JDK/签名环境 → `cargo apk2 build --target aarch64-linux-android --lib --release` → 复制产物到 `dist/` → `apksigner verify` → 大小检查（≤25MiB，超出即失败）→ 生成 `.sha256` 与 `.info.txt`。

| 项 | 规则 |
|---|---|
| 版本号来源 | `apps/android/Cargo.toml` 的 `package.version`（semver；当前 `0.1.0-alpha.3`，versionCode 由 cargo-apk2 自动生成） |
| 产物 | `dist/星阅Alpha-v<版本>-arm64.apk`、同名 `.sha256`、同名 `.info.txt` |
| 应用图标 | `apps/android/res/mipmap-*`（自适应图标 `mipmap-anydpi-v26/ic_launcher.xml` + 各密度前景/传统图标）；当前采用「墨底白书」候选（`assets/icons/xingyue-icon-ink-book.png` 导出），切换图标只需替换 `res/` 并重跑脚本 |
| 清单校验 | `aapt2 dump badging` 检查 package/versionName/label/icon/launchable-activity/native-code |
| 归档 | `dist/` 内文件随提交入库；历史版本不删除，另存新文件名 |

### 3.1 手动等价命令（脚本不可用时）

```bash
cd apps/android
export PATH="$HOME/.cargo/bin:$PATH"
export JAVA_HOME=/home/user/android-build/jdk/jdk-17.0.12+7
export ANDROID_HOME=/home/user/android-build/sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/android-ndk-r30
TRIPLE=$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64
export LIBCLANG_PATH=$TRIPLE/lib
export CC_aarch64_linux_android=$TRIPLE/bin/aarch64-linux-android26-clang
export AR_aarch64_linux_android=$TRIPLE/bin/llvm-ar
export BINDGEN_EXTRA_CLANG_ARGS="--target=aarch64-linux-android26 --sysroot=$TRIPLE/sysroot -isystem $TRIPLE/lib/clang/21/include"
export CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
cargo apk2 build --target aarch64-linux-android --lib --release
$ANDROID_HOME/build-tools/35.0.0/apksigner verify --verbose --print-certs target/release/apk/xingyue_android.apk
```

## 4. 构建后验证与归档检查单

- [ ] `cd apps/android && cargo test --lib` 全部通过（当前 **14**）；`cargo clippy --all-targets --no-deps -- -D warnings` 通过。
- [ ] `cargo test --workspace`（根 workspace，不含 apps/android）全部通过（当前 **131**）。
- [ ] `apksigner verify` 输出 `Verifies`，Signer #1 为 Android Debug（alpha 允许）。
- [ ] `aapt2 dump badging`：`package: name='com.xingyue.reader'`、`versionName` 与 Cargo 版本一致、`application: label='星阅' icon='res/mipmap-anydpi-v26/ic_launcher.xml'`、`native-code: 'arm64-v8a'`。
- [ ] 体积 ≤25MiB；`.sha256` 与 `.info.txt` 已生成并入库。
- [ ] 真机验收项合并为一个 APK + 一份清单，由用户在 K40 一次回传（环境无 adb）。

### 4.1 当前已知基线（2026-12-23，Alpha.3）

| 项 | 值 |
|---|---|
| 文件 | `dist/星阅Alpha-v0.1.0-alpha.3-arm64.apk` |
| 版本 | `0.1.0-alpha.3`（versionCode 16777472） |
| 大小 | 21,833,114 字节 ≈ 20.82 MiB（体积上限 25MiB，余量约 4.18MiB） |
| sha256 | `97d4aa97f0b81faca740c8e5b5c3ec5e7a598c13ac78e22e36fc481a52b6d9c7` |
| 包/标签 | `com.xingyue.reader` / 星阅 / arm64-v8a / minSdk 26 / targetSdk 35 |
| 签名 | Android Debug（内测） |
| 清单 | `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md`（Alpha.3 11 项） |
| 历史 | alpha.1（T20）、alpha.2（T22）、alpha.3（T22.1）均保留于 `dist/` 供回滚 |

## 5. 安装与交付

1. 将 `dist/星阅Alpha-v<版本>-arm64.apk` 与对应验收清单发给用户（`present_files`）；同发 `.sha256` 供核对。
2. K40 安装：允许「安装未知来源应用」→ 打开 APK 覆盖安装；若签名不一致或解析失败，先卸载旧测试版再装（会清应用私有数据）。
3. 首次启动：进入书架，应见内置示例书《星阅示例书》，桌面/启动器见「星阅」图标。
4. 回传：按清单逐项打勾并附截图；未回传前状态只记 🟡，不宣称真机通过。

## 6. 发布与回滚

- **发布**：Alpha 仅内测，不走公开渠道；每个里程碑发布 1 个 APK + 1 份验收清单；每次发布 = 新版本号 + 新 `dist/` 文件（+ `.sha256`/`.info.txt`）+ git tag + 更新 `XY-PLAN-005` 与索引快照。
- **回滚**：保留上一版 APK；若新 Alpha 阻断，通知退回上一版安装包并记录问题；因 alpha 使用 debug 签名，覆盖安装同签名即可降级（`adb install -r -d` 或手动卸载后安装）。
- **数据**：回滚不自动清数据；若数据结构迁移不兼容，需按备份/恢复流程处理（1.0 前实现本地备份）。

## 7. 故障处置

| 症状 | 处置 |
|---|---|
| `cargo: command not found` | `export PATH="$HOME/.cargo/bin:$PATH"` |
| 文档/测试数字不一致 | 以 `XY-PLAN-005` 为任务唯一源；测试数实跑后写，不继承旧记录 |
| 找不到 NDK/clang/JDK | 检查第 2 节默认路径，或显式 export `JAVA_HOME/ANDROID_HOME/ANDROID_NDK_ROOT` |
| 资源编译失败（aapt2） | 检查 `apps/android/res/` 下的 XML 与 PNG；确认 `Cargo.toml` 的 `resources = "res"` 与 `icon = "@mipmap/ic_launcher"` |
| 签名失败/找不到 keystore | 确认 `~/.android/debug.keystore` 存在；`keytool -genkeypair -keystore ~/.android/debug.keystore -storepass android -keypass android -alias androiddebugkey -keyalg RSA -validity 10000 -dname "CN=Android Debug,O=Android,C=US"` |
| APK 超 25MiB | 检查是否新增字体/资源；字体子集化或压缩资源；脚本会直接失败并报大小 |
| 覆盖安装失败（签名冲突） | 卸载旧测试版后重装（会清私有数据） |
| 启动白屏/闪退 | 取 `adb logcat`（有 adb 时）或用户描述；检查最近资源/清单改动；回退上一版 APK |
| Slint 页面输入法不弹/返回键异常 | 对照 S1 修复与 `NavState` 规则；真机复测并记录机型/系统版本 |
| 体积/性能异常 | 记录 `aapt2 dump badging` 与 `.info.txt`；用 release 构建，确认 `strip=true`/`opt-level="s"` |
| 书源搜索无结果 | 确认已导入可用书源且启用；示例书源为占位 URL，不产生真实结果 |

## 8. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v0.1 | 初稿（T20）：Android Alpha 构建脚本/环境/清单/图标/验证/回滚/故障处置；记录 `0.1.0-alpha.1` 基线 |
| 2026-12-23 | v0.2 | 重整回填：当前基线改 Alpha.3（20.82MiB/sha256 97d4aa97…）；测试数改根 131 / Android 14；发布节奏改为里程碑单 APK+单清单；关联切到 PLAN-005 v1.0 |
