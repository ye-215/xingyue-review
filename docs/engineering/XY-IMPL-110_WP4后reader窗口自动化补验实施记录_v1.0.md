# XY-IMPL-110：WP4 后 reader 窗口自动化补验实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-110 |
| 日期 | 2027-01-02 |
| 状态 | 代码、截图脚本、测试包已落盘并通过 GitHub Actions CI 与 Windows 构建；Windows 10 真机默认 `all` 复验 `PASS`（`report-0.1.0-20270102-165727.zip`），`reader-ui/*` 与 16 张截图候选通过，证据已归档至 `docs/test/evidence/windows-real-test-wp4-reader-20270102/`；文档门禁通过 |
| 关联 | `XY-PLAN-034 §13/§14`、`XY-IMPL-106 §8`、`XY-PLAN-038`（已归档）、`XY-DOC-000 v1.0` |
| 约束 | 仅补 `reader` 窗口自动化缺口；不改正常启动语义、不新增 Slint 公共属性、不改 Route/Overlay、不改依赖与数据库 schema |

## 1. 目标与范围

补齐 `XY-IMPL-106 §8` / `XY-PLAN-034 §13` 保留的 `reader` 三项自动缺口：

1. `reader` 页窗口驱动截图（原 `skip: reader_window_driver_pending`）；
2. `720×520` / `640×480` 显式视口重排断言（原 headless `reader` 仅覆盖 `640×480` 窗口尺寸）；
3. 隐藏页眉页脚后的恢复状态断言（原未做自动断言）。

不在本次范围：`discover-shelf` 可见窗口卡片/列表切换交互驱动、搜索页 `ListView` 78px 行高断言与专属结果截图、`external-smoke`/`external-stress`、截图基线人工确认、高 DPI/字体观感人工项与 520×480 最小宽度口径评审。

## 2. 改动内容

### 2.1 桌面端内置自测（`--self-test reader --window`）

- `apps/reader-desktop/src/composition/self_test.rs`
  - `SelfTestOptions` 新增 `window: bool`，`parse_args` 支持内部参数 `--window`。
  - 新增 `schedule_window_reader_exit`：每 100ms 轮询，等待 `Route::Reader` 且阅读器 `Ready` 且 `page_count() > 0`（8s 超时写 `reader_open_timeout` 失败步骤）；就绪后写入步骤：`window_created`、`reader_window_open`（路由与窗口当前路由、content/layout/page_count）、`reader_chrome_restore`（初始 `reader_chrome_visible=false`，调用 `toggle-reader-chrome` 后为 `true`（隐藏页眉页脚），再调用恢复为 `false`，并同时核对窗口属性与 `AppState`）、`reader_viewport_720x520` 与 `reader_viewport_640x480`（调用 `host.update_reader_viewport` 并断言 content/layout/page_count）；随后恢复保存的原视口，写报告并 flush。
  - 报告写出后按 `XINGYUE_TEST_WINDOW_HOLD_MS` 保持窗口（上限 15s）供截图脚本采集；无 hold 立即退出。
- `apps/reader-desktop/src/main.rs`
  - `ensure_sample_book()` 后通过 `bookshelf_mut().load()` 获取示例书 id。
  - 仅当 `reader` 且 `--window` 时调用现有 `open_reading_async(ReaderOpenTarget::Resume(&book_id), false, ...)` 进入阅读页并调度 `schedule_window_reader_exit`；该组合不走 headless `run_headless`，`startup` 与其他场景行为不变。
- 说明：`reader_chrome_restore` 通过既有 `toggle-reader-chrome` 回调断言隐藏/恢复状态（阅读页恢复入口使用同一回调）；不新增 Slint 公共属性，不包含指针命中测试与视觉人工确认。

### 2.2 Windows 真机测试脚本

`tools/windows-real-test/scripts/run-win-test.ps1`：

- `all` 截图页面由 `shelf/discover/search` 扩为 `shelf/discover/search/reader`；`reader` 场景启用 `reader` 截图页面，移除 `reader_window_driver_pending` 跳过步骤；`routeMap` 增加 `reader = 0`（由自测链路打开示例书切路由）。
- `reader` 页面以 `--self-test reader --window --report-dir ... --data-dir ...` 启动，窗口保持时间 `XINGYUE_TEST_WINDOW_HOLD_MS=5000`；其他页面仍使用 `--self-test startup` 启动。
- 采集前等待 `screenshot-report/reader/report.json`（最多 10s），并做最多 10 次、间隔 100ms 的解析重试，避免读到半写文件；把子报告 steps 逐项加入顶层 `reader-ui/<step>`，子报告 `result != pass` 或缺失报告（`reader-ui/report`）记失败。
- 进程结束后记录 `reader-ui/process_exit`（退出码 0 通过，非 0 或无法取得退出码失败）；任一 `reader-ui/*` 失败置顶层失败，`failure_category=reader_ui_failed`。
- `tools/windows-real-test/README.txt`：补充 reader 窗口补验行为与 `-NoScreenshots` 边界，移除“reader 窗口驱动截图尚未实现”的旧说明。

### 2.3 计划文档

- `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md §14`：在实现前登记方案、边界与验证口径；实现后将报告路径口径修正为 `screenshot-report/reader/report.json` 与 `reader-ui/*`，并注明编译/测试交由 GitHub Actions 执行。

## 3. 验证

| 检查 | 结果 |
|---|---|
| 本地门禁 `python3 tools/doc_gate.py` | 通过（`errors=0 warnings=0`） |
| 本地门禁 `python3 tools/ui_gate.py` | 通过（`errors=0 warnings=2`，均为既有规模告警） |
| 本地门禁 `python3 tools/engine_gate.py` | 通过（`errors=0 warnings=13`，均为既有规模告警） |
| `cargo fmt --all -- --check`（桌面独立 workspace） | 通过（提交前已格式化） |
| `git diff --check` | 通过 |
| GitHub Actions `ci #151`（commit `262b30e`，run `53272300747`） | 成功（2m52s；Rust 编译/单测/门禁通过） |
| GitHub Actions `ci #152`（commit `252aeb0`，run `53272714422`） | 成功（6m58s；含截图脚本解析重试改动后的全量 CI） |
| GitHub Actions `windows-build #26`（tag `build-win-wp4-reader-20270102a`，commit `252aeb0`，run `53272726243`） | 成功（19m10s） |
| 新测试包 | `xingyue-windows-test-pack-build-win-wp4-reader-20270102a.zip`，22,178,152 字节，外层 SHA-256 `5e271a4dbef2fab42712dac4d576fad5a2f4483853017168e759329ab77afa26`；包内 `VERSION.txt` 为 desktop/browser-assist/xy-doctor `0.1.0`、`commit 252aeb0df06268fe983c9c1ced29ec90747da954`、`tag build-win-wp4-reader-20270102a`；包内 `SHA256.txt` 23 项，抽查包含 `--self-test reader --window`、解析重试与新版 README |
| Windows 真机默认 `all`（`build-win-wp4-reader-20270102a`，`report-0.1.0-20270102-165727.zip`，`run_id=20270102-165727-f9c46d68`，报告 zip SHA-256 `3913352732b1b8f0fb6de3188de11f0471259dd33357c5627ec664a599655118`） | `PASS`（33,470 ms，7 场景全部通过）；`reader-ui/window_created`(280ms)、`reader_window_open`、`reader_chrome_restore`、`reader_viewport_720x520`、`reader_viewport_640x480`、`process_exit`(退出码 0) 全部通过；`screenshots/reader` 4 张候选全部采集成功；总候选 16 张，`baseline_state=pending`；证据 `docs/test/evidence/windows-real-test-wp4-reader-20270102/` |

本机未执行 Xvfb 实跑与本地 `cargo build`（按用户要求编译相关统一放 GitHub Actions）；Windows 真机运行已完成，聚合报告、`reader-ui/*` 步骤、`reader` 4 张候选截图（含人工复核 `reader-1050x660.png` 确为阅读页）与场景日志已归档至 `docs/test/evidence/windows-real-test-wp4-reader-20270102/`。

## 4. 文档缺口与口径反馈

1. `XY-IMPL-106 §8` 已如实登记 `reader` 窗口截图、`720×520` 口径与恢复入口断言缺失；本次按 `XY-PLAN-034 §14` 补齐实现，但真机报告归档前不修改 `§13` 的 `partial` 状态。
2. 旧 `tools/windows-real-test/README.txt` 仍写“reader 页窗口驱动截图尚未实现”，与本次实现冲突，已同步更新并明确 `-NoScreenshots` 时不执行 reader 窗口补验。
3. `00-项目文档总索引.md` 的“最新 Windows 交付包”行停留在 `507a167`，落后于实际使用的 `build-win-wp3-20270102c`；本次更新为 `build-win-wp4-reader-20270102a`（commit `252aeb0`）。
4. `XY-PLAN-034 §14` 原先把子报告路径写成 `screenshots/reader`，实际为 `screenshot-report/reader/report.json`、候选图在 `screenshots/candidates/reader/`，已修正。
5. `reader` 窗口补验依赖截图采集阶段（`all` 或 `reader` 且未使用 `-NoScreenshots`）；`-NoScreenshots` 时仍走原 headless `reader` 场景，不产生 `reader-ui/*` 步骤。

## 5. 未验项与保留边界

- 本次测试包已在 Windows 10 真机完成默认 `all` 运行并 `PASS`；`XY-PLAN-034 §13` 中 `reader` 窗口驱动截图、`720×520`/`640×480` 显式视口与隐藏/恢复页眉页脚状态三项缺口已由本节实现与真机证据关闭，其余保留项（基线、高 DPI/字体、520×480 口径、discover-shelf 切换、搜索 78px、external-*、性能阈值）仍为未验/待评审，`XY-PLAN-034` 整体状态不写成全部通过。
- `520×480` 仍低于 `app.slint` 声明的 `min-width: 720px`，按 `min_window_clamped` 跳过，不视为正式支持尺寸。
- 截图基线仍为 `pending`（人工确认）；高 DPI 125%/150%、系统字体回退观感、真实外网登录/验证码为人工项。
- `discover-shelf` 可见窗口卡片/列表切换、搜索页 78px 行高自动断言与专属结果截图、`external-smoke`/`external-stress`（需用户本地 corpus）继续保留在 `XY-PLAN-034/035/036` 与原计划中；性能阈值未冻结。
