# XY-IMPL-112：WP4 后 discover-shelf 可见窗口切换交互补验实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-112 |
| 日期 | 2027-01-02 |
| 状态 | **已完成**：已实现 `--self-test discover-shelf --window` 可见窗口驱动、脚本独立进程补验与步骤汇总；`ci #155`、`windows-build #28` 成功；Windows 10 真机默认 `all` 复验 `PASS`（`report-0.1.0-20270102-181641.zip`），`discover-shelf-ui/*` 9 项全通过，16 张基线候选 16/16 `pass`、`diff_count=0`，证据归档至 `docs/test/evidence/windows-real-test-wp4-discover-shelf-20270102/` |
| 关联 | `XY-PLAN-034 §13/§16`、`XY-PLAN-035` WP4 核对、`XY-IMPL-106 §8`、`XY-IMPL-111`、`XY-PLAN-038`（已归档） |
| 约束 | 不新增 Slint 公共属性、不改 Route/Overlay/业务状态机、不新增依赖与数据库 schema；直接调用现有 UI 回调；`-NoScreenshots` 时不执行窗口补验 |

## 1. 目标与范围

关闭 `XY-PLAN-034 §13` / `XY-PLAN-035` WP4 核对保留项中的 **discover-shelf 可见窗口卡片/列表切换交互驱动**：

1. 在可见窗口中经现有 `ExploreUi` 回调选择示例夹具源、加载 3 本夹具书，驱动发现页书单列表 → 网格 → 列表切换；
2. 返回书架后经现有 `MaintenanceUi.set-maintenance-appearance-show-covers` 回调驱动书架卡片 → 列表 → 卡片切换；
3. 自动断言路由、书籍数量、视图状态、列数、行模型重分行与错误槽为空；
4. 独立进程运行并在截图阶段汇总 `discover-shelf-ui/*` 步骤，不干扰原 `discover` 页面基线候选截图。

不在本次范围：高 DPI/字体人工观感、搜索页 78px 行高断言与专属截图、520×480 最小宽度口径评审、`external-*`、性能阈值冻结。

## 2. 改动内容

### 2.1 窗口自测驱动

- `apps/reader-desktop/src/composition/self_test.rs`
  - 新增 `schedule_window_discover_shelf_exit`：等待发现源入口就绪并选源，等待分类/书单异步加载，依次执行并记录 `window_created`、`discover_window_open`、`discover_list_layout`、`discover_toggle_grid`、`discover_toggle_list`、`shelf_window_open`、`shelf_toggle_list`、`shelf_toggle_cards`；
  - 新增 `explore_rows_match`、`shelf_rows_match`、`expected_explore_columns`、`expected_shelf_columns` 辅助函数，按行模型校验每行列数与总行数，列数期望值复用 `bindings::row_grid` 唯一来源；
  - 失败路径写入 `discover_fixture_ready` 或 `discover_books_loaded` 失败步骤并以退出码 1 退出；成功写出报告后按 `XINGYUE_TEST_WINDOW_HOLD_MS` 保持或立即退出 0。
- `apps/reader-desktop/src/main.rs`
  - 接入 `--self-test discover-shelf --window` 入口：先应用自测数据目录/夹具环境，再经 `ExploreUi.navigate-discover` 进入发现页并挂载窗口自测定时器；
  - 正常启动与既有 headless `discover-shelf` 场景路径不变。

### 2.2 测试脚本与说明

- `tools/windows-real-test/scripts/run-win-test.ps1`
  - 新增 `Invoke-DiscoverShelfWindowTest`：在截图阶段先以独立数据/报告目录启动 `xingyue-reader-desktop.exe --self-test discover-shelf --window`（1050×660、route=13、hold=0、20s 超时）；
  - 将 `discover-shelf-ui/report.json` 的步骤映射为顶层 `discover-shelf-ui/<step>` 并追加 `process_exit`；失败设置 `failure_category=discover_shelf_ui_failed` 并使整体失败；
  - 该独立进程结束后恢复原环境变量继续 `discover` 页面 `startup` 截图采集。
- `tools/windows-real-test/README.txt`：新增 discover-shelf 窗口补验说明，并标注依赖截图采集阶段、`-NoScreenshots` 时跳过。
- `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md`：§16 实施前方案与真机复验结果回写；§13 进展说明补充缺口关闭口径。

### 2.3 CI 编译修复

- 提交 `e72bffc` 后 `ci #154` 在 `desktop-test` 步骤因 3 处 `run.check` 失败闭包只返回 `Err`、无法推导 `Ok` 类型而报 `E0282`；
- 提交 `ea058fe` 为三处闭包补 `Err::<(), &'static str>(...)` 类型标注，后续 `ci #155` 通过。

## 3. 验证

| 检查 | 结果 |
|---|---|
| 本地门禁 `python3 tools/doc_gate.py` | 通过（`errors=0 warnings=0`） |
| 本地门禁 `python3 tools/ui_gate.py` | 通过（`errors=0 warnings=2`，均为既有规模告警） |
| 本地门禁 `python3 tools/engine_gate.py` | 通过（`errors=0 warnings=13`，均为既有规模告警） |
| Rust 格式 | `cargo fmt --all -- --check`（根与 `apps/reader-desktop`）通过 |
| `git diff --check` | 通过 |
| GitHub Actions `ci #155`（commit `ea058fe`，run `53280879298`） | 成功 |
| GitHub Actions `windows-build #28`（tag `build-win-wp4-discover-shelf-20270102a`，commit `ea058fe`，run `53281283851`） | 成功 |
| 新测试包 | `xingyue-windows-test-pack-build-win-wp4-discover-shelf-20270102a.zip`，23,128,524 字节，SHA-256 `a2868c0efa6da19f1335aab4d2503068f5547690fb20bcd14cfe21b78566c435`；包内 `VERSION.txt` 记录 commit `ea058fe8846f2c9d01722bae04c0ca1f665a23d6`、tag `build-win-wp4-discover-shelf-20270102a`；包内 `SHA256.txt` 39 项逐项校验一致；脚本包含 `Invoke-DiscoverShelfWindowTest` 与 `discover-shelf-ui/*` 汇总 |
| Windows 真机默认 `all`（`report-0.1.0-20270102-181641.zip`，`run_id=20270102-181641-da1e3562`，报告 zip SHA-256 `636b816cc0923e77cc5780f0eeb90d07d3cd73d9ca957d132159ecb851afbffd`） | `PASS`（34,608 ms；96/96 步骤 `pass`；7 个场景全部通过；`pack_hash` 39 项通过；`fixture_port=52681`；Windows 10 家庭中文版 NT 10.0.19045.0 x86_64，缩放 125%，WebView2 Runtime `present`） |
| discover-shelf 可见窗口补验 | `discover-shelf-ui/window_created`、`discover_window_open`、`discover_list_layout`、`discover_toggle_grid`、`discover_toggle_list`、`shelf_window_open`、`shelf_toggle_list`、`shelf_toggle_cards`、`process_exit` 共 9 项全部 `pass`；发现列表 2 列 2 行 ↔ 网格 4 列 1 行 ↔ 列表恢复，书架卡片 6 列 2 行 ↔ 列表 3 列 1 行 ↔ 卡片恢复 |
| 截图基线与其他回归 | `baseline_state=active`，16/16 比较 `pass`、`diff_ratio=0`、`diff_count=0`；16 张候选与包内基线逐字节 SHA-256 相同；`reader-ui/*` 与其余 7 个场景全部通过 |
| 证据归档 | `docs/test/evidence/windows-real-test-wp4-discover-shelf-20270102/`（原始报告 zip、解压聚合报告、场景日志样本与 16 组候选/差异图） |

## 4. 文档缺口与口径反馈

1. `XY-PLAN-034 §16` 与脚本使用 `screenshot-report/discover-shelf-ui/report.json` 作为测试根临时子报告路径，但回传 `report-*.zip` 只包含汇总后的顶层 `discover-shelf-ui/*` 步骤，不包含该子报告原文；本次判定以聚合 `report.json` 与 summary 为准，不影响验收。如需审计失败现场，后续可考虑把窗口补验子报告一并打入 zip。
2. 窗口补验成功路径只生成 `window_created` 与交互/退出步骤，`discover_fixture_ready`、`discover_books_loaded` 仅在超时/源缺失/加载失败时写入失败步骤；这是既有失败检查点设计，不是成功报告漏步骤。
3. `tools/windows-real-test/README.txt` 已明确 `-NoScreenshots` 会跳过窗口补验；但该开关下仍执行 headless `discover-shelf`，两者能力不同，解读报告时需按 `discover-shelf-ui/*` 是否存在判断是否运行了可见窗口补验。

## 5. 未验项与保留边界

- `discover-shelf` 可见窗口卡片/列表切换交互驱动缺口已关闭，证据见 `docs/test/evidence/windows-real-test-wp4-discover-shelf-20270102/`。
- 以下保留项不写成通过：高 DPI 125%/150% 与系统字体回退观感人工确认、搜索页 `ListView` 78px 行高自动断言与专属结果截图、520×480 低于声明 `min-width: 720px` 的口径偏差评审、`external-smoke`/`external-stress`（需本地真实书源 corpus）、性能阈值冻结。
- 本次真机为默认 `all`（不含 `-Perf`），不宣称性能阈值达标。
