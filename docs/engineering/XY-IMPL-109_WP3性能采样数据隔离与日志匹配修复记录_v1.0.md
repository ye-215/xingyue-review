# XY-IMPL-109：WP3 性能采样数据隔离与日志匹配修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-109 |
| 日期 | 2027-01-02 |
| 状态 | 已修复脚本、完成新 Windows 测试包构建与 Windows 10 真机 `-Scenario all -Perf -Repeat 5` 复验；复验 `PASS`（`report-0.1.0-20270102-152234.zip`），`search-switch/sample_1..5` 全部通过，证据已归档；文档门禁通过 |
| 关联 | `XY-PLAN-038 v1.0`、`XY-IMPL-106 v1.0`、`XY-RUNBOOK-001 v0.4`、`XY-DOC-000 v1.0` |
| 约束 | 仅修复 Windows 真机测试脚本性能采样与日志/环境一致性；不改应用 Rust 代码、场景断言、公开契约、测试包结构或依赖 |

## 1. 问题与根因

用户在测试包 `build-win-wp3-20270102b`（提交 `361d81d`）上执行 `-Scenario all -Perf -Repeat 5` 回传报告 `report-0.1.0-20270102-145113.zip`：

- 聚合结果 `FAIL`，`performance=true`、`repeat=5`，耗时 75597 ms；
- `startup/reader/discover-shelf/import-source-cover/webview2/low-memory` 通过，12 张截图候选全部成功；
- `search-switch/sample_1..sample_5` 均为 `fail error=report_log_result_mismatch`；
- `search-switch` 场景最终报告（sample-5）实际失败步骤为 `switch_candidates result=fail error=switch_candidates_empty`；
- 同一场景累计日志显示预热运行（首段）全部步骤 `pass`，随后 5 个样本在 `switch_candidates` 步骤均 `fail error=switch_candidates_empty`，且 `search_without_sources`/`fixture_search` 耗时由预热约 0/12 ms 增至约 1.45 s。

根因有两点：

1. **性能采样复用数据目录导致状态污染**：`run-win-test.ps1` 在 `-Perf` 分支把预热与 5 个样本都指向同一个 `data/<scenario>/`。`search-switch` 预热成功后会持久化导入夹具源和 33 个慢源（共 34 源），后续样本不再从隔离空库开始；`search_without_sources` 实际带着 34 个源搜索，`switch_candidates` 在该状态下返回空候选，导致真实场景失败。
2. **日志一致性检查匹配到旧运行**：`Test-ReportLogConsistency` 对同一累计 `logs/xingyue.log` 使用 `[regex]::Match` 取第一个 `scenario_end` 和步骤匹配；预热 `pass` 先写入日志，样本 `fail` 追加在后，检查读到预热的 `pass` 与当前报告 `fail` 不一致，误报 `report_log_result_mismatch`，掩盖真实错误 `switch_candidates_empty`。

附带问题：

- 失败样本仍被 `Add-MetricSamples` 计入聚合指标（本次 `search_first_result` 的 5 个样本全部来自失败样本）；
- `sample` 失败时返回的 `category` 为空，性能模式顶层步骤无法直接显示应用失败步骤类别；
- `Invoke-Doctor` 未恢复截图循环遗留的 `XINGYUE_DATA_DIR`，导致 `doctor/env.txt` 的 `want_dir_env` 仍指向截图目录。

## 2. 修复内容

`tools/windows-real-test/scripts/run-win-test.ps1`：

- **性能样本独立数据目录**：预热使用 `data/<scenario>/warmup`，第 N 个样本使用 `data/<scenario>/sample-NN`；每个预热/样本进程各自拥有隔离数据库、日志和报告，彻底避免状态跨样本残留；`Copy-ScenarioArtifacts` 按最后一次运行的数据目录复制报告与日志；`DoctorDataDir` 取最后一次有效数据目录（`startup` 场景在性能模式下取 `sample-05`）。
- **日志一致性按当前运行分段检查**：`Test-ReportLogConsistency` 先定位日志中最后一次 `[test] scenario=<name> step=scenario_begin result=pass`，仅在该分段内校验 `scenario_end` 与报告步骤；兼容单日志累计写入，不取旧运行结果。
- **仅通过样本计入指标**：性能循环仅当 `sampleResult == 'pass'` 才调用 `Add-MetricSamples`；失败样本不污染 P50/P95。
- **失败类别透出**：`Invoke-SelfTestOnce` 在应用报告 `fail` 且日志一致时，取首个 `result=fail` 步骤的 `error` 作为 `category`（无则 `scenario_failed`），性能模式步骤可直接定位真实错误。
- **诊断前恢复隔离环境**：`Invoke-Doctor` 在调用 `xy-doctor.exe` 前执行 `Set-IsolatedEnvironment -DataPath $doctorData`，清除截图循环遗留的数据目录/种子/窗口保持时间等环境变量；`doctor/env.txt` 的 `want_dir_env` 与显式 `--data-dir` 一致。

## 3. 验证

修复前证据归档：`docs/test/evidence/windows-real-test-wp3-20270102/perf-failed-20270102-145113/`（原始失败报告 zip、summary、系统信息、search-switch 报告与日志采样）。

| 检查 | 结果 |
|---|---|
| `tools/windows-real-test/scripts/run-win-test.ps1` 编码/换行 | UTF-8 BOM + LF 保持不变；花括号 455/455、圆括号 814/814（静态检查） |
| `git diff --check` | 通过 |
| `python3 tools/doc_gate.py` | 通过（回写后复核） |
| Linux 云主机实际执行 PowerShell | 未执行：环境无 `pwsh`/`powershell`，脚本行为待 Windows 真机复验 |
| Windows 测试包构建 | `build-win-wp3-20270102c` 标签推送触发 `windows-build #25` 成功；测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`（22,168,663 字节，SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`），包内 `VERSION.txt` 记录 `commit ef51e6033aeec390e9857fab9ea4894f2b5d7b12` |
| Windows 真机 `-Perf -Repeat 5` 复验 | **通过**：在 `build-win-wp3-20270102c` 测试包上执行 `-Scenario all -Perf -Repeat 5`，回传报告 `report-0.1.0-20270102-152234.zip`（`run_id=20270102-152234-55d9bf34`，312,416 字节，SHA-256 `1fc381f049509ea63972f5a5f356ec9d5e3148706e85ac3bb90fca170d925a31`），`result=PASS`、`duration_ms=64318`、`performance=true`、`repeat=5`；7 个场景及 `sample_1..5` 全部 `pass`，`search_first_result`/`switch_round`/`webview_js_roundtrip` 均产出 5 个有效样本；`xy-doctor` 的 `want_dir_env` 已指向 `<data-dir>\startup\sample-05`；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/` |

复验性能指标（n=5，单位 ms，仅记录实测值，不声明阈值达标）：`startup_to_window` p50=300.9/p95=341；`reader_page_turn` p50=0/p95=0（原始样本 0.023–0.028）；`reader_theme_apply` p50=3/p95=3.1；`discover_load` p50=0.4/p95=0.6；`shelf_projection` p50=2.2/p95=3.3；`search_first_result` p50=12.6/p95=21.8；`switch_round` p50=44.7/p95=45.3；`webview_js_roundtrip` p50=3049.2/p95=3063.1。12 张截图候选全部采集成功，`baseline_state=pending`（12 项 `baseline_pending`），基线仍待人工确认。

## 4. 未验项与后续

- 本修复未改变应用 Rust 代码与场景逻辑，离线默认 `all`（`report-0.1.0-20270102-142647.zip`）结论仍有效；但 `-Perf -Repeat 5` 在新测试包通过前仍属未验项。
- 经 `build-win-wp3-20270102c`（`windows-build #25` 成功）在 Windows 10 真机执行 `run-win-test.cmd -Scenario all -Perf -Repeat 5` 复验通过：`search-switch/sample_1..5` 全部 `pass`，未再出现 `report_log_result_mismatch`/`switch_candidates_empty`，并产出 `search_first_result` 与 `switch_round` 各 5 个样本；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/`。
- 既有未验项不变：截图基线待人工确认、`external-smoke`/`external-stress` 未跑、`reader` 窗口驱动截图与搜索页 ListView 78px 行高断言未实现、`external-stress` 多客户端并发压测未实现、520×480 低于声明最小宽度 720 的口径偏差待评审。
- 报告归档边界：性能模式下各场景目录只保留最后一次样本（`sample-05`）的场景报告与日志；`sample_1..5` 的逐样本通过结果见聚合报告 `summary.txt` 的 `steps` 及 `report.json` 的 `metrics.samples`（每项 5 个样本）。
