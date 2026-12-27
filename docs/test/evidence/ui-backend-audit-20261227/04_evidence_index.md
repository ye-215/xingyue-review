# 04 证据索引与执行记录（阶段 0 + VS-01/VS-02 校准）

- 证据根：`docs/test/evidence/ui-backend-audit-20261227/`
- 本机环境：2 vCPU / 3.9 GiB RAM / 无 swap；Cargo target `/home/user/.cache/xy-m5-target`；`--offline -j 1` 控制内存。
- 基线：`2274661`（`main` 同日已推送；分支 `task/ui-backend-audit-a` 基于同一提交，只新增证据）。

## 1. 文档与清单

| 产物 | 路径 | 说明 |
|---|---|---|
| 排查计划 | `docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md` | 判定口径、阶段 0–5、主机分工、退出标准 |
| 00 基线与依据 | `00_baseline_and_sources.md` | 基线映射、文档依据、阶段 0 盘点摘要 |
| 01 切片矩阵 | `01_slice_audit_matrix.md` | 21 切片总览 + VS-01/VS-02 校准明细 |
| 02 UI 增量矩阵 | `02_ui_delta_matrix.md` | 阅读页 UI 改造项闭环判定 + 其余待排查清单 |
| 03 缺口登记 | `03_gap_register.md` | GAP-001（D/E P2）、GAP-002/003（E P2）、C 级边界 |

## 2. 命令与日志

| 证据 | 路径 | 命令 | 结果 |
|---|---|---|---|
| 回调机械盘点脚本 | `scripts/ui_callback_inventory.py` | `python3 docs/test/evidence/ui-backend-audit-20261227/scripts/ui_callback_inventory.py` | 只读解析 Slint/ Rust；见输出文件 |
| 回调盘点输出 | `host-a/ui_callback_inventory_20261227.txt` | 同上 | 根 6/6 绑定；ReaderUi 74/74 绑定；global 226/221 去重，唯一未绑定 `HomeUi.open_home_discover`（未使用声明，非用户断链） |
| 基线哈希 | `host-a/baseline_sha256_20261227.txt` | `sha256sum` 关键文件 | HEAD/main `2274661…`；关键文件哈希见文件 |
| 门禁 | `host-a/gates_20261227.log` | `python3 tools/ui_gate.py`；`python3 tools/engine_gate.py` | ui_gate `app.slint=741；errors=0 warnings=0`；engine_gate v1.6 members=15 target_crates=11/11 errors=0 warnings=0；均 exit 0 |
| VS-01/02 Host 集成 | `host-a/c_reading_resume_20261227.log` | `CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target PATH="$HOME/.cargo/bin:$PATH" cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | **12 passed; 0 failed; 0 ignored**（编译 1m53s + 测试 3.03s），exit 0 |
| 设置模型单测 | `host-a/reader_model_settings_tests_20261227.log` | `CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target PATH="$HOME/.cargo/bin:$PATH" cargo test -p xy-reader-model --lib --offline -j 1` | **26 passed; 0 failed; 0 ignored**，exit 0（含 `reader_settings` 兼容/规整 5 项与 layout 2 项） |

## 3. 本轮实际验证到的结论范围

- VS-01：静态链路（文档验收 9 条）+ 12 项 Host 集成测试通过，判 A；**未**执行真实窗口点击/截图/重启验证（B2 待补），因此不声称真实 UI 已动态通过。
- VS-02：设置成功路径（持久化、重启恢复、模型规整）通过；合法预览边界（对齐/页边距/自动翻页、Phase 6B 边界、滚动模式已实现）核对有依据；发现 GAP-001（重排失败回滚不一致，P2，仅登记未修）。
- 其余 VS-03～VS-21、其余 UI 模块、根 workspace 全量、桌面壳全量、Android、私有语料/fixture 200 源：**未在本轮执行/未下结论**。

## 4. 另一台主机（host-b）待补证据

1. 完整 `apps/reader-desktop` 测试、根 workspace 全量、fmt、`xy-doctor` 冒烟、门禁复跑。
2. 显示环境可用时，对 VS-01/VS-02 执行真实 UI 交互 + 持久化/重启验证并留存截图/日志；环境不可用须如实登记受限，不伪造。
3. Android 11 crate aarch64 check（若 NDK 可用）；`corpus/private/unique.json` 200 源夹具（若有私有语料，否则登记受限）。
4. 证据落至 `docs/test/evidence/ui-backend-audit-20261227/host-b/`，并在回传中给出环境、命令、真实结果与受限项。
5. 协作约束：独立分支（建议 `task/ui-backend-audit-b`），不直接推 main，不 force push，不改业务/UI/schema；修复类改动不混入本轮只读排查证据。

## 5. 本轮未执行

- 已将本检查点（阶段 0 + VS-01/VS-02 校准试点）提交到本地分支 `task/ui-backend-audit-a`（提交 `dc50144 docs(audit): 启动 XY-PLAN-017 并完成阶段0与 VS-01/02 校准试点`，基于 `2274661`）；**未合并到 main、未推送远端**（用户未要求合并/推送 main）。
- 已把 `XY-PLAN-017` 状态从“已记录·待启动”改为“进行中”，并同步 `README.md` 与 `00-项目文档总索引.md`（v4.84）。
- 未生成 host-b 提示词文件（将在对话中直接给用户可复制文本；可选落至本目录 `other-host-prompt.md`）。