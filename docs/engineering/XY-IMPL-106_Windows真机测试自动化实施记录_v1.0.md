# XY-IMPL-106：Windows 真机测试自动化实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-106 |
| 日期 | 2027-01-01 |
| 状态 | WP1 完成（Windows 构建与真机 startup 均通过）；WP2–WP4 未实施 |
| 关联 | `XY-PLAN-038 v1.0`、`XY-ENG-002 v2.2`、`XY-ENG-001 v2.1`、`XY-RUNBOOK-001 v0.4` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，WP1 实施前 HEAD `cdb7caa` |
| 实现提交 | `308a285`（WP1 测试包骨架）、`eeac9d3`（测试包根目录与性能默认采样修复）；文档提交 `d9757d9`、`60f27ad` 及本记录回写提交 |

## 1. 范围

按 `XY-PLAN-038 v1.0` 仅实施 **WP1 最小测试包与脚本**：

- `tools/windows-real-test/` 新增可随 Windows 构建打包的测试脚本、命令包装、操作说明、夹具结构占位和截图基线占位；
- `.github/workflows/windows-build.yml` 增加 `xy-doctor` release 构建，并组装、校验、上传 `xingyue-windows-test-pack-<tag>.zip` artifact 与 prerelease 资产；
- WP1 脚本仅通过现有 `XINGYUE_DATA_DIR` 等环境变量驱动应用，**不引入** `--self-test` 参数、不改应用代码、不改 UI/Route/Overlay/`XY-SPEC-003`、不改 Cargo 依赖。

不包含（后续 WP）：WP2 应用自测入口与 `report.json` 检查点/全场景、WP3 本地 HTTP 夹具/WebView2 页面/截图基线与外部冒烟、WP4 最新 Windows 真机全量验收与计划归档；P6-04/P6-05、文件规模/编译警告等技术债仍按原计划跟踪。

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
