# XY-RUNBOOK-001：星阅构建、发布与故障处置手册 v0.4

| 项目 | 内容 |
|---|---|
| 编号 | XY-RUNBOOK-001 |
| 版本 | v0.4（2027-01-01 补充：Windows 真机一键测试；v0.3 为 2026-12-27 新基线桌面壳与 `xy-doctor` 说明） |
| 状态 | 评审中（随构建链演进更新） |
| 日期 | 2027-01-01 |
| 关联 | XY-PLAN-038 v1.0、XY-ENG-002 v2.2、XY-IMPL-106；XY-PLAN-005 v1.0；`apps/android/scripts/build-alpha.sh`；`apps/android/README.md`；XY-OVERVIEW-001 v2.0；`NOTICE` |

## 1. 适用范围

- Android（arm64-v8a，K40 / Android 12–13）Alpha/内测 APK：构建、签名、体积检查、归档、交付、回滚。
- Windows 桌面壳构建、`xy-doctor` 与真机一键测试见 §9、§10（第 2–7 节保留 Android Alpha 历史构建线）。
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

## 9. 新基线桌面壳与只读诊断（M5-6 补充，2026-12-27）

> 说明：第 1–7 节是旧 Android Alpha 线（`apps/android`，历史保留）；1.0 新基线的桌面入口与诊断命令按本节执行。依据 `XY-IMPL-057`、`XY-ARCH-007 v2.1 §3/§4.2`、`XY-ENG-002 v2.0`。

### 9.1 目录与包名

| 项 | 值 |
|---|---|
| 桌面壳 | `apps/reader-desktop`（M5-6 由旧切片壳改名；独立 workspace；包名/二进制名 `xingyue-reader-desktop`） |
| 只读诊断壳 | `apps/xy-doctor`（根 workspace 成员；包名/二进制名 `xy-doctor`） |
| 新基线核心 | 11 个 `xy-reader-*` crate（`model/rule/js/net/source/store/text/local/render/platform/app`） |
| 数据目录 | 优先级 `XINGYUE_DATA_DIR` > 平台指针（Windows `%APPDATA%\XingYueReader\storage.json`）> 默认目录；`XINGYUE_SLICE_DATA_DIR`/`XINGYUE_DESKTOP_DATA_DIR` 仅 debug 开发测试；数据库默认 `reader-desktop.db`，缓存目录 `cache/`，目录锁 `.xingyue.lock` |
| schema | v11（无 `0012+` 迁移；`xy-doctor` 只读不迁移） |

### 9.2 桌面壳构建与测试

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# 根 workspace（11 crate + apps/xy-doctor + spikes）
cargo fmt --all -- --check
cargo test --workspace

# 桌面壳（独立 workspace）
cd apps/reader-desktop
cargo fmt -- --check
cargo build
cargo test

# 门禁
cd ../..
python3 tools/ui_gate.py
python3 tools/engine_gate.py
python3 tools/doc_gate.py
```

当前门禁口径（2027-01-01，`XY-ENG-002 v2.0`）：`ui_gate v2.0` 以 `app.slint` 760 行、`errors=0` 通过，`warnings` 为 Slint 规模告警；`engine_gate v2.0` members=15、`errors=0`，`warnings` 为生产 Rust 规模告警；`doc_gate v1.0` 检查核心现行规范链接与规则编号。历史 M5-6 测试基线（根 403 passed、桌面 24 passed / 2 ignored、`xy-doctor` 7 passed）与当时 `ui_gate=741`/`engine_gate v1.6` 保留在对应实现记录中，不再作为当前门禁版本依据。

### 9.3 `xy-doctor` 只读诊断命令

```bash
# 构建/测试
cargo build -p xy-doctor
cargo test -p xy-doctor

# 查看帮助
cargo run -p xy-doctor -- --help

# 指定数据目录执行（未指定时同桌面壳只读解析：XINGYUE_DATA_DIR / 平台指针 / 默认目录，不建目录）
cargo run -p xy-doctor -- --data-dir /path/to/data env
cargo run -p xy-doctor -- --data-dir /path/to/data schema
cargo run -p xy-doctor -- --data-dir /path/to/data migrations
cargo run -p xy-doctor -- --data-dir /path/to/data cache
cargo run -p xy-doctor -- --data-dir /path/to/data sources
cargo run -p xy-doctor -- --data-dir /path/to/data diagnostics
# 仅显式指定 --output 才写出报告文件（拒绝写回业务数据库文件）
cargo run -p xy-doctor -- --data-dir /path/to/data --output /tmp/diag.txt diagnostics
```

| 命令 | 输出要点 | 只读约束 |
|---|---|---|
| `env` | 版本、OS/arch、数据目录/DB/cache 路径与存在性、文件/字节计数 | 不打开数据库、不创建目录 |
| `schema` | `schema_version`、期望版本、是否最新、表清单、已应用/待迁移数量 | 只读连接（`SqliteReaderStore::open_read_only`） |
| `migrations` | 已应用迁移 `0001`～`0011` 与待迁移列表 | 只读；不执行迁移 |
| `cache` | 缓存条目/字节总计、按 6 类汇总、磁盘 blob 文件/字节 | 只读；不清理、不创建缓存目录 |
| `sources` | 书源总数/启用/禁用/探索数、按类型汇总、id/name/type/分组数 | 只读；**不输出 URL 与规则正文** |
| `diagnostics` | 环境+迁移+缓存+书源+`DiagnosticSnapshot` 计数聚合 | 只读；默认仅 stdout，`--output` 才写文件 |

### 9.4 故障处置（新基线补充）

| 症状 | 处置 |
|---|---|
| 桌面壳启动前想确认 DB 状态 | `xy-doctor schema` / `migrations`（数据库不存在时只报告 uninitialized，不会建库） |
| 怀疑缓存占用异常 | `xy-doctor cache` 查看按类汇总与磁盘 blob；清理请在桌面壳内执行（doctor 只读） |
| 书源数量/类型不符 | `xy-doctor sources` 查看清单（不泄露 URL）；导入/编辑走桌面壳 |
| 需要汇总诊断 | `xy-doctor diagnostics`；仅显式 `--output` 写文件，不写业务库 |
| `engine_gate.py` 失败 | 按 G1–G10 报错定位（成员/依赖矩阵/旧边/平台判断/行数棘轮/万能文件/壳包名）；不得靠放宽门禁或删断言通过 |
| 根测试在 root 下 1 项失败 | `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 为 `chmod 0o555` 权限前提；以非 root 用户运行同一测试二进制复验，不修改测试 |

## 10. Windows 真机一键测试（XY-PLAN-038）

### 10.1 测试包与获取方式

- Windows 按需构建工作流 `.github/workflows/windows-build.yml`（`workflow_dispatch` 或 `build-win-*` / `v*` 标签触发）会构建 `xingyue-reader-desktop.exe`、`browser-assist` 与 `xy-doctor.exe`，并打包 `xingyue-windows-test-pack-<tag>.zip`；
- 测试包解压后顶层目录为 `xingyue-win-test-<版本>/`，包含：
  - `xingyue-reader-desktop.exe`、`xy-doctor.exe`、`browser-assist/{browser-assist.exe,WebView2Loader.dll}`；
  - `run-win-test.cmd`、`scripts/run-win-test.ps1`、`README.txt`；
  - `fixtures/`、`baseline/` 占位、`VERSION.txt`、`SHA256.txt`；
- 获取位置：`windows-build-latest` prerelease 资产，或 Actions artifact `xingyue-windows-test-pack-windows`（保留 14 天）；下载后可用 `SHA256.txt` 校验，脚本默认也会校验包内文件哈希。

### 10.2 运行方法

1. 将 zip 完整解压到任意本地目录（不要只把脚本单独拷出）；
2. 双击 `run-win-test.cmd`，无需管理员权限、Python 或 Node；脚本通过 Windows PowerShell 5.1+ 执行；
3. 默认参数为 `-Scenario all`：按 `startup → reader → discover-shelf → search-switch → import-source-cover → webview2 → low-memory` 顺序逐场景调用桌面内置自测入口；每个场景使用独立数据目录与独立报告子目录，失败后继续执行其余场景（`startup` 失败时后续场景标 `blocked`）；`webview2` 在 WP3 起加载本地页面夹具，Runtime 缺失时记 `skip: webview2_runtime_missing`（WP2 旧包仍为 `skip` 占位）；
4. 脚本在 `%TEMP%\xingyue-win-test-<时间戳>\` 建立隔离运行目录，并以 `--data-dir`/`XINGYUE_DATA_DIR` 指向隔离的 `data/<scenario>/`，不读写默认用户数据目录；
5. `-Scenario startup` 会短暂显示主窗口，待首帧就绪并写完自测报告后自动退出；WP3 截图采集会按页面短暂打开可见窗口采集候选图后自动关闭，均属预期行为；**窗口短暂出现后自动关闭是预期行为**；
6. 常用参数：`-Scenario startup|reader|discover-shelf|search-switch|import-source-cover|webview2|low-memory|external-smoke|external-stress|all`、`-ExternalCorpusDir <dir>`、`-DurationSeconds <N>`、`-Concurrency <N>`、`-TimeoutSeconds 120`、`-KeepData`、`-SkipHashCheck`、`-Perf`、`-Repeat 5`、`-NoScreenshots`；WP3 起 `search-switch` 使用本地 HTTP 夹具搜索/换源并采集耗时，`import-source-cover` 走本地 HTTP 封面，`-Perf` 下对应指标产出样本；`external-*` 仅在显式传入 `-ExternalCorpusDir` 时运行，不进入默认 `all`；
7. 退出码：`0` 通过（含 `skip` 场景），`1` 场景/启动失败或报告写入失败，`2` 自测参数错误；脚本以应用 `report.json` 为主、`logs/xingyue.log` 中 `[test]` 检查点为辅，二者不一致按失败处理；默认结束后清理隔离数据目录（`-KeepData` 保留）。

### 10.3 报告位置与内容

- 控制台结尾会打印 `report zip:` 与 `run dir:`；
- 报告 zip 位于 `%TEMP%\xingyue-win-test-<时间戳>\report-<版本>-<时间戳>.zip`，包含聚合 `report.json`（顶层 `scenario` 为请求场景，新增 `scenarios` 列表）、`summary.txt`、`system.txt`、`logs/xingyue.log`、`versions/VERSION.txt`、`fixture.txt`（WP3 本地夹具启用时）、`doctor/{env,schema,migrations,cache,sources,diagnostics}.txt`、`screenshots/{manifest.json,diff-list.json,candidates/}`（WP3 截图启用时），以及各场景原始 `scenarios/<scenario>/report.json` 与 `scenarios/<scenario>/logs/xingyue.log`；
- 应用自测报告字段固定为 `schema_version/run_id/app_version/commit/scenario/windows_version/arch/scale_percent/webview2_runtime/started_at/duration_ms/result/repeat/performance/steps/metrics/artifacts/manual_items`，WP3 顶层另含 `fixture_port`、`external_parameters`、`screenshots`；`commit` 由构建期注入，`scale_percent` 取主屏缩放，`windows_version` 由脚本经 `XINGYUE_TEST_WINDOWS_VERSION` 传入，`webview2_runtime` 取平台检测结果；
- 日志检查点格式固定为 `[test] scenario=<场景> step=<步骤> result=<pass|fail|skip> duration_ms=<毫秒>`，失败可带 `error=<类别>`；场景开始/结束分别写 `scenario_begin`/`scenario_end`；应用写报告前显式最多等待日志队列刷盘 1 秒；
- 脚本会把测试根目录、数据目录、测试包路径与用户目录脱敏为 `<test-root>`、`<data-dir>`、`<test-pack>` 等占位符；报告不包含书源 URL、规则正文或凭据；
- `-Perf` 时每场景 1 次预热 + N 次采样（默认 `-Repeat 5`），聚合 `report.json` 的 `metrics` 给出每个指标的 `samples` 与 `p50`/`p95`；`XY-IMPL-109` 起预热与各样本分别使用独立数据目录 `data/<scenario>/warmup`、`data/<scenario>/sample-NN`，日志一致性只检查当前运行分段，且仅通过样本计入指标；无埋点或 WP3 才接入的指标保留空样本与 `null`，并附 `note` 说明，不伪造数字、不宣称阈值达标；
- WP1 的 `startup` 日志可能为 0 字节（无警告时应用不写日志）；WP2 起自测日志会写 `[test]` 检查点，脚本校验日志与 `report.json` 一致。

### 10.4 故障处理

| 症状 | 处置 |
|---|---|
| 提示文件哈希不匹配 | 重新下载完整 zip 或从 prerelease 重新获取；不要用 `-SkipHashCheck` 掩盖损坏 |
| 提示已有星阅进程 | 先关闭已运行的星阅；脚本不会强制结束非本次启动的进程 |
| 启动等待超时 | 可提高 `-TimeoutSeconds`（如 120）重试；失败时保留运行目录与 report zip 回传 |
| 控制台闪退/看不到结果 | 从 cmd 或 PowerShell 手动运行 `run-win-test.cmd`；默认结束前会暂停，设置 `XINGYUE_NO_PAUSE=1` 可关闭暂停 |
| 场景返回退出码 2 | 自测参数错误（未知场景、缺少 `--report-dir` 或脚本参数不合法）；核对 `-Scenario` 名称与报告目录 |
| `report.json` 与日志检查点不一致 | 脚本按失败处理并保留双方；查看场景 `report.json` 的步骤与 `logs/xingyue.log` 缺少/多余检查点，必要时加 `-KeepData` 保留现场 |
| `webview2` 场景结果为 `skip` | WP3 包 Runtime 缺失时记 `webview2_runtime_missing`，不影响整体结果；WP2 旧包为 `webview2_not_implemented_wp3` 占位；本地页面加载/JS 断言失败需查 `scenarios/webview2` 日志与退出码 |
| WebView2 Runtime 未安装 | 报告 `webview2_runtime: missing`；本地其他场景不依赖 WebView2，WP3 `webview2` 场景会记 skip，需安装 Runtime 后复验本地页 |

### 10.5 当前基线（2027-01-01）

- 构建标签 `build-win-wp1-20270101b`，提交 `eeac9d3`，测试包版本 `0.1.0`；
- 真机：Windows 10 家庭中文版 19045（x86_64）、100% 缩放、PowerShell 5.1、WebView2 Runtime 存在；
- 结果：`startup` PASS，13 个步骤全部通过（包文件/哈希、无旧实例、启动就绪/存活/正常关闭、启动日志、6 项 `xy-doctor` 只读诊断）；
- 证据：`docs/test/evidence/windows-real-test-20270101/`；
- 覆盖边界：WP1 仅验证桌面能启动、隔离数据与 `xy-doctor` 诊断；不覆盖页面操作、搜索/换源/导入、性能阈值、真实书源与 WebView2 登录/验证码（归属 WP2–WP4）。

### 10.6 WP2 应用自测入口（2027-01-01 实施，2027-01-02 真机复验完成）

- 代码/脚本提交：`74d3ab2`；桌面新增 `xingyue-reader-desktop.exe --self-test <scenario> --report-dir <dir> [--data-dir <dir>] [--perf]`，仅显式参数启用，不改变普通启动、UI 布局、Route/Overlay 与公开契约；
- WP2 已实现场景：`startup`（真实窗口首帧就绪写报告退出）、`reader`（示例书打开/翻页/主题/字号/窗口尺寸/滚动模式）、`discover-shelf`（示例源发现与书架、520/宽屏列数断点）、`search-switch`（无在线书源搜索收敛与换源候选空态）、`import-source-cover`（书源 JSON 导入与本地封面缓存登记/概览）、`low-memory`（低配档冒烟）；`webview2` 为脚本跳过占位，本地 HTTP 夹具、截图基线与 `external-*` 留 WP3/WP4；
- 本地验证：`cargo check --locked`（桌面）通过、根 workspace 与 `apps/reader-desktop` 的 `cargo fmt -- --check` 通过、`cargo test -p xy-reader-platform --locked` 通过（含日志刷盘新增测试）、`doc_gate`/`engine_gate`/`ui_gate` 无错误；CI 首轮因独立桌面 workspace 未格式化失败，提交 `34b71f7` 修复后 CI 运行 `53157856189` 通过；计数快照并发修复后 CI 运行 `53162259692` 通过；
- Windows 构建：标签 `build-win-wp2-20270101c`（提交 `ff7df9f`，运行 `53162259829`）成功；测试包 `xingyue-windows-test-pack-build-win-wp2-20270101c.zip` 外层 SHA-256 与包内 15 项校验通过；
- 真机复验结果（Windows 10 家庭中文版 NT 10.0.19045.0，x86_64，缩放 100%，WebView2 Runtime present）：
  - 默认 `-Scenario all`：`report-0.1.0-20270102-004617.zip`，`PASS`，耗时 3314 ms；`startup/reader/discover-shelf/search-switch/import-source-cover/low-memory` 全部 PASS，`webview2` 按 WP2 约定 `skip`；
  - `-Scenario all -Perf -Repeat 5`：`report-0.1.0-20270102-004720.zip`，`PASS`，耗时 14277 ms；每个 WP2 场景 1 次预热 + 5 次采样全部 PASS；`startup_to_window` p50=250.9/p95=269.4 ms、`reader_page_turn` 0/0.1 ms、`reader_theme_apply` 5/6 ms、`discover_load` 0.2/0.2 ms、`shelf_projection` 0.1/0.1 ms；`search_first_result`/`switch_round` 按 WP2 设计记为 N/A，留 WP3 本地 HTTP 夹具；
  - 报告/日志检查点一致性校验通过；`xy-doctor` 6 项只读诊断全部 PASS（schema v11、迁移 11/11、sources/cache=0，路径已脱敏）；
- 证据：`docs/test/evidence/windows-real-test-wp2-20270102/`（两份原始 report zip、`all/`、`perf/` 与 `README.md`）；
- 结论：WP2 完成，进入 WP3；本结果不代表本地 HTTP 夹具搜索/换源、WebView2 本地页面、截图基线、`external-*` 外部冒烟/压力、真实第三方书源或性能阈值验收通过。

### 10.7 WP3 本地夹具、WebView2 与外部场景（2027-01-02 默认链路与性能采样复验通过；WP4 已收口归档，未验项保留）

- **自动启停夹具**：`run-win-test.ps1` 在 `all`/`search-switch`/`import-source-cover`/`webview2` 时自动启动 `scripts/fixture-server.ps1`（PowerShell 内置 `TcpListener`，仅监听 `127.0.0.1` 随机端口），无需 Python/Node/管理员权限；端口记入 `report.json` 的 `fixture_port` 与 `report/fixture.txt`，结束时自动停止。
- **WP3 场景行为**：
  - `search-switch`：经本地夹具执行搜索、换源候选/确认、暂停/继续/停止；`-Perf` 时 `search_first_result`/`switch_round` 有真实样本（应用每次单样本，脚本汇总预热+采样）。
  - `import-source-cover`：应用通过 HTTP GET 本地 `/cover.png` 并登记图片缓存，校验缓存概览。
  - `webview2`：Runtime 缺失记 `skip: webview2_runtime_missing`；存在时加载本地 HTML 并断言 JS 回传 `XINGYUE_WEBVIEW2_OK`；本地页通过不等于真实站点全部兼容。
  - 默认 `all` 仍为 `startup → reader → discover-shelf → search-switch → import-source-cover → webview2 → low-memory`；`external-smoke`/`external-stress` 不在 `all` 中。
- **外部场景**（需用户自备本地 corpus；不打包、不提交真实书源）：
  - 冒烟：`run-win-test.cmd -Scenario external-smoke -ExternalCorpusDir D:\my-corpus`（脚本至少给 120 秒超时；失败按类别记 skip 步骤，不阻断本地验收）。
  - 压力：`run-win-test.cmd -Scenario external-stress -ExternalCorpusDir D:\my-corpus -DurationSeconds 30 -Concurrency 4`（持续 1..3600 秒、导入源上限 1..64；不自动宣称阈值达标）。
  - `-ExternalCorpusDir` 缺失/目录不存在退出码 2；报告中 corpus 路径脱敏为 `<external-corpus>`。
- **截图与基线**：
  - 默认启用（`-NoScreenshots` 可关闭）；通过 `startup` 可见窗口采集 `shelf`/`discover`/`search` 页面壳候选图，输出 `report/screenshots/manifest.json`、`diff-list.json` 与 `candidates/`；无桌面/最小化/尺寸未达/截图失败均记 `skip`，不误报失败。
  - 2027-01-02 真机（缩放 125%）在修复 DPI 感知后，`shelf`/`discover`/`search` × `default`/`1050×660`/`720×520`/`520×480` 共 12 张候选全部 `pass`，全部记录 `scale_percent=125`；其中 `520×480` 经 `MoveWindow` 实际采到 520×480 客户区（650×600 物理像素），未触发原“`min_window_clamped`”分支，但该尺寸低于 `app.slint` 声明的 `min-width: 720px`，列为文档/实现口径偏差待评审；`reader` 窗口驱动截图仍记 `reader_window_driver_pending`（未实现）；搜索页 ListView 78px 行高自动断言/专属结果截图尚未实现。
  - `baseline/manifest.json` 当前 `state=pending`，12 项差异比较均为 `baseline_pending`（`diff_ratio=null`，阈值 `0.01`），未生成差异图；人工确认候选图后放入 `baseline/screenshots/`，将 `state` 置 `active` 并登记截图文件与阈值（默认 `pixel_diff_ratio=0.01`、`channel_delta=24`），超阈值输出 `diffs/` 与 `skip: pixel_diff_exceeds_threshold`，交人工确认。本次未冻结基线或阈值。
- **WP3 真机复验结果（2027-01-02）**：
  - Windows 构建：标签 `build-win-wp3-20270102b`，提交 `361d81db87f48f3991d1b392f6f672eef20f43cb`，`windows-build #24` 成功；测试包 `xingyue-windows-test-pack-build-win-wp3-20270102b.zip`（22,168,433 字节），SHA-256 `ac8ca1e58a33b0f3ab9cc7b15f9e8160252c9dd43e09b0d47c08a5e6538b74a1`，包内 23 项哈希通过。
  - 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，PowerShell 5.1.19041.7940，WebView2 Runtime `present`。
  - 默认 `-Scenario all`：`report-0.1.0-20270102-142647.zip`，`run_id=20270102-142647-df44fe46`，`result=PASS`，耗时 26233 ms；`startup/reader/discover-shelf/search-switch/import-source-cover/webview2/low-memory` 7 个场景全部 `pass`，顶层 77 个步骤全部 `pass`；`fixture_port=63052`；`webview2` sidecar 版本校验 106 ms、本地页执行 3051 ms 返回 `XINGYUE_WEBVIEW2_OK`；`xy-doctor` 六项只读诊断全部 `pass`（schema v11、迁移 11/11、表 23，路径脱敏）。
  - 截图：12 张候选全部 `pass`；`baseline_state=pending`，`candidate_count=12`、`comparison_count=12`、`diff_count=0`，差异清单 12 项均为 `baseline_pending`。
  - 证据：`docs/test/evidence/windows-real-test-wp3-20270102/`（原始 report zip、`all/` 解压报告与日志采样、截图候选/清单/差异清单、`README.md`）。
- **性能采样失败修复与复验通过（2027-01-02）**：`build-win-wp3-20270102b` 上执行 `-Perf -Repeat 5` 回传 `report-0.1.0-20270102-145113.zip` 曾 `FAIL`（75597 ms）；`search-switch` 5 个样本报 `report_log_result_mismatch`，真实步骤为 `switch_candidates_empty`。根因为脚本预热/样本复用同一数据目录导致预热导入的 33 个慢源残留，且日志一致性匹配到预热的旧 `scenario_end`；修复见 `XY-IMPL-109`（预热/样本独立数据目录、按最后 `scenario_begin` 分段校验、仅通过样本计入指标、失败类别透出、`xy-doctor` 前恢复隔离环境），失败报告归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-failed-20270102-145113/`。修复后标签 `build-win-wp3-20270102c` 的 `windows-build #25` 成功，测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`（SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`）；Windows 10 真机执行 `run-win-test.cmd -Scenario all -Perf -Repeat 5` 回传 `report-0.1.0-20270102-152234.zip`，结果 `PASS`（64318 ms），7 个场景与全部 `sample_1..5` 通过，`search_first_result` p50=12.6/p95=21.8 ms、`switch_round` p50=44.7/p95=45.3 ms、`webview_js_roundtrip` p50=3049.2/p95=3063.1 ms，均各 5 个样本；`xy-doctor` 的 `want_dir_env` 为 `<data-dir>\startup\sample-05`，环境恢复修复已真机复验；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/`。仅记录实测值，不宣称性能阈值达标。
- **验证边界与未验项**：默认 `all`（`performance=false`）与 `-Perf -Repeat 5` 均已通过；性能阈值仍未冻结，不宣称达标；未运行 `external-smoke`/`external-stress`，`external-stress` 多客户端并发会话压测未实现（`Concurrency` 仅限制导入源数量）；截图仅覆盖 `shelf`/`discover`/`search` 页面壳，`reader` 截图、搜索页 `ListView` 78px 行高断言未实现；截图基线待人工确认；520×480 低于声明最小宽度 720 的口径偏差待评审。上述未验项均未清零，不将 WP3 表述为全部验收项完成，WP4 按覆盖矩阵收口。
- **WP4 收口（2027-01-02）**：`XY-PLAN-038` WP4 以 `build-win-wp3-20270102c` 作为最新代码承载构建（`windows-build #25` 成功，tag/commit/`VERSION.txt`/`SHA256.txt`/外层 SHA-256 核对；其后提交仅文档/归档/门禁脚本，无应用/测试脚本/夹具改动，故未重复触发同二进制构建），按 §3.8 覆盖矩阵在 `XY-IMPL-106 §8` 逐项标注 `closed/partial/manual/not-covered`：P6-03 本地夹具/真机交互 `closed`；P6-02 真实外网/长窗口、P6-06 UI/操作侧指标、`XY-PLAN-033` 本地 WebView2 与真实书源兼容、`XY-PLAN-034` reader/页面、`XY-PLAN-035/036` 虚拟化/搜索行高/阈值均为 `partial`；P6-04/P6-05 与技术债 `not-covered`；最新包重建 `closed`。同时登记核对发现的文档/实现口径偏差：`reader_resize` 实际为 640×480（计划写 720×520）、隐藏页眉页脚恢复入口未自动断言、`discover-shelf` 未做可见窗口卡片/列表切换交互驱动、搜索 78px 行高断言与专属截图未实现、520×480 最小宽度偏差、性能报告仅保留最后样本场景日志；未验项均未改写为通过。计划已归档至 `docs/archive/plan/XY-PLAN-038_Windows真机测试自动化与一键测试包方案_v1.0.md`，索引入口改为 `XY-IMPL-106` 摘要，覆盖矩阵与未验归属见 `XY-IMPL-106 §8`。

## 8. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v0.1 | 初稿（T20）：Android Alpha 构建脚本/环境/清单/图标/验证/回滚/故障处置；记录 `0.1.0-alpha.1` 基线 |
| 2026-12-23 | v0.2 | 重整回填：当前基线改 Alpha.3（20.82MiB/sha256 97d4aa97…）；测试数改根 131 / Android 14；发布节奏改为里程碑单 APK+单清单；关联切到 PLAN-005 v1.0 |
| 2026-12-27 | v0.3 | M5-6 补充：第 9 节新增新基线桌面壳 `apps/reader-desktop`（包名 `xingyue-reader-desktop`）构建/测试与 `apps/xy-doctor` 只读诊断命令、故障处置；第 1–7 节旧 Android Alpha 线保留为历史 |
| 2027-01-01 | v0.4 | 按 `XY-PLAN-038` 增加 §10 Windows 真机一键测试：测试包内容/获取方式、运行参数、报告位置与脱敏、故障处置与 WP1 真机基线；修正文件名与元数据版本一致为 v0.4 |
| 2027-01-01 | v0.4（修订） | WP2 实施：更新 §10.2–§10.4 为逐场景自测入口、退出码 `0/1/2`、报告/日志检查点一致性校验与 `-Perf` 样本汇总；新增 §10.6 WP2 当前状态与真机复验步骤 |
| 2027-01-02 | v0.4（修订） | WP2 真机复验完成：记录 `build-win-wp2-20270101c` 测试包、默认 `all` 与 `-Perf -Repeat 5` 结果、性能 P50/P95、证据路径与 WP3/WP4 未覆盖边界；§10.6 标题更新为“已完成”。 |
| 2027-01-02 | v0.4（修订） | WP3 代码/脚本实施：新增 §10.7 本地 HTTP 夹具、`webview2`/`external-*` 参数、截图候选/基线比较说明与已知边界；待 Windows 构建与真机复验后归档结果。 |
| 2027-01-02 | v0.4（修订） | WP3 真机默认链路复验完成：更新 §10.2–§10.4 为当前场景/报告/故障口径；§10.7 标题更新为“真机默认链路复验通过，未验项保留”，记录 `build-win-wp3-20270102b` 默认 `all` PASS（7 场景、WebView2、12 张 125% 截图候选、`xy-doctor`）、证据路径、未验项与 520×480 低于声明最小宽度 720 的口径偏差。 |
| 2027-01-02 | v0.4（修订） | 记录 `-Perf -Repeat 5` 首次失败（`report-0.1.0-20270102-145113.zip`）及 `XY-IMPL-109` 脚本修复：§10.3 补充预热/样本独立数据目录与仅通过样本计指标；§10.7 更新性能采样失败归档、修复内容与待新 Windows 包复验边界。 |
| 2027-01-02 | v0.4（修订） | 记录 `-Perf -Repeat 5` 修复后复验通过：`build-win-wp3-20270102c`（`windows-build #25`）测试包在 Windows 10 真机 `-Scenario all -Perf -Repeat 5` 得到 `PASS`（`report-0.1.0-20270102-152234.zip`，64318 ms），7 场景与全部样本通过，P50/P95 实测记录；更新 §10.7 标题、性能复验结果、`xy-doctor` 环境恢复确认与剩余未验项（`external-*`、基线人工确认、reader 截图、搜索 78px 行高、多客户端并发、520×480 偏差）；不宣称性能阈值达标。 |
| 2027-01-02 | v0.4（修订） | WP4 收口归档：§10.7 标题补 WP4 已收口归档；新增 WP4 收口说明（最新代码承载构建 `build-win-wp3-20270102c`、§3.8 覆盖矩阵状态、未验项与文档/实现口径偏差、计划归档路径与索引入口）；未验项保持未通过，不宣称阈值达标。 |
