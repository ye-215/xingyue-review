# XY-IMPL-113：WP4 后搜索页 ListView 行高断言与专属结果截图实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-113 |
| 日期 | 2027-01-02 |
| 状态 | **已完成**：已实现 `--self-test search-results --window` 可见窗口搜索验证、固定行高 token/断言与专属结果截图采集；`ci #159`、`windows-build #31` 成功；Windows 10 真机默认 `all` 复验 `PASS`（`report-0.1.0-20270102-195635.zip`），`search-results-ui/*` 7 项全通过，专属候选图生成，16/16 冻结基线比较 `pass`、`diff_count=0`，证据归档至 `docs/test/evidence/windows-real-test-wp4-search-results-20270102/` |
| 关联 | `XY-PLAN-034 §13/§17`、`XY-PLAN-035` WP4 核对、`XY-IMPL-106 §8`、`XY-IMPL-111`、`XY-IMPL-112`、`XY-PLAN-038`（已归档） |
| 约束 | 不新增 `SearchUi` 公共属性、不改 Route/Overlay/业务状态机、不新增依赖与数据库 schema；`-NoScreenshots` 时不执行搜索窗口补验；不把保留项写成通过 |

## 1. 目标与范围

关闭 `XY-PLAN-034 §13` / `XY-PLAN-035` WP4 核对保留项中的 **搜索页 `ListView` 固定 78px 行高自动断言与带真实搜索结果的专属候选截图**：

1. 在可见窗口中用本地 HTTP 夹具书源执行真实搜索“星阅”，等待异步收敛后断言搜索路由、查询词、结果状态、首条夹具结果与结果项；
2. 读取运行时 `Theme.search-result-row-height == 78`，确认搜索页 `ListView` 结果项绑定该只读布局 token；
3. 采集专属候选图 `screenshots/candidates/search-results/search-results-default.png` 并纳入顶层 `search-results-ui/*` 步骤汇总；
4. 保持原 `search` 页面壳 4 张候选图仍由 `--self-test startup` 采集并与 16 张冻结基线比较，不变更其他页面行为或基线。

不在本次范围：高 DPI/字体人工观感、520×480 最小宽度口径评审、`external-*`、性能阈值冻结、多客户端并发压测。

## 2. 改动内容

### 2.1 布局 token 与 Slint 绑定

- `apps/reader-desktop/ui/theme.slint`：新增只读布局 token `out property <length> search-result-row-height: 78px;`（注意：实施前方案曾写为 `<int> 78` + `* 1px`，实际实现收敛为 `<length> 78px`）。
- `apps/reader-desktop/ui/pages/SearchPage.slint`：`ListView` 结果项高度改为 `height: Theme.search-result-row-height;`，视觉与 78px 固定行高不变。
- `apps/reader-desktop/ui/app.slint`：增加 `export { Theme }` 供 Rust 自测读取运行时 token；不新增 `SearchUi` 公共属性，不改 Binder/业务状态机/路由。

### 2.2 窗口自测 `--self-test search-results --window`

- `apps/reader-desktop/src/composition/self_test.rs`
  - `SCENARIOS` 长度 10，加入内部场景名 `search-results`（仅内部 `--window` 参数，不加入脚本公开 `-Scenario` 枚举）；
  - 新增 `schedule_window_search_results_exit`，复用 `begin_window_discover_shelf_run` / `finish_window_discover_shelf_run`：隔离数据目录预置 1050×660、route=2 的 `window-state.conf`，导入测试包内 `XINGYUE_TEST_FIXTURE_SOURCE_FILE` 本地 HTTP 夹具书源并设置直连，经既有 `SearchUi` 查询与 `run-search` 回调搜索“星阅”；
  - 等待结果收敛后断言：搜索路由与查询词、`search_state` 为 `ready/partial`、结果非空且首条为“星阅示例书”、作者/副标题非空、运行时 `Theme.search-result-row-height == 78`；步骤写入 `search-results-ui/*`；
  - 导入 `SearchUi, Theme`；正常启动与既有 headless 场景不变。
- `apps/reader-desktop/src/main.rs`：`window_selftest` 匹配含 `"search-results"`；timer match 新增 `search-results` 分支。

### 2.3 截图脚本与候选采集

- `tools/windows-real-test/scripts/run-win-test.ps1`
  - 新增 `$script:SearchResultsUiFailed` 与 `Invoke-SearchResultsWindowTest`：以独立数据/报告目录 `screenshot-report/search-results` 启动 `xingyue-reader-desktop.exe --self-test search-results --window`，把子报告步骤映射为顶层 `search-results-ui/<step>` 并追加 `process_exit`（含 `process_exit`，共 7 项），失败时设置 failure category `search_results_ui_failed` 并使整体失败；
  - `-Scenario all` 与 `search-switch` 在原有页面候选采集完成后执行该独立进程，采集 `screenshots/candidates/search-results/search-results-default.png`；原 `search` 页面壳 4 张候选仍用 `--self-test startup` 采集并与基线比较；
  - 每个 `SetWindowClientLogicalSize` 后补 `Start-Sleep -Milliseconds 500` 等待重绘，再采集尺寸切换后的截图（解决旧基线瞬态帧问题，详见 §3.2）。
- `tools/windows-real-test/README.txt`：同步搜索结果窗口补验、候选路径与 `-NoScreenshots` 跳过说明（已随实现提交）。
- `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md`：§17 实施前方案、问题记录与最终验证结果；§13 进展补充搜索缺口关闭。
- `docs/plan/XY-PLAN-035_搜索发现与桌面UI交互流畅度优化方案_v1.0.md`：头部状态同步 §17 已实施并真机通过。
- `00-项目文档总索引.md`：新增本记录、更新最新 Windows 测试包与保留项。

### 2.4 `reader/720x520` 缺陷基线更正

- 首轮真机 `report-0.1.0-20270102-185950.zip`（commit `308ebbc`，测试包 a）中 `search-results-ui/*` 与专属截图已全部通过，但 `reader/720x520` 与冻结基线差异 `0.178381`（步骤 `skip`）；第二轮在脚本补 500 ms 重绘等待（提交 `cc2c8f8`，测试包 b）后仍为同一 `diff_ratio=0.178381` 且候选 SHA-256 与首轮相同。
- 复核确认原冻结基线 `tools/windows-real-test/baseline/screenshots/reader/reader-720x520.png` 是旧脚本尺寸切换后立即截图捕获的未重绘拉伸帧，属于基线缺陷而非应用回归；补等待后的候选与相邻尺寸缩放关系正常。
- 提交 `7b8ada9` 仅替换该 1 张基线为修正候选（134,737 字节，SHA-256 `1317edb903325c38bda7ec625a57a41325d9f0113caa3ef5e7216a4c1a676fba`），其余 15 张基线不变；同时在 `baseline/manifest.json` 的 `note` 与 `baseline/screenshots/README.txt` 登记更正原因与来源；随后以测试包 c 真机复验 `16/16 pass`、`diff_count=0` 后关闭。

## 3. 验证

### 3.1 本地门禁与 GitHub Actions

| 检查 | 结果 |
|---|---|
| 本地门禁 `python3 tools/doc_gate.py` | 通过（`errors=0 warnings=0`） |
| 本地门禁 `python3 tools/ui_gate.py` | 通过（`errors=0 warnings=2`，均为既有规模告警：BookshelfPage 881 行、ReaderPage 1604 行） |
| 本地门禁 `python3 tools/engine_gate.py` | 通过（`errors=0 warnings=13`，均为既有规模告警） |
| Rust 格式 | 根目录 `cargo fmt --all -- --check` 与 `apps/reader-desktop` 独立 workspace `cargo fmt -- --check` 均通过（本地仅格式检查，不编译） |
| `git diff --check` | 通过 |
| GitHub Actions 历史提交 | `3cf6012` 后 `ci #156`（run `53285347258`）因桌面壳独立 workspace `cargo fmt -- --check` 失败；`308ebbc` 后 `ci #157`（run `53285575576`）成功；`cc2c8f8` 后 `ci #158`（run `53288471818`）成功；`7b8ada9` 后 `ci #159`（run `53291170247`）成功 |

> 说明：`apps/reader-desktop` 为独立 Cargo workspace，根目录 `cargo fmt --all` 不覆盖其源码；实现后必须同时执行 `(cd apps/reader-desktop && cargo fmt -- --check)`。本记录仅受用户“编译放 GitHub、不在本地编译”约束，不宣称本地执行过 `cargo build/test`。

### 3.2 测试包与真机报告

| 轮次 | 构建/提交 | 测试包 | 报告结果 |
|---|---|---|---|
| a | `build-win-wp4-search-results-20270102a`（`windows-build #29`，commit `308ebbc`） | 23,151,619 字节，SHA-256 `062c853ce7f83ac26cd7c50bea6c22ea27fff996344eae34039ff161aa36bce3` | `report-0.1.0-20270102-185950.zip`（1,663,558 字节，SHA-256 `0f2ea2822c1143d5d82669694576b0d1800aa982996ccf1476b84037f238e20b`，`run_id=20270102-185950-819c146c`）：整体 `PASS`，41,044 ms，104 步骤无 fail，`search-results-ui/*` 7 项与专属截图全 pass；15 张基线 pass、`reader/720x520` `skip`（`diff_ratio=0.178381`）、`search-results/default` `baseline_missing` |
| b | `build-win-wp4-search-results-20270102b`（`windows-build #30`，commit `cc2c8f8`） | 23,151,742 字节，SHA-256 `d5cf75b45514649ae3f4c40fad9b5761ebdeb8a2e067eefa75223e3359336d07` | `report-0.1.0-20270102-192737.zip`（1,663,919 字节，SHA-256 `d34efa830b5e4e7ce5bdf6aca298480f5f5c4492401363814a79da1a6e51659a`，`run_id=20270102-192737-6f20c78e`）：整体 `PASS`，41,872 ms，104 步骤无 fail；`search-results-ui/*` 7 项 pass；`reader/720x520` 仍 `diff_ratio=0.178381`（候选 SHA-256 与首轮相同），确认冻结基线本身有缺陷 |
| c（最终） | `build-win-wp4-search-results-20270102c`（`windows-build #31`，run `53291609368`，commit `7b8ada9`） | 23,131,815 字节，SHA-256 `dc2326c670b3d601a5efd81f34eaaa03684bdc5a18c32296a10ab497b571d55b` | `report-0.1.0-20270102-195635.zip`（1,691,255 字节，SHA-256 `7b1a50818ee2213792cb9a69cbf2ddcd0484051b72314d7b7fa0020b12eeff18`，`run_id=20270102-195635-055e7bea`）：`PASS`，40,984 ms，103/103 步骤 `pass`（无 `skip`），7 场景全部通过，`pack_hash` 39 项通过，`fixture_port=57689`，Windows 10 NT 10.0.19045 x86_64、缩放 125%、WebView2 `present` |

### 3.3 最终报告核对（测试包 c）

| 检查 | 结果 |
|---|---|
| `search-results-ui/*` | 7 项全部 `pass`：`window_created`（316 ms）、`search_window_open`、`search_results_ready`、`search_result_row_height`、`search_result_present`、`screenshots/search-results/default`（1468 ms）、`process_exit`（5977 ms）；无 `search_results_ui_failed` |
| 搜索数据与断言 | 搜索词“星阅”，`search_state=ready/partial`，结果非空，首条“星阅示例书”及作者/副标题非空；运行时 `Theme.search-result-row-height == 78`（`out property <length> ... 78px`） |
| 专属候选图 | `all/screenshots/candidates/search-results/search-results-default.png`，SHA-256 `9f1890a230d3944bf23b47ec87ce8b5fcf87f55a34b8f2212eb9d920766d2721`；画面显示搜索词、1 条结果与“星阅示例书 / 星阅 / 星阅夹具源 · text” |
| 截图比较 | `baseline_state=active`，`candidate_count=17`，`comparison_count=17`，`diff_count=0`；16 条 `pass`（`diff_ratio` 均 ≤ `5.1e-05`；其中 `search/1050x660` 1.8e-05、`search/520x480` 5.1e-05，为 20 像素微小差异，均在阈值内）；`search-results/default` 为预期 `baseline_missing` |
| 基线更正验证 | `reader/reader-720x520.png` 候选与包内更正基线逐字节一致（SHA-256 `1317edb903325c38bda7ec625a57a41325d9f0113caa3ef5e7216a4c1a676fba`），比较 `pass`、`diff_ratio=0`；其余 15 张基线未变；`reader-ui/*` 与 7 个场景全部 `pass` |
| 证据归档 | `docs/test/evidence/windows-real-test-wp4-search-results-20270102/`（最终原始报告、解压聚合报告/17 张候选图/差异清单/日志样本、README 及两份基线更正前原始报告） |

## 4. 文档缺口与口径反馈

1. **实施前方案 token 类型与实现不一致**：`XY-PLAN-034 §17` 原写 `<int> search-result-row-height: 78` 并 `* 1px`，实际采用 `<length> 78px`；已按实现回写文档，避免后续维护误按整数 token 读取。
2. **桌面壳独立 workspace 格式检查遗漏**：根目录 `cargo fmt --all` 不覆盖 `apps/reader-desktop`，提交 `3cf6012` 后 CI `#156` 因此失败；已在 `308ebbc` 修复，后续需固定同时运行两处格式检查（CI 已有独立步骤：`308ebbc` 后 `ci #157` 通过）。
3. **“报告整体 PASS”不等于“截图比较无跳过”**：首轮/二轮报告顶层均为 `PASS`，但 `screenshots_diff/reader/720x520` 实际为 `skip`（`diff_ratio=0.178381`），仅查看顶层结果容易漏掉基线差异；本次通过 `report.json` 顶层步骤与 `screenshots/diff-list.json` 双重复核发现并闭环，后续验收应同时检查非 `pass` 步骤与 `diff-list`。
4. **测试包基线缺陷处理口径**：基线文件本身错误时，仅补重绘等待会造成“候选与坏基线永远不一致”；本次先以两轮真机定位根因，再在 manifest/README 登记缺陷来源后仅更正该 1 张基线，并以第三轮真机 `16/16 pass` 闭环，未静默覆盖基线。
5. **步骤数从 104 变为 103**：前两轮含 `screenshots_diff/reader/720x520` 的 `skip` 步骤，最终基线更正后该差异步骤消失，故最终 103 步全部 `pass`；不是漏测，`pack_hash` 仍为 39 项通过。
6. **证据归档体积**：为追溯基线缺陷来源，将首/二轮原始报告保留在 `baseline-correction/`；仓库体积随之增加约 3.3 MB，仅保留必要原始 zip，未复制其完整解压内容。

## 5. 未验项与保留边界

- 搜索页 `ListView` 78px 行高自动断言与真实搜索结果专属截图缺口已关闭，证据见 `docs/test/evidence/windows-real-test-wp4-search-results-20270102/`。
- 以下保留项不写成通过：高 DPI 125%/150% 与系统字体回退观感人工确认、520×480 低于声明 `min-width: 720px` 的口径偏差评审、`external-smoke`/`external-stress`（无本地真实书源 corpus）、性能阈值冻结、多客户端并发压测。
- 本次真机为默认 `all`（不含 `-Perf`），不宣称性能阈值达标；`manual_items` 中的差异截图人工确认与真实外网确认仍保留。
