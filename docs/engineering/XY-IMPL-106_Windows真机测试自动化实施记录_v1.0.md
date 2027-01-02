# XY-IMPL-106：Windows 真机测试自动化实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-106 |
| 日期 | 2027-01-02 |
| 状态 | **WP1–WP4 已完成（2027-01-02 收口）**：WP1、WP2 完成；WP3 默认 `all`/WebView2/12 张截图候选与 `-Perf -Repeat 5` 已真机通过并归档；WP4 已按 `XY-PLAN-038 §3.8` 覆盖矩阵逐项标注状态（`closed`/`partial`/`manual`/`not-covered`，见 §8），计划已归档；P6-04、P6-05、真实外网 `external-*`、reader 截图/行高断言/多客户端并发与技术债如实保留，不由本计划关闭 |
| 关联 | `XY-PLAN-038 v1.0`（WP4 收口后归档）、`XY-ENG-002 v2.2`、`XY-ENG-001 v2.1`、`XY-RUNBOOK-001 v0.4`、`XY-IMPL-108`、`XY-IMPL-109` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，WP1 实施前 HEAD `cdb7caa`；WP2 实施前 HEAD `29e142d` |
| 实现提交 | `308a285`（WP1 测试包骨架）、`eeac9d3`（测试包根目录与性能默认采样修复）、`74d3ab2`（WP2 应用自测入口与脚本）、`34b71f7`（WP2 桌面源码格式修复）、`cfea679`（会话计数快照并发一致性修复）、`f1c4ae6`（WP3 本地夹具/WebView2/截图与外部场景）、`361d81d`（WP3 截图窗口枚举与高 DPI 修复）、`1f7e2af`（Linux `ETXTBSY` 启动竞态修复）、`ef51e60`（WP3 性能采样数据隔离与日志匹配修复）、`6f37947`（`XY-IMPL-108` 记录）；文档提交 `d9757d9`、`60f27ad`、`99da9b1` 及本记录回写提交 |

## 1. 范围

按 `XY-PLAN-038 v1.0` 仅实施 **WP1 最小测试包与脚本**：

- `tools/windows-real-test/` 新增可随 Windows 构建打包的测试脚本、命令包装、操作说明、夹具结构占位和截图基线占位；
- `.github/workflows/windows-build.yml` 增加 `xy-doctor` release 构建，并组装、校验、上传 `xingyue-windows-test-pack-<tag>.zip` artifact 与 prerelease 资产；
- WP1 脚本仅通过现有 `XINGYUE_DATA_DIR` 等环境变量驱动应用，**不引入** `--self-test` 参数、不改应用代码、不改 UI/Route/Overlay/`XY-SPEC-003`、不改 Cargo 依赖。

历史 WP1 范围如下；WP2 实施内容见 §6，后续 WP 仍为：WP2 之后剩余的 WP3 本地 HTTP 夹具/WebView2 页面/截图基线与外部冒烟、WP4 最新 Windows 真机全量验收与计划归档。WP1 当时不包含：WP3 本地 HTTP 夹具/WebView2 页面/截图基线与外部冒烟、WP4 最新 Windows 真机全量验收与计划归档；P6-04/P6-05、文件规模/编译警告等技术债仍按原计划跟踪。

## 2. 改动

### 2.1 测试包模板与 WP1 脚本

- 新增 `tools/windows-real-test/run-win-test.cmd`：调用 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-win-test.ps1`，不要求修改系统执行策略；双击时默认暂停查看结果，可用 `XINGYUE_NO_PAUSE=1` 关闭。
- 新增 `tools/windows-real-test/scripts/run-win-test.ps1`（UTF-8 with BOM，面向 Windows PowerShell 5.1+）：
  - 参数包含 `-Scenario`、`-KeepData`、`-NoScreenshots`、`-TimeoutSeconds`、`-SkipHashCheck`、`-Perf`、`-Repeat`、`-ExternalCorpusDir`、`-DurationSeconds`、`-Concurrency`；WP1 仅启用 `startup`，`all` 当前等价 `startup`，其他场景明确失败并返回退出码 2；
  - 使用 `%TEMP%\xingyue-win-test-<时间戳>` 隔离根目录，应用数据固定经 `XINGYUE_DATA_DIR` 指向 `data/`，不读写默认用户数据目录；默认结束后清理隔离数据，`-KeepData` 保留；
  - 启动前检查测试包必需文件与 `SHA256.txt`（可 `-SkipHashCheck` 跳过）、检查无已运行 `xingyue-reader-desktop` 进程（不擅自结束用户进程）；
  - 启动桌面进程、等待主窗口句柄、确认进程存活、尝试正常关闭并核对退出码；检查 `logs/xingyue.log` 存在且无启动失败/单实例冲突标记；
  - 调用 `xy-doctor` 的 `env`、`schema`、`migrations`、`cache`、`sources`、`diagnostics`，输出归档前将测试根目录/测试包路径/用户目录替换为占位符；
  - 生成 `report.json`（WP1 最小字段：版本/commit/场景/Windows/架构/缩放/WebView2 状态/步骤/指标/产物/人工项）、`summary.txt`、`system.txt`、脱敏日志与版本文件，并打包为 `report-<版本>-<时间>.zip`；
  - `-Perf` 时执行 1 次预热 + N 次采样（默认 5），记录 `startup_to_window` 的 `samples`、`p50`、`p95`，不设定或宣称阈值达标。
- 新增 `tools/windows-real-test/README.txt`（一页使用说明与 WP1 边界）、`fixtures/`（sources/books/webview2/expected 结构占位与场景清单）、`baseline/manifest.json` 和 `baseline/screenshots/README.txt`（标记截图基线待 WP3 建立）。

### 2.2 Windows 构建与打包

`.github/workflows/windows-build.yml`：

- 新增 `Build Windows xy-doctor release`：`cargo build -p xy-doctor --release --locked`；
- `Verify built versions` 增加 `xy-doctor --help` 版本解析并输出 `steps.verify.outputs.doctor`；
- `VERSION.txt` 增加 `xy-doctor <版本>` 行；
- 新增 `Prepare Windows real-machine test pack`：复制 `tools/windows-real-test/` 模板、桌面 exe、`xy-doctor.exe`、browser-assist 两文件与 `VERSION.txt`，生成包内相对路径 `SHA256.txt`，用 `ZipFile.CreateFromDirectory($packFull, ..., includeBaseDirectory=true)` 生成 `xingyue-windows-test-pack-<tag>.zip`，校验 zip 顶层目录 `xingyue-win-test-<版本>/`，把 zip 哈希追加到 `dist-win/SHA256.txt`；
- 新增 `Upload Windows real-machine test pack artifact`（`xingyue-windows-test-pack-windows`），并保留现有桌面/浏览器组件 artifact 与单文件产物；`windows-build-latest` prerelease 增加测试包 zip 资产并更新说明。

### 2.3 文档与待办

- 更新 `XY-PLAN-038` 状态与变更记录；更新 `00-项目文档总索引.md` 并登记本实施记录；
- WP1 真机验证通过后回写：`XY-RUNBOOK-001` 升为 v0.4 并新增 §10“Windows 真机一键测试”；`XY-ENG-002` 升为 v2.2 并新增 §1.1“Windows 按需构建工作流”；同步 `XY-DOC-000`、总览、索引与 `doc_gate.py` 的现行路径引用。

## 3. 验证

### 3.1 本地静态与定向检查（2027-01-01，Linux）

| 命令/检查 | 结果 |
|---|---|
| `python3` 解析 `.github/workflows/windows-build.yml` YAML 与 `tools/windows-real-test/**/*.json` | 通过；工作流 13 个 step，关键打包/上传步骤存在；夹具 JSON 可解析 |
| PowerShell 脚本静态检查（UTF-8 BOM、括号配对） | 通过结构检查；本机无 `pwsh`/`powershell`，**未实际执行脚本** |
| `cargo fmt --all -- --check` | 通过 |
| `cargo check -p xy-doctor --locked` | 通过 |
| `cargo test -p xy-doctor --locked` | 通过：7 passed |
| `cargo test -p xy-reader-platform --locked` | 通过：单测 38 passed；字体集成测试 8 passed |
| `python3 tools/engine_gate.py` | `errors=0`、`warnings=11`（均为既有规模告警） |
| `python3 tools/ui_gate.py` | `errors=0`、`warnings=2`（均为既有 Slint 规模告警） |
| `python3 tools/doc_gate.py` | `errors=0`、`warnings=0`（文档回写后复核） |
| `git diff --check` | 通过 |

### 3.2 Windows 构建验证

| 项目 | 结果 |
|---|---|
| 首次运行 `53145476205`（标签 `build-win-wp1-20270101`，提交 `d9757d9`） | 失败：`Prepare Windows real-machine test pack` 步骤 exit code 1。原因为 zip 以 `stageRoot` 为源目录，顶层目录变成 `test-pack-stage/`，与 `xingyue-win-test-<版本>/` 校验不符 |
| 修复提交 `eeac9d3` | zip 源目录改为 `$packFull`（并以 `includeBaseDirectory=true` 保留包根），同时将脚本 `-Repeat` 默认值修正为 5，符合计划 §3.9 |
| 重新运行 `53147163862`（标签 `build-win-wp1-20270101b`，提交 `eeac9d3`） | **成功**；生成 `xingyue-windows-test-pack-build-win-wp1-20270101b.zip`、`xingyue-windows-test-pack-windows` artifact 并更新 `windows-build-latest` prerelease |
| 下载的测试包核对 | 大小约 21 MB；顶层目录 `xingyue-win-test-0.1.0/`，含桌面 exe、`xy-doctor.exe`、browser-assist 两文件、脚本、README、夹具与基线占位、`VERSION.txt`；`VERSION.txt` 记录版本 0.1.0、提交 `eeac9d3fb06482cf72727c63d9ae499cd2ddd8a4`、标签 `build-win-wp1-20270101b`；zip SHA-256 `afcce0c9c12854339629d563491810d4bd4961e3ca9d9d0d4b32888ebb25030d`（本地下载文件） |

### 3.3 Windows 真机验证（WP1 完成）

用户上传真机报告 `report-0.1.0-20270101-220242.zip`，已解压核对并归档至 `docs/test/evidence/windows-real-test-20270101/`：

| 项 | 结果 |
|---|---|
| 运行时间 | 2027-01-01 22:02:42 +08:00，`run_id=20270101-220242-deedc9a1` |
| 环境 | Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 100%，PowerShell 5.1.19041.7940，WebView2 Runtime 存在 |
| 构建对应 | `app_version=0.1.0`，提交 `eeac9d3fb06482cf72727c63d9ae499cd2ddd8a4`，标签 `build-win-wp1-20270101b` |
| 场景 | 默认 `requested_scenario=all`，WP1 实际执行 `startup`；`result=PASS`，总耗时约 2.55s |
| 步骤 | 13/13 PASS：`pack_files`、`pack_hash`（checked=15）、`no_existing_instance`、`startup_process_ready`、`startup_process_alive`、`startup_app_close`（close_requested=True）、`startup_log`、`doctor_env/schema/migrations/cache/sources/diagnostics` |
| 脱敏与诊断 | 所有 `doctor/*.txt` 的路径均已替换为 `<data-dir>` / `<test-pack>`；`schema_version=11`、已应用迁移 11/11、待迁移 0、表 23；`sources` 总数 0（新隔离数据目录，符合预期）；全部 `read_only=true` |
| 日志 | `logs/xingyue.log` 存在且为 0 字节（无警告时应用未写日志）；启动失败/单实例冲突标记均不存在，`startup_log` 通过 |
| 界面行为 | 星阅窗口短暂出现后自动关闭，为脚本完成“主窗口就绪 + 存活 1s + 正常关闭”检查后的预期行为；退出码 0 |

本报告仅证明 WP1 最小启动链路、隔离数据、哈希校验、脱敏输出与 `xy-doctor` 只读诊断通过；不代表页面交互、搜索/换源/导入、WebView2 或性能验收通过。

### 3.4 未执行的验证

- **WP2–WP4 未实施/未验**：应用自测入口与全场景、本地 HTTP 夹具/WebView2 页面、截图基线、真机全量验收与性能阈值均待后续工作包；
- **人工观察项待后续**：`report.json` 仍列 125%/150% DPI 视觉确认、系统字体回退观感确认与差异截图人工确认（WP3 起）。

## 4. 证据路径

- 测试包模板与脚本：`tools/windows-real-test/`；
- 工作流改动：`.github/workflows/windows-build.yml`；
- 实施提交：`308a285`、`eeac9d3`；
- Windows 构建运行：`https://github.com/ye-215/xingyue-review/actions/runs/53147163862`（成功）；prerelease 资产位于 `windows-build-latest`；
- 下载的测试包：`/home/user/Doubao/chats/38461405970773506/xingyue-windows-test-pack-build-win-wp1-20270101b.zip`；
- 真机证据：`docs/test/evidence/windows-real-test-20270101/`（原始报告 zip、`report.json`、`summary.txt`、`system.txt`、`logs/xingyue.log`、`versions/VERSION.txt`、`doctor/*.txt`）。

## 5. 未验项与偏差

1. **WP1 完成**：Windows 构建与真机 `startup` 通过，满足计划“干净 Windows 真机运行一次，生成完整报告 zip”的完成标志；`XY-ENG-002 v2.2` 与 `XY-RUNBOOK-001 v0.4` 已同步。
2. **WP1 场景范围**：脚本仅实现 `startup`；显式选择其他场景会以退出码 2 失败并记录 `unsupported_scenario`，不把未实现场景标为通过或静默跳过。
3. **日志为空属正常现象**：本次 `logs/xingyue.log` 为 0 字节，说明启动过程无日志级别输出/警告；`startup_log` 的通过条件为文件存在且不含失败标记，后续 WP2 可增加更细启动检查点。
4. **人工观察项**：125%/150% DPI 视觉、系统字体回退观感与差异截图人工确认尚未执行，按计划留待 WP3/WP4。
5. **未改应用代码**：WP1 未引入 `--self-test`、未改 UI/Route/Overlay/公开契约或 Cargo 依赖；`xy-doctor` 仅增加打包与调用，不改变其只读行为。


## 6. WP2 应用自测入口与逐场景脚本（2027-01-01）

### 6.1 范围与实施提交

按 `XY-PLAN-038 v1.0` 实施 **WP2**，提交 `74d3ab2`（`feat(windows-test): implement WP2 self-test entry and scenario runner`），基线 `29e142d`：

- 仅在显式 `--self-test <scenario> --report-dir <dir> [--data-dir <dir>] [--perf]` 下启用桌面自测，不传时普通启动、UI 布局、Route/Overlay、`XY-SPEC-003` 公开契约与 Cargo 依赖矩阵均不变；
- 不新增 Slint 公共属性，`bindings` 不直接读写文件；自测 I/O 位于组合根/壳层测试驱动；
- 覆盖 `startup`、`reader`、`discover-shelf`、`search-switch`、`import-source-cover`、`low-memory` 六个场景及 `report.json`/日志检查点/`metrics`；`webview2` 在脚本中明确 `skip` 占位，留给 WP3。

### 6.2 应用侧改动

- 新增 `apps/reader-desktop/src/composition/self_test.rs`：
  - 参数解析：`--self-test <场景>`、`--report-dir <dir>`、可选 `--data-dir <dir>` 与 `--perf`；未知参数/未知场景/缺少报告目录返回参数错误；应用进程只接受单个场景，`all` 由脚本调度；
  - 退出码：`0` 通过（含 `skip`），`1` 启动/场景失败、超时或报告写入失败，`2` 自测参数错误；
  - `ScenarioRun` 统一记录步骤耗时、指标、场景开始/结束检查点与 `report.json`；报告字段含 `schema_version/run_id/app_version/commit/scenario/windows_version/arch/scale_percent/webview2_runtime/started_at/duration_ms/result/repeat/performance/steps/metrics/artifacts/manual_items`；不写书源 URL、规则正文、凭据或完整本地路径；
  - 平台字段：`commit` 由 `build.rs` 注入，`scale_percent` 取主屏 `primary_work_area().scale_factor`，`webview2_runtime` 取平台检测结果，`windows_version` 由脚本经环境变量 `XINGYUE_TEST_WINDOWS_VERSION` 传入（缺失为 `unknown`）；
  - 无窗口场景复用现有 `prepare_process`/日志安装/`open_with_viewport_and_fixture_options` 与 Host/Feature/Binder，单实例占用时写 `single_instance_active` 报告并返回 1；随后按场景执行并写报告；
  - `startup` 走真实窗口路径：窗口创建后由 120ms Slint 单次 Timer 执行检查并写报告，再退出进程；启动失败写脱敏的早期失败报告并返回 1；
  - 六场景实际内容：`startup` 窗口已创建/书架投影非空/设置投影就绪；`reader` 示例书打开、翻页、Dark/Paper 主题、字号 22px、640×480 调整、滚动模式；`discover-shelf` 示例源发现条目非空、加入示例书到书架、`shelf_columns`/`explore_columns` 在 520 与 1440 断点校验；`search-switch` 零在线书源搜索收敛为 `Empty/Ready`、换源候选空态且无错误；`import-source-cover` 导入固定测试书源 JSON 并登记本地 1×1 PNG 封面缓存到图片缓存概览；`low-memory` 设置 `XINGYUE_LOW_MEMORY=1` 后校验低配档、示例书、阅读与搜索状态；
  - `--perf` 时按真实步骤耗时产出指标：`startup_to_window`、`reader_page_turn`、`reader_theme_apply`、`discover_load`、`shelf_projection`；WP3 才接入的 `search_first_result`/`switch_round` 写 N/A（`samples=[]`、`p50/p95=null` 并附 `note`）。
- 修改 `apps/reader-desktop/src/composition/mod.rs`：注册 `self_test` 模块；
- 修改 `apps/reader-desktop/src/main.rs`：增加自测参数解析与分流；普通模式保持原路径；`startup` 自测走窗口路径，其他场景走无窗口路径并退出对应码；保留 `windows_subsystem = "windows"`；
- 修改 `apps/reader-desktop/build.rs`：Slint 编译后通过 `git rev-parse --short=12 HEAD` 注入 `XINGYUE_BUILD_COMMIT`，失败回退 `unknown`；
- 修改 `crates/xy-reader-platform/src/logging.rs`：`BoundedLog` 增加 `pending` 计数（含队列满丢弃最低优先级时的计数修正）、`flush_wait(Duration)` 与 `flush_global(Duration)`；新增 2 个单元测试覆盖正常刷盘与阻塞超时；
- 修改 `apps/reader-desktop/src/composition/logging.rs`：新增 `flush()` 包装（最多等 1 秒），自测报告写入前调用。

### 6.3 脚本与说明改动

- 重写 `tools/windows-real-test/scripts/run-win-test.ps1`（UTF-8 with BOM、LF、PowerShell 5.1 语法）：
  - 保留 WP1 的包校验、无旧实例检查、脱敏、`xy-doctor` 调用、版本/摘要/zip 打包与 `-Perf`/`-Repeat` 参数；
  - 逐场景调用桌面 `--self-test <scenario> --report-dir <dir> --data-dir <dir>`（`-Perf` 时追加 `--perf`）；每场景独立 `data/<scenario>/` 与报告目录；
  - `all` 顺序：`startup → reader → discover-shelf → search-switch → import-source-cover → webview2 → low-memory`；`webview2` 记 `skip`（错误类别 `webview2_not_implemented_wp3`）；`startup` 失败后其余场景标 `blocked`，其他场景失败后继续执行；
  - 以应用 `report.json` 为主，校验 `logs/xingyue.log` 中 `[test] scenario=... step=... result=... duration_ms=...` 与 `scenario_end` 一致性；不一致判失败并归档双方；校验应用退出码与结果匹配；
  - 聚合报告增加 `scenarios` 列表与各场景产物；`-Perf` 每场景 1 次预热 + N 次采样并汇总每个指标样本与 P50/P95，无样本指标保留空样本与 `null`；
  - `XINGYUE_TEST_WINDOWS_VERSION` 由脚本按系统版本传入；报告脱敏范围覆盖测试根目录、数据目录与测试包路径。
- 更新 `tools/windows-real-test/README.txt` 与 `fixtures/expected/scenarios.json` 至 WP2 场景清单与跳过占位口径；
- 计划文档补充 WP2 约定，见 §6.4；`.github/workflows/windows-build.yml` 本轮未改，现有打包步骤整体包含更新后的脚本/说明/夹具 JSON，测试包结构不变。

### 6.4 实施中发现的文档缺口与处理

| 发现 | 处理 |
|---|---|
| 计划 §3.9 要求默认 `performance=false`、仅 `-Perf` 采样，但 §3.4 CLI 无对应传参入口 | §3.4 补充可选 `--perf`，仅由脚本 `-Perf` 传入 |
| 退出码与 `skip` 口径未定义 | §3.4 固定 `0` 通过（含 `skip`）、`1` 失败、`2` 参数错误；`webview2` 由脚本明确 `skip` 占位，不伪造通过 |
| `commit`/`windows_version`/`scale_percent`/`webview2_runtime` 的来源与无图形环境取值未说明 | §3.4 明确构建期注入、主屏缩放、平台检测与环境变量传入；无图形环境缩放为 `null`、缺失版本为 `unknown` |
| WP2 与 WP3 对 `search-switch`/`discover-shelf`/`import-source-cover`/`webview2` 的夹具与截图先后存在矛盾 | §3.4 明确 WP2 只做无在线书源搜索收敛/断点列数/本地 JSON 导入与封面缓存登记/`webview2` skip，本地 HTTP 夹具、真实窗口缩放截图与 WebView2 页面留 WP3；相关指标记 N/A |
| 日志只有有界队列与文件 sink，无显式刷盘 API，自测快速退出可能丢检查点 | 平台层新增 `flush_global`/`flush_wait` 并补测试，自测写报告前最多等待 1 秒 |
| 计划原文 WP2 核对日期误写为 `2026-01-01` | 更正为 `2027-01-01` |
| WP1 记录中“WP1 未改应用代码”“仅支持 startup”已过时 | 保留 §1–§5 历史正文，新增本 §6 与运行手册 §10.6 说明 WP2 状态 |

### 6.5 本地验证（2027-01-01，Linux 云主机）

| 检查 | 结果 |
|---|---|
| `cd apps/reader-desktop && cargo check --locked` | **通过**（8 个既有 warning；日志计数修正后再次检查通过） |
| `cargo fmt --all -- --check`（根 workspace） | **通过**（注意：不覆盖独立桌面 workspace `apps/reader-desktop`） |
| `cd apps/reader-desktop && cargo fmt -- --check` | 首次**失败**（`self_test.rs`/`main.rs` 未按桌面 workspace 格式化）；执行 `cargo fmt` 后**通过**，修复提交 `34b71f7` |
| GitHub `ci.yml` 运行 `53157856189`（提交 `34b71f7`） | **通过**（`fmt-test-gates` 全部通过；首次由提交 `99da9b1` 触发的运行 `141` 因上述桌面 workspace 格式检查失败） |
| GitHub `ci.yml` 运行 `53159390231`（提交 `8b8c022`，仅文档变更） | **失败**：既有 `xy-reader-source` 合成 711 源测试 `synthetic_711_sources_keep_atomic_counts_when_result_queue_is_full` 偶发断言失败，定位为 `SessionCounters::snapshot` 逐字段读取与 worker 更新并发导致 `scanned` 与 `success/failed/timeout` 撕裂（非 WP2 引入） |
| 计数快照并发修复（提交 `cfea679`） | `SessionCounters` 增加写入序号锁（写侧短锁串行、读侧序号重试），保证同一快照内 `scanned == success+failed+timeout` 与 `scanned+active+pending+cancelled == total_sources`；补充并发单测 `concurrent_snapshots_stay_consistent_while_counters_update`；本地 `xy-reader-source` 事件队列 6 项通过、`synthetic_scale` 目标测试连续 8 次通过；修复后 GitHub CI 运行 `53162259692`（提交 `ff7df9f`）**通过**；Windows 构建 `53162259829`（标签 `build-win-wp2-20270101c`）编译与打包成功，最终测试包已下载校验 |
| `cargo test -p xy-reader-platform --locked` | **通过**：库单测 40 passed（含新增 `flush_wait_returns_after_queued_log_is_written`、`flush_wait_times_out_while_sink_is_blocked`）、集成测试 8 passed |
| `python3 tools/doc_gate.py` | **通过**：`errors=0 warnings=0`（回写后复核） |
| `python3 tools/engine_gate.py` | `errors=0 warnings=12`：新增 `composition/self_test.rs` 942 行超 800 行评审线告警，其余 11 项为既有告警 |
| `python3 tools/ui_gate.py` | `errors=0 warnings=2`（均为既有 Slint 规模告警，未改 UI） |
| `git diff --check` | **通过**（脚本已统一为 UTF-8 BOM + LF，与 WP1 提交一致） |
| PowerShell 静态检查 | UTF-8 BOM、换行、括号配对、场景清单 JSON 解析通过；本机无 `pwsh`/`powershell`，**未实际执行脚本** |
| `cargo build --locked`（桌面，Linux） | **未完成**：云主机内存不足（rustc 常驻约 3.4GB，可用内存降至个位数 MB）被中止；未在本地运行六个自测场景 |

### 6.6 Windows 构建与真机复验结果（WP2 完成）

2027-01-02 完成 WP2 的 Windows 构建确认、测试包校验与 Windows 10 真机复验，WP2 完成标志满足。

| 项 | 结果 |
|---|---|
| 最新 CI | `ci.yml` 运行 `53162259692`（提交 `ff7df9f`）成功；计数快照并发修复后 711 源测试通过 |
| 最新 Windows 构建 | 标签 `build-win-wp2-20270101c`，提交 `ff7df9f8e759dd03a5d44dffc58ecd5395b675df`，运行 `53162259829` 成功 |
| 测试包校验 | `xingyue-windows-test-pack-build-win-wp2-20270101c.zip`，大小 21,969,521 字节；外层 SHA-256 `1621655f59ae27795d48a402a9693f7dcc4f0250c7a33a0fccbc1315754a2a3f` 与发布清单一致；顶层目录 `xingyue-win-test-0.1.0/`；包内 15 项 SHA-256 全部通过；桌面 exe、`browser-assist.exe`、`WebView2Loader.dll` 与发布根清单一致 |
| 真机环境 | Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 100%，WebView2 Runtime `present` |
| 默认全量运行 | `report-0.1.0-20270102-004617.zip`，`run_id=20270102-004617-8b95d16d`，`requested_scenario=all`，`performance=false`，`result=PASS`，summary 总耗时 3314 ms；`startup/reader/discover-shelf/search-switch/import-source-cover/low-memory` 均 PASS，`webview2` 按 WP2 约定 skip（`webview2_not_implemented_wp3`）；6 项 `xy-doctor` 只读诊断全部 PASS |
| 性能采样运行 | `report-0.1.0-20270102-004720.zip`，`run_id=20270102-004720-a9e434e9`，`requested_scenario=all`，`performance=true`，`repeat=5`，`result=PASS`，summary 总耗时 14277 ms；6 个 WP2 场景各 1 次预热 + 5 次采样均 PASS，`webview2` 仍 skip |
| 报告/日志一致性 | 两次运行均通过脚本逐场景校验：应用退出码与 result 匹配，`logs/xingyue.log` 的 `[test] scenario=... step=... result=... duration_ms=...` 与 `report.json` 的 scenario_end/步骤结果一致 |
| 诊断数据 | `schema_version=11`、已应用迁移 11/11、待迁移 0、表 23；隔离数据目录 `sources=0`、`cache=0`；路径均已脱敏为 `<data-dir>` / `<test-pack>`；`read_only=true` |
| 性能指标（perf，n=5） | `startup_to_window` p50=250.9/p95=269.4 ms；`reader_page_turn` p50=0/p95=0.1 ms；`reader_theme_apply` p50=5/p95=6 ms；`discover_load` p50=0.2/p95=0.2 ms；`shelf_projection` p50=0.1/p95=0.1 ms；`search_first_result` 与 `switch_round` 按 WP2 设计为空样本/N/A，留 WP3 本地 HTTP 夹具采集 |
| 证据 | `docs/test/evidence/windows-real-test-wp2-20270102/`（两份原始 report zip、`all/` 与 `perf/` 解压报告、`README.md`） |

**WP2 验证边界**：以上通过仅覆盖 WP2 定义的 6 个场景与 `webview2` skip 占位、`-Perf` 指标汇总、报告/日志一致性与 `xy-doctor` 诊断；不包含本地 HTTP 夹具搜索/换源、WebView2 本地页面、截图基线、`external-*` 外部冒烟/压力、真实第三方书源登录/验证码、性能阈值冻结，均按计划归属 WP3/WP4。

### 6.7 证据路径

- 代码/脚本提交：`74d3ab2`；
- 应用自测驱动：`apps/reader-desktop/src/composition/self_test.rs`；
- 桌面接线与构建注入：`apps/reader-desktop/src/main.rs`、`composition/{mod,logging}.rs`、`build.rs`；
- 平台日志刷盘：`crates/xy-reader-platform/src/logging.rs`；
- 测试包脚本与说明：`tools/windows-real-test/scripts/run-win-test.ps1`、`README.txt`、`fixtures/expected/scenarios.json`；
- 计划文档：`docs/plan/XY-PLAN-038_Windows真机测试自动化与一键测试包方案_v1.0.md`（§3.4 WP2 补充约定）；
- 最新 Windows 构建：标签 `build-win-wp2-20270101c`，运行 `https://github.com/ye-215/xingyue-review/actions/runs/53162259829`（成功）；
- WP2 真机证据：`docs/test/evidence/windows-real-test-wp2-20270102/`（默认运行 `report-0.1.0-20270102-004617.zip`、性能采样 `report-0.1.0-20270102-004720.zip` 及解压报告）。


## 7. WP3 本地夹具、WebView2 本地页、截图候选与外部场景（2027-01-02）

### 7.1 范围与实施提交

按 `XY-PLAN-038 v1.0` 实施 **WP3** 的代码/脚本部分，实施提交 `f1c4ae6`（基线 `7b1089d`）：

- 新增 PowerShell 本地 HTTP 夹具 `tools/windows-real-test/scripts/fixture-server.ps1`，仅监听 `127.0.0.1` 随机端口，提供测试书源、慢源、搜索/详情/目录/正文、封面、字体/许可证与 WebView2 本地页面；脚本自动启停并将端口写入报告 `fixture_port` 与 `report/fixture.txt`。
- 新增夹具素材 `fixtures/sources/{fixture-source,fixture-pause-sources}.json`、`fixtures/books/cover.png`（68 字节 1×1 PNG）、`fixtures/fonts/{fixture-font.otf,OFL-NotoSansCJK.txt}`、`fixtures/webview2/index.html`，并更新夹具/基线/测试包 README 与 `fixtures/expected/scenarios.json`、`baseline/manifest.json`。
- 桌面端新增 `apps/reader-desktop/src/composition/self_test/wp3.rs` 并扩展 `self_test.rs`：
  - `search-switch`：无源收敛后导入本地单源、直连代理、采集 `search_first_result`；验证换源候选与确认并采集 `switch_round`；导入 33 个慢源（+1 正常源）验证暂停→继续（Completed 且结果非空）→停止（Stopped 且不可继续）。
  - `import-source-cover`：导入夹具书源并通过 `NetClient`/`NetHttpFetcher` 实际 HTTP GET 本地 `/cover.png`，校验 PNG 魔数，写入缓存并登记/核对 `cache_overview` 的 Image 条目。
  - `webview2`：Runtime 缺失记 `skip`（`webview2_runtime_missing`）；存在时校验 `browser-assist.exe --version`，经 sidecar 加载本地页并断言 JS 回传 `XINGYUE_WEBVIEW2_OK`，成功记录 `webview_js_roundtrip`。
  - `external-smoke`/`external-stress`：仅显式 `-ExternalCorpusDir` 可用；递归扫描最多 64 个 JSON（深度 2、≤64MB），冒烟最多 3 源并跑搜索/详情/加书架/正文/真实站点 WebView2，站点失败记 `skip` 分类；压力按 `Concurrency` 限制导入源、默认 30s/最多 5000 轮/最多 500 条样本，另验证启动后停止的取消路径；不宣称阈值达标。
- `ScenarioRun` 支持 `skip` 场景/步骤、`theme`/`font_scale` 与 `facts`；`startup` 通过 `XINGYUE_TEST_WINDOW_HOLD_MS`（默认 120ms，clamp 120..15000）控制可见窗口留存，供脚本采集截图候选。
- `run-win-test.ps1` 接入夹具启停与预取、`webview2`/`external-*` 参数校验与运行、`skip` 不计失败（全 skip 整体 skip）、截图候选采集与基线差异比较（`screenshots/manifest.json`、`diff-list.json`、`candidates/`、`diffs/`）、报告新增 `fixture_port`/`external_parameters`/`screenshots` 字段与 artifacts。

### 7.2 实施中发现的文档缺口与处理

| 缺口/风险 | 处理 |
|---|---|
| 计划 §3.6“520 以下允许的最小窗口”与当前窗口最小尺寸 `720×520` 冲突 | 初次实现按 `720×520` 最小值夹取，`520×480` 目标记 `skip: min_window_clamped` 并记录实际尺寸，不伪造截图；`361d81d` 修复 DPI 感知/窗口枚举后，2027-01-02 真机在 125% 下经 `MoveWindow` 实际采集到 `520×480` 客户区（650×600 物理像素），未触发 clamp；该尺寸低于 `app.slint` 的 `min-width: 720px`，已在 §7.4 与计划风险表登记为口径偏差待评审，不据此关闭最小窗口限制风险 |
| 计划 §3.3/§3.6 期望 `reader` 页截图，但现有非 `startup` 自测均 headless，`startup` 路由打开 Reader 需要预置 book_id，当前无测试驱动 | `reader` 截图记 `skip: reader_window_driver_pending`；截图仅通过 `startup` 可见窗口路由覆盖 `shelf`/`discover`/`search` 页面壳，已在计划 §3.4 WP3 约定与 README 边界说明 |
| 计划 §3.3 要求搜索页 ListView 固定 78px 行高截图核对 | 当前仅能采集搜索页面壳候选图，78px 行高自动断言/专属结果填充截图未实现，已列为缺口待后续补充 |
| 计划 §3.3/§3.9 `external-stress` 的“并发”语义未明确是并发会话还是并发源 | 当前 `Concurrency` 仅限制导入源数量，单轮搜索由引擎每 host 并发限制展开；未实现多客户端并发会话压测，已在计划 §3.4 如实说明，不宣称吞吐/无死锁阈值达标 |
| `tools/windows-real-test/README.txt` 仍为 WP2 说明 | 已更新为 WP2/WP3，补充夹具、webview2、external-* 参数、截图与已知边界 |
| 新增 `fixtures/` 文件需进入 Windows 测试包 | 现有 `windows-build.yml` 整体复制 `tools/windows-real-test/*`，脚本 `Test-PackFiles` 必检清单已加入夹具脚本与素材；本轮未改 CI，待后续 `build-win-*` 标签构建验证 |

### 7.3 本地验证（2027-01-02，Linux 云主机）

| 检查 | 结果 |
|---|---|
| `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml` | 通过 |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --locked` | 通过（仅既有 8 条 warning，无新增） |
| `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` | 通过 |
| `cargo test -p xy-reader-platform --locked` | 通过（40 个 lib 单测 + 8 个字体集成测试） |
| `cargo build --manifest-path apps/reader-desktop/Cargo.toml --locked` | 本地链接阶段被系统 SIGKILL（云主机内存限制，非编译错误）；桌面可执行与真机运行需经 Windows 构建/真机完成 |
| PowerShell 语法/运行 | 云主机无 `pwsh`/`powershell`，仅完成 UTF-8 BOM、结构/括号/人工静态检查；`run-win-test.ps1`、`fixture-server.ps1` 的实际运行待 Windows 真机验证 |
| 夹具素材 | JSON 可解析（单源 1 条、慢源 33 条）；封面 68 字节 PNG；WebView2 页面 `data-fixture="XINGYUE_WEBVIEW2_OK"` |

### 7.4 未验项、偏差与后续

以下为 2027-01-02 真机默认链路复验后仍保留的边界，WP4 需按 `XY-PLAN-038 §3.8` 覆盖矩阵逐项标注 `closed/partial/manual/not-covered`，不自动关闭：

- **性能采样复验已通过**：`-Perf -Repeat 5` 曾于 `build-win-wp3-20270102b` 上因脚本预热/样本复用数据目录及日志匹配旧运行失败（`report-0.1.0-20270102-145113.zip`，见 `XY-IMPL-109`）；修复后在 `build-win-wp3-20270102c` 上复验 `report-0.1.0-20270102-152234.zip` 为 `PASS`，7 个场景与 `search-switch/sample_1..5` 全部通过，`search_first_result`/`switch_round`/`webview_js_roundtrip` 均产出 5 个样本；阈值仍未冻结，不宣称达标；`external-smoke`/`external-stress` 尚未真机运行（需用户本地 corpus）。
- **实现缺口**：`reader` 窗口驱动截图未实现；搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现；`external-stress` 仍为单客户端按源数限制并发、未实现多客户端并发会话压测。
- **截图基线**：12 张候选图已采集，`baseline_state=pending`，12 项比较均为 `baseline_pending`；需人工确认后放入 `baseline/screenshots/` 并启用 `state=active`，本次不冻结基线或阈值。
- **文档/实现口径偏差（520×480）**：原计划与运行手册按窗口最小宽度 `720×520` 预期 `520×480` 记 `skip: min_window_clamped`；本次在 125% 下由脚本 `MoveWindow` 实际采集到 `520×480` 客户区（三页均 `pass`，650×600 物理像素），但该尺寸低于 `app.slint` 声明的 `min-width: 720px`。需评审：保留为窄屏布局覆盖，或让脚本按最小宽度限制跳过并更新文档。未评审前不将 520×480 截图作为正式支持窗口尺寸的证明。
- **测试脚本环境清理已复验**：`build-win-wp3-20270102b` 的 `doctor/env.txt` 中 `want_dir_env` 曾残留 `<test-root>\screenshot-data\search`；`XY-IMPL-109` 已修复 `Invoke-Doctor` 前恢复隔离环境，`build-win-wp3-20270102c` 复验报告的 `want_dir_env` 为 `<data-dir>\startup\sample-05`，与显式 `--data-dir` 一致。
- **不覆盖范围**：真实第三方书源、登录/验证码、真实外网长窗口压测、`P6-04`、`P6-05`、文件规模与编译警告技术债仍按原计划跟踪。

### 7.5 Windows 构建与真机复验结果（WP3 默认链路与性能采样通过）

2027-01-02 完成 WP3 的 Windows 构建确认、截图修复包校验与 Windows 10 真机复验；默认 `all`、本地 HTTP 夹具、WebView2 本地页、12 张截图候选及 `-Perf -Repeat 5` 性能采样均通过，证据已归档。

| 项 | 结果 |
|---|---|
| CI / 文档 CI | 截图修复提交 `361d81d` 触发 `ci #147` 因 `browser::web_page::tests::invalid_output_is_protocol_error` 的 Linux `ETXTBSY` 瞬态失败；提交 `1f7e2af` 做 `ExecutableFileBusy` 有限重试后 `ci #148` 四个 job 全部成功（详见 `XY-IMPL-108`）；提交 `6f37947` 后 `docs-ci #4` 成功 |
| Windows 构建 | 标签 `build-win-wp3-20270102b`，提交 `361d81db87f48f3991d1b392f6f672eef20f43cb`，`windows-build #24` 成功 |
| 测试包校验 | `xingyue-windows-test-pack-build-win-wp3-20270102b.zip`，大小 22,168,433 字节；外层 SHA-256 `ac8ca1e58a33b0f3ab9cc7b15f9e8160252c9dd43e09b0d47c08a5e6538b74a1` 与发布清单一致；包内 `VERSION.txt` 为桌面/browser-assist/xy-doctor `0.1.0`、`tag build-win-wp3-20270102b`、提交 `361d81d...`；包内 23 项 SHA-256 通过 |
| 真机环境 | Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，PowerShell 5.1.19041.7940，WebView2 Runtime `present` |
| 默认全量运行 | `report-0.1.0-20270102-142647.zip`，`run_id=20270102-142647-df44fe46`，`requested_scenario=all`，`performance=false`，`result=PASS`，耗时 26233 ms；顶层 77 个步骤全部 `pass` |
| 场景结果 | `startup/reader/discover-shelf/search-switch/import-source-cover/webview2/low-memory` 7 个场景全部 `pass`；`fixture_port=63052`；`reader` 打开/翻页/主题/字号/窗口尺寸/滚动模式通过；`discover-shelf` 发现/书架投影/列数断点通过 |
| 本地夹具与 WebView2 | `search-switch` 完成夹具搜索（18 ms）、换源候选（40 ms）/确认（30 ms）、暂停/继续/停止；`import-source-cover` 实际 HTTP 抓取封面（40 ms，68 字节 PNG）并登记缓存；`webview2` sidecar 版本 `browser-assist 0.1.0`（106 ms），本地页执行返回 `XINGYUE_WEBVIEW2_OK`（3051 ms） |
| 截图候选 | `screenshots`：`baseline_state=pending`，`candidate_count=12`，`comparison_count=12`，`diff_count=0`；`shelf/discover/search` × `default/1050×660/720×520/520×480` 全部 `pass`；全部记录 `scale_percent=125`、`theme=paper`、`font_scale=1`；默认/1050×660 物理 1313/1312×825、720×520 为 900×650、520×480 为 650×600；差异清单 12 项均为 `baseline_pending`（`diff_ratio=null`、阈值 `0.01`），未生成差异图 |
| 诊断数据 | `xy-doctor` 六项只读诊断全部 `pass`：schema v11、迁移 11/11、待迁移 0、表 23、`read_only=true`；路径脱敏为 `<data-dir>`/`<test-pack>`/`<test-root>` |
| 隐私检查 | 原始报告 zip 及解压文件未含 `C:\Users`、AppData、cookie、token 或真实书源 URL/规则正文 |
| 证据 | `docs/test/evidence/windows-real-test-wp3-20270102/`（原始 report zip、`all/` 解压报告与日志采样、截图候选/清单/差异清单、`README.md`） |
| 性能修复构建 | 标签 `build-win-wp3-20270102c`（提交 `ef51e6033aeec390e9857fab9ea4894f2b5d7b12`），`windows-build #25` 成功；测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`（22,168,663 字节，SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`） |
| 性能采样真机复验 | `report-0.1.0-20270102-152234.zip`（`run_id=20270102-152234-55d9bf34`，SHA-256 `1fc381f049509ea63972f5a5f356ec9d5e3148706e85ac3bb90fca170d925a31`），`-Scenario all -Perf -Repeat 5`，`result=PASS`，耗时 64318 ms；`startup/reader/discover-shelf/search-switch/import-source-cover/webview2/low-memory` 及全部 `sample_1..5` 通过，无 `report_log_result_mismatch`/`switch_candidates_empty` |
| 性能指标（perf，n=5） | `startup_to_window` p50=300.9/p95=341 ms；`reader_page_turn` p50=0/p95=0 ms（原始 0.023–0.028 ms）；`reader_theme_apply` p50=3/p95=3.1 ms；`discover_load` p50=0.4/p95=0.6 ms；`shelf_projection` p50=2.2/p95=3.3 ms；`search_first_result` p50=12.6/p95=21.8 ms；`switch_round` p50=44.7/p95=45.3 ms；`webview_js_roundtrip` p50=3049.2/p95=3063.1 ms；仅记录实测，不宣称阈值达标 |
| 性能复验诊断与截图 | `doctor/env.txt` 的 `want_dir_env` 为 `<data-dir>\startup\sample-05`（环境变量恢复修复生效）；12 张截图候选全部成功后 `baseline_state=pending`，12 项比较仍为 `baseline_pending`；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/` |

**WP3 验证边界**：本次通过覆盖本地 HTTP 夹具搜索/换源/暂停继续停止、封面 HTTP 缓存、WebView2 本地页、高 DPI 125% 下截图候选、`-Perf -Repeat 5` 性能采样与 `xy-doctor` 诊断；不代表 `external-smoke`/`external-stress`、截图基线比对、`reader` 截图、搜索页 ListView 78px 行高断言、多客户端并发压测或真实第三方书源/登录验证码已通过，亦不声明性能阈值达标。已知缺口与偏差见 §7.4，均未清零，不将 WP3 表述为所有验收项全部完成。

### 7.6 证据路径与回写

- WP3 代码/脚本提交：`f1c4ae6`（夹具/WebView2/截图与外部场景）、`361d81d`（截图窗口枚举、DPI 感知与每窗口缩放记录修复）；
- 平台测试稳定性修复：`1f7e2af`，见 `XY-IMPL-108`；
- WP3 性能修复提交：`ef51e60`；最新 Windows 构建：标签 `build-win-wp3-20270102c`，测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`（SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`）；
- WP3 真机证据：`docs/test/evidence/windows-real-test-wp3-20270102/`（`report-0.1.0-20270102-142647.zip`、`all/report.json`、`all/screenshots/manifest.json`、`all/screenshots/diff-list.json`、`all/screenshots/candidates/`、`all/scenarios/`、`all/log-samples/`、`all/doctor/`、`perf-failed-20270102-145113/`、`perf-pass-20270102-152234/`、`README.md`）；性能采样失败修复与通过复验见 `XY-IMPL-109`；
- 相关文档：`XY-PLAN-038 v1.0` §3.4/§4/§8/§10（WP4 收口后归档至 `docs/archive/plan/XY-PLAN-038_Windows真机测试自动化与一键测试包方案_v1.0.md`）、`XY-RUNBOOK-001 v0.4` §10.7、总索引当前状态与计划/实现记录入口。

## 8. WP4 收口与覆盖矩阵（2027-01-02）

### 8.1 最新构建与真机证据确认

| 项 | 结果 |
|---|---|
| 最新代码承载构建 | 标签 `build-win-wp3-20270102c`，提交 `ef51e6033aeec390e9857fab9ea4894f2b5d7b12`，`windows-build #25` 成功；测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`，22,168,663 字节，外层 SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`；包内 `VERSION.txt` 为 desktop/browser-assist/xy-doctor `0.1.0`、`commit ef51e60...`、`tag build-win-wp3-20270102c`，包内 `SHA256.txt` 23 项在校验步骤 `pack_hash` 通过 |
| WP4 是否需要再次触发构建 | 核对 `ef51e60..1cf18d8` 仅包含文档、归档与 `tools/doc_gate.py` 改动，桌面/自测/脚本/夹具/Cargo 均未变化；因此 **以 `build-win-wp3-20270102c` 作为最新代码承载测试包**，不重复触发同二进制构建。若后续修改应用、测试脚本或夹具，必须重新触发 `build-win-*` 并重新真机复验 |
| 真机环境 | Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，PowerShell 5.1.19041.7940，WebView2 Runtime `present` |
| 默认全量证据 | `report-0.1.0-20270102-142647.zip`，`-Scenario all`，`PASS`，26233 ms；7 个场景与 12 张截图候选全部通过；证据 `docs/test/evidence/windows-real-test-wp3-20270102/all/` 与原始 zip |
| 性能采样证据 | `report-0.1.0-20270102-152234.zip`，`-Scenario all -Perf -Repeat 5`，`PASS`，64318 ms；7 个场景及 `sample_1..5` 全部通过，8 项性能指标各 5 个样本；证据 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/` |
| 外部场景 | 无用户提供的本地真实书源 corpus，`external-smoke`/`external-stress` 未运行；按计划为可选项，仅保留参数/脱敏/失败分类实现与未验状态，不写成通过 |
| 证据隐私 | 归档报告与解压文件未含 `C:\Users`、AppData、cookie、token 或真实书源 URL/规则正文；无真实书源地址/规则正文/完整用户路径 |

### 8.2 WP4 覆盖矩阵（状态：`closed` / `partial` / `manual` / `not-covered`）

| 任务/来源 | 本计划覆盖方式与证据 | WP4 状态 | 剩余归属/说明 |
|---|---|---|---|
| `XY-PLAN-030/032` P6-03 真机交互 | Windows 10 真机 `search-switch`（夹具搜索、换源候选/确认、暂停/继续/停止）与 `low-memory`、`reader`、`discover-shelf` 场景通过；默认 `all` 与 `-Perf -Repeat 5` 两份报告均为 PASS，日志/报告/截图候选已归档 | `closed`（本地夹具/真机交互范围） | 真实外网站点体验仍由 `external-*` 或人工项补证；本计划不将其写成真实外网通过 |
| `XY-PLAN-030/032` P6-02 真实外网/低配/长窗口 | `low-memory` 冒烟在真机通过；`external-smoke`/`external-stress` 未运行（无本地 corpus）；性能阈值未冻结 | `partial` | 保留 `XY-PLAN-030`/`XY-PLAN-032`；需用户本地 corpus 与网络显式运行 `external-*` 后补证，阈值仍由 030/032 评审冻结 |
| `XY-PLAN-030/032` P6-06 基准 P50/P95 | `-Perf -Repeat 5` 产出 8 项 UI/操作侧指标各 5 个样本（P50/P95 见 §7.5）；引擎微基准不在本计划范围 | `partial` | UI/操作侧指标已采集；引擎微基准仍由原基准工具与 030/032 原有证据补齐，阈值不宣称达标 |
| `XY-PLAN-032` P6-04 同步桥/DB/启动线程 | 本计划不覆盖（代码/线程治理） | `not-covered` | 继续由 `XY-PLAN-032` 跟踪 |
| `XY-PLAN-032` P6-05 JS `java.ajax` Check gate | 本计划不覆盖（功能/门禁实现） | `not-covered` | 继续由 `XY-PLAN-032` 跟踪 |
| `XY-PLAN-033` WebView2/真实书源 | `webview2` 真机加载本地 HTML，`browser-assist 0.1.0` 版本校验通过，JS 回传 `XINGYUE_WEBVIEW2_OK`；真实站点兼容性未运行 | `partial` | 本地 sidecar/JS 桥自动部分可关闭；真实书源规则/站点兼容性需 `external-smoke` 或人工证据补证，仍归 `XY-PLAN-033` |
| `XY-PLAN-034` 阅读页/页面改版 | `reader` 真机步骤 `host_open/reader_prepare/reader_open/reader_layout_ready/reader_page_turn/reader_theme_apply/reader_theme_restore/reader_font_scale(22px)/reader_resize(640×480)/reader_scroll_mode` 全部通过；12 张候选图 high-DPI 125% 采集通过；截图基线 `pending`；`reader` 窗口截图 `skip: reader_window_driver_pending`；高 DPI/字体观感未人工确认 | `partial` | 自动断言与候选图可复核；需人工确认截图基线与高 DPI/字体观感；`reader` 窗口驱动截图、计划 §3.3/§3.8 的 `720×520` reader 测试口径及隐藏页眉页脚恢复入口自动断言未实现，保留在 `XY-PLAN-034` 后续项（不得写成已验） |
| `XY-PLAN-035/036` 虚拟化、搜索行高、性能阈值 | `discover-shelf` 真机通过发现/书架投影及 `520`/宽屏列数断点，`shelf_projection`/`discover_load` 指标已采样；12 张截图候选通过（含 520×480）；搜索页 `ListView` 固定 78px 行高自动断言与专属结果截图未实现，`discover-shelf` 的卡片/列表切换未做可见窗口交互驱动；性能阈值未冻结 | `partial` | 保留 `XY-PLAN-035`/`XY-PLAN-036`；搜索 78px 断言/专属截图、可见窗口卡片/列表切换与 520×480 最小宽度口径偏差由后续任务补齐；性能阈值由 030/032 或相关计划评审冻结 |
| 最新 Windows 包重建 | `build-win-wp3-20270102c` 标签、commit、包内 `VERSION.txt`/`SHA256.txt` 与外层 SHA-256 已核对；WP4 前无功能代码改写 | `closed` | 后续任何应用/脚本/夹具改动必须重新触发 Windows 构建并真机复验 |
| 文件行数告警、UI 规模告警、编译警告 | 本计划不覆盖 | `not-covered` | 独立技术债，后续单独立项或维护批次处理 |

### 8.3 人工项与未验归属

- `manual`：截图基线人工确认（`baseline_state=pending`，12 项 `baseline_pending`）、高 DPI/字体观感、真实外网登录/验证码/站点兼容性确认；报告中均列为 `manual_items` 或边界说明，不自动写成通过。
- `not-covered`：`P6-04`、`P6-05`、真实第三方书源规则兼容、多客户端并发会话压测、文件规模/UI 规模/编译警告技术债；分别保留在 `XY-PLAN-032`、`XY-PLAN-033`、`XY-PLAN-030/032` 与后续技术债批次。
- **性能阈值**：只记录真机实测值，不冻结阈值、不宣称达标；阈值冻结仍由 `XY-PLAN-030/032` 评审。

### 8.4 WP4 核对时发现并登记的文档/实现口径偏差

1. **`reader` 场景口径**：原计划 §3.3/§3.8 写 `reader` 覆盖 `720×520` 与隐藏页眉页脚后的恢复入口；实际自测 `reader_resize` 使用 `640×480`，且未对页眉页脚隐藏后的恢复入口做自动断言（仅验证 Host 状态与步骤）。本记录按事实标为 `partial`，未修改既有代码，不把 720×520/恢复入口写成已自动通过。
2. **`discover-shelf` 交互口径**：原计划 §3.3 写卡片/列表切换；实际自测验证 `shelf_columns`/`explore_columns` 断点和投影，截图覆盖页面壳，但未做可见窗口的卡片/列表切换交互断言；标为 `partial` 并保留后续补齐。
3. **搜索页行高**：原计划 §3.3/§3.8 的 `ListView` 78px 行高自动断言与专属结果截图仍未实现；现有搜索页候选图仅页面壳，已在本记录与证据 README 保留未验。
4. **520×480 最小宽度**：实际在 125% 下采集到 520×480 客户区，但低于 `app.slint` 声明的 `min-width: 720px`；作为口径偏差待评审，不将 520×480 当作正式支持窗口证明。
5. **性能模式日志归档**：性能报告场景目录只保留最后一次样本（`sample-05`）的场景报告/日志，`sample_1..5` 结果通过聚合 `summary.txt` 和 `metrics.samples` 复核；已写入 `XY-IMPL-109` 与证据 README。

### 8.5 WP4 文档与归档动作

- 已归档计划：`docs/archive/plan/XY-PLAN-038_Windows真机测试自动化与一键测试包方案_v1.0.md`（原 `docs/plan/`，归档登记见 `docs/archive/README.md`）。
- 已更新关联计划状态：`XY-PLAN-030`、`XY-PLAN-032`、`XY-PLAN-033`、`XY-PLAN-034`、`XY-PLAN-035`、`XY-PLAN-036`（仅按证据关闭/保留未验项，不改写历史实施记录正文）。
- 已更新 `XY-RUNBOOK-001 §10.7`、证据 README 与 `00-项目文档总索引.md`；计划入口改为本实施记录摘要。
- 本计划不关闭 P6-04、P6-05 与技术债；未验项不得由 WP4 收口自动改写为通过。
