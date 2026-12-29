# 04 证据索引与执行记录（阶段 0 + VS-01/VS-02 校准 + VS-03～VS-13/VS-15/VS-16/VS-17/VS-18/VS-19/VS-21 复核/初检）

- 证据根：`docs/test/evidence/ui-backend-audit-20261227/`
- 状态同步（2026-12-27）：阶段 0 远程日志与报告保留当时口径；当前状态以本索引与 `03_gap_register.md` 为准。GAP-005/006/007 已按 `XY-PLAN-018` 由 `XY-IMPL-059` 修复并经主机 B 复核通过、合入 `main`；修复证据见本文件 §8 与 `docs/test/evidence/vs03-gap-fix-20261227/`。 VS-04 已按 `XY-PLAN-019/020` 由 `XY-IMPL-060` 修复关闭并判 A（见 §12/§13）；VS-05 订阅阅读主机 A 初检完成（基线 `main 2091113`，分支 `task/vs05-audit-a`，见 §14、`07_vs05_audit.md`），新增 GAP-013/014/015 与 OBS-009～011，待主机 B 复核，暂不判 A。VS-06 基础维护主机 A 初检见 §15、`08_vs06_audit.md`（基线 `task/vs05-audit-a @ 5fa9943`，新增 GAP-016/017 与 OBS-012～014；已于 2026-12-28 由主机 B 复核完成，见 §15 与 `08_vs06_audit.md §8`）。VS-07 统计与首页续读（合并核对 VS-14/VS-20/Phase 1 首页校准）主机 A 初检见 §16、`09_vs07_audit.md`（基线 `task/vs06-audit-a @ daed518`，新增 GAP-018/019/020/021 与 OBS-015～018，待主机 B 复核）。VS-08 书签主机 A 初检见 §17、`10_vs08_audit.md`（基线 `task/vs07-audit-a @ 6d344e9`，新增 GAP-022/023/024 与 OBS-019/020，待主机 B 复核）。VS-09 规则管理见 §18、VS-10 替换净化应用见 §19、VS-11 换源见 §20、VS-12 书架管理见 §21（均为主机 A 初检，待主机 B 复核）。VS-13 本地导入与添加 URL 主机 A 初检证据见 §22（基线 `task/vs12-audit-a @ 8305bac`，待 host-b 复核）；
- 状态同步（2026-12-28 VS-18）：主机 A `task/vs18-audit-a`（基于 `task/vs17-audit-a @ e9e8a70`）完成缓存查看与维护补全只读初检，证据见 §26、`19_vs18_audit.md`、`host-a/vs18_*`；新增 GAP-068～071 与 OBS-040～042，VS-18 暂不判 A，待主机 B 复核与用户确认修复批次；VS-06 GAP-016/017 等不重复编号。
- 状态同步（2026-12-28 VS-19）：主机 A `task/vs19-audit-a`（基于 `task/vs18-audit-a @ 68520ef`）完成应用外观基础设置只读初检，证据见 §27、`20_vs19_audit.md`、`host-a/vs19_*`；新增 GAP-074～076 与 OBS-043～044（编号避让 `main` VS-05 B 已占的 GAP-072/073），VS-19 暂不判 A，待主机 B 复核与用户确认修复批次。
- 状态同步（2026-12-28 VS-21）：主机 A `task/vs21-audit-a`（基于 `task/vs19-audit-a @ 8e679fd`）完成词典查词只读初检，证据见 §28、`21_vs21_audit.md`、`host-a/vs21_*`；新增 GAP-077～079 与 OBS-045～048，VS-21 暂不判 A，待主机 B 复核与用户确认修复批次。
- 状态同步（2026-12-28 VS-06 主机 B 复核完成）：主机 B `task/vs06-audit-b @ c16ddf8` 回传 `remote-vs06-b.md`、15 份 `remote-vs06-b-*.txt` 日志、36 张 `remote-vs06-b-screenshots/` 截图与 DB 快照；GAP-016/017 与 OBS-012/013/014 全部确认，新增 GAP-080/081，原 OBS-013 升级 GAP-082；VS-06 暂不判 A；证据归档于 §15。
- 本机环境：2 vCPU / 3.9 GiB RAM / 无 swap；Cargo target `/home/user/.cache/xy-m5-target`；`--offline -j 1` 控制内存。
- 基线：阶段 0/VS-01/VS-02 证据基于 `2274661`（代码等价 `61f9e3a`，分支 `task/ui-backend-audit-a` 只新增证据）；GAP-001 修复证据见 `docs/test/evidence/gap001-rollback-20261227/`，已随修复复核合入 `main 6c6eac7`；VS-03 阶段 2 证据基于 `main bb9ba88`；主机 A `task/vs03-audit-a`、主机 B `task/vs03-audit-b`（`1d44a75`）已合入本次集成。

## 1. 文档与清单

| 产物 | 路径 | 说明 |
|---|---|---|
| 排查计划 | `docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md` | 判定口径、阶段 0–5、主机分工、退出标准 |
| 00 基线与依据 | `00_baseline_and_sources.md` | 基线映射、文档依据、阶段 0 盘点摘要 |
| 01 切片矩阵 | `01_slice_audit_matrix.md` | 21 切片总览 + VS-01/VS-02 校准明细 + VS-03 §3.1 |
| 02 UI 增量矩阵 | `02_ui_delta_matrix.md` | 阅读页 UI 改造项闭环判定 + 书源管理 §1.1 + 其余待排查清单 |
| 03 缺口登记 | `03_gap_register.md` | GAP-001、GAP-005/006/007（均已修复关闭）、GAP-002/003/004（E P2）、VS-03 OBS-003/004、C 级边界 |
| 05 VS-03 审计 | `05_vs03_audit.md` | VS-03 五层链路、验收点、主机 A 轻量测试、host-b 初检续报、GAP-004/005/006/007、OBS-003/004，及 §8 修复/最终关闭记录 |
| 06 VS-04 审计 | `06_vs04_audit.md` | VS-04 找书加书架五层链路、验收点、主机 A 轻量测试/探针、GAP-008～012、OBS-005～008、主机 B 复核清单与结果（§7） |
| 07 VS-05 审计 | `07_vs05_audit.md` | VS-05 订阅阅读五层链路、验收点、主机 A 轻量测试/探针、GAP-013～015、OBS-009～011、C 边界、主机 B 复核清单与可直接转发提示词（§7） |
| VS-05 主机 A 证据 | `host-a/vs05_*.txt` | 探针、`d_subscription`、`u_p4_dictionary_feed_host`、`app lib`、`net feed_fetch`、fmt/两门禁日志 |
| 08 VS-06 审计 | `08_vs06_audit.md` | VS-06 基础维护（叠加 VS-15/18/19 维护页增量）五层链路、验收点、主机 A 轻量测试/探针、GAP-016/017、OBS-012～014、C 边界、主机 B 复核清单与提示词（§7）、**主机 B 真实 UI/自动化复核结果（§8：GAP-080/081/082、36 张截图确认）** |
| VS-06 主机 A 证据 | `host-a/vs06_*.txt` | 探针、`e_basic_maintenance`、`q_cache_maintenance`、`r_appearance`、`n_export_diagnostics`、`app lib`、fmt/两门禁日志 |
| 09 VS-07 审计 | `09_vs07_audit.md` | VS-07 统计与首页续读（合并 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准）五层链路、12 验收点、主机 A 轻量测试/探针、GAP-018～021、OBS-015～018、C 边界、主机 B 复核清单与可直接转发提示词（§7） |
| VS-07 主机 A 证据 | `host-a/vs07_*.txt` | 探针、`f_home_statistics`、`m_home_completion`、`s_vs20_home_goal`、`app lib`、fmt/两门禁日志 |
| 10 VS-08 审计 | `10_vs08_audit.md` | VS-08 书签五层链路、12 验收点、主机 A 轻量测试/探针、GAP-022～024、OBS-019/020、C 边界、主机 B 复核清单与可直接转发提示词（§7） |
| VS-08 主机 A 证据 | `host-a/vs08_*.txt`、`host-a/vs08_prescreen_*.png` | 探针、`g_bookmarks`、6 项相关集成、`app lib`、fmt/两门禁、汇总日志与 4 张旧构建辅助预观察截图/说明（注明非正式复核） |
| 11 VS-09 审计 | `11_vs09_audit.md` | VS-09 规则管理五层链路、不变量核对、主机 A 轻量测试/探针、GAP-025～029、OBS-021～023、C 边界、主机 B 复核清单与可直接转发提示词（§7） |
| VS-09 主机 A 证据 | `host-a/vs09_*.txt`、`host-a/vs09_prescreen_*.png` | 探针、`h_rules`、关联集成、`app lib`、fmt/两门禁与 schema 检查日志、4 张旧构建辅助预观察截图（注明非正式复核） |
| 12 VS-10 审计 | `12_vs10_audit.md` | VS-10 替换净化应用五层链路、不变量核对、主机 A 轻量测试/探针、GAP-030～034、OBS-025～026、C 边界、主机 B 复核清单与可直接转发提示词（§7） |
| VS-10 主机 A 证据 | `host-a/vs10_*.txt` | 探针、`i_rule_application`、`h_rules`、`app lib`、fmt/两门禁与 schema 检查日志 |
| 16 VS-15 审计 | `16_vs15_audit.md` | VS-15 导出与诊断五层链路、不变量/规范核对、主机 A 轻量测试/探针、GAP-054～056、OBS-033、C 边界、主机 B 复核清单与可转发提示词（§7）、文档同步 |
| VS-15 主机 A 证据 | `host-a/vs15_*.txt` | 探针、`n_export_diagnostics`、`app lib`、fmt/两门禁与 schema/行数/表数检查日志 |
| VS-04 修复方案（规划） | `docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md` | GAP-008/009/010/011 + OBS-008 修复设计、规范/原型约束、主机 A/B 分工与资源估算、验收最小集、可转发提示词；状态待确认启动，GAP-012 移交 VS-16 |
| VS-04 主机 B 报告 | `remote-vs04-b.md` | 主机 B 真实 UI/自动化复核：GAP-008～012 全部确认、37 张截图、DB/重启证据、OBS-008、受限项 |

## 2. 命令与日志

| 证据 | 路径 | 命令 | 结果 |
|---|---|---|---|
| 回调机械盘点脚本 | `scripts/ui_callback_inventory.py` | `python3 docs/test/evidence/ui-backend-audit-20261227/scripts/ui_callback_inventory.py` | 只读解析 Slint/ Rust；见输出文件 |
| 回调盘点输出 | `host-a/ui_callback_inventory_20261227.txt` | 同上 | 根 6/6 绑定；ReaderUi 74/74 绑定；global 226/221 去重，唯一未绑定 `HomeUi.open_home_discover`（未使用声明，非用户断链） |
| 基线哈希 | `host-a/baseline_sha256_20261227.txt` | `sha256sum` 关键文件 | HEAD/main `2274661…`；关键文件哈希见文件 |
| 门禁 | `host-a/gates_20261227.log` | `python3 tools/ui_gate.py`；`python3 tools/engine_gate.py` | ui_gate `app.slint=741；errors=0 warnings=0`；engine_gate v1.6 members=15 target_crates=11/11 errors=0 warnings=0；均 exit 0 |
| VS-01/02 Host 集成 | `host-a/c_reading_resume_20261227.log` | `CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target PATH="$HOME/.cargo/bin:$PATH" cargo test -p xy-reader-app --test c_reading_resume --offline -j 1` | **12 passed; 0 failed; 0 ignored**（编译 1m53s + 测试 3.03s），exit 0 |
| 设置模型单测 | `host-a/reader_model_settings_tests_20261227.log` | `CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target PATH="$HOME/.cargo/bin:$PATH" cargo test -p xy-reader-model --lib --offline -j 1` | **26 passed; 0 failed; 0 ignored**，exit 0（含 `reader_settings` 兼容/规整 5 项与 layout 2 项） |
| VS-03 集成测试 | `host-a/vs03_a_source_ready.txt` | `CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target PATH="$HOME/.cargo/bin:$PATH" cargo test -p xy-reader-app --test a_source_ready --offline -j 1` | **2 passed; 0 failed; 0 ignored**（原 1 + 新增磁盘重启持久化 1），exit 0 |
| VS-03 应用/诊断/门禁 | `host-a/vs03_{app_lib,xy_doctor,fmt_check,ui_gate,engine_gate}.txt` | 对应 cargo test/fmt 与两门禁脚本 | app lib **25 passed**、xy-doctor **7 passed**、fmt exit 0、ui_gate 741/0/0、engine_gate v1.6 0/0 |
| VS-03 本地夹具 | `host-a/vs03_source_fixture.json`、`host-a/vs03_source_reexport_fixture.json`、`host-a/vs03_source_invalid_fixture.json` | 供 host-b 粘贴导入/再导入/非法校验；均为 `.test` 假域名、不联网 | 不含真实书源/凭据 |

## 3. 本轮实际验证到的结论范围

- VS-01：静态链路（文档验收 9 条）+ 12 项 Host 集成测试 + host-b 真实窗口交互/截图/重启/清缓存验证均通过，判 A（`remote-ui-backend-audit-b.md §3.1`，截图 `host-b/screenshots/01`～`23`）。
- VS-02：设置成功路径（持久化、重启恢复、模型规整）+ host-b 真实 UI 设置面板/字体下载/简繁/主题/翻页模式/滚动模式/重启保持均通过；合法预览边界（对齐/页边距/自动翻页）实测不写 DB 且有说明；阶段 0 登记 GAP-001（重排失败回滚不一致，P2），host-b 未自然触发、未注入失败；后续已由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`（证据 `docs/test/evidence/gap001-rollback-20261227/`）。
- host-b 全量：`c_reading_resume` 12/0、桌面壳 24 passed/2 ignored、`xy-doctor` 7/0、根 workspace 88 目标 **402 passed / 1 failed**（唯一失败 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 为 root 忽略 chmod 0o555；同一二进制 `nobody` 复验 7/7，有效合计 403 passed/0 failed）；fmt 三处通过；`ui_gate` 741/0/0、`engine_gate v1.6` 0/0。
- VS-03（阶段 2 首片）：初检静态五层链路完整；主机 A `a_source_ready` 2/0、app lib 25/0、`xy-doctor` 7/0、fmt/两门禁通过；host-b 初检自动化全绿（桌面壳 27 passed / 2 ignored、根 workspace 407 passed / 1 failed，既有 root 权限项 `nobody` 7/7，有效 408/0）、真实 UI 49 张截图主链路/重启通过，但发现 GAP-005/006/007（P2）。**后续 `XY-IMPL-059` 修复并经主机 B 复核（见 §8）：GAP-005/006/007 关闭，VS-03 最终判 A**。
- VS-04（阶段 2 第二片，主机 A 初检）：基于 `main 797b3e8`，`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、`o_explore` 6/0、`xy-reader-app --lib` 25/0、fmt/两门禁通过；临时探测输出见 `host-a/vs04_probe.txt`；发现 GAP-008（P1 非法分组半写入）与 GAP-009～012（P2）。**主机 B 复核（`task/vs04-audit-b` @ `844fdca`，详见 §10）：桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项经 `nobody` 7/7 有效 411/0、`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、fmt/两门禁通过、37 张真实 UI 截图主链路/重启通过，确认 GAP-008～012、补充 OBS-008，无新增 D；用户 2026-12-27 决定 GAP-012 移交 VS-16、GAP-008/009/010/011 + OBS-008 方案 `XY-PLAN-019` 待确认启动；VS-04 暂不判 A**。
- VS-06（阶段 2 第四片，主机 A 初检，另一台主机暂不可用）：基于 `task/vs05-audit-a @ 5fa9943`，`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0；新增 GAP-016/017 与 OBS-012～014，详见 §15；主机 B 复核待执行，暂不判 A。
- VS-08（阶段 2 第六片，主机 A 初检，另一台主机暂不可用）：基于 `task/vs07-audit-a @ 6d344e9`，`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0；新增 GAP-022/023/024 与 OBS-019/020，详见 §17；主机 B 复核待执行，暂不判 A。
- 其余 VS-09～VS-21、其余 UI 模块 **未在本轮执行/未下结论**；Android B3 与 fixture 200 源 B4 因环境受限未执行。

## 4. host-b 回传证据（已完成）

- 分支：`origin/task/ui-backend-audit-b`，提交 `00607a0 docs(audit): 回传 XY-PLAN-017 host-b 测试与真实 UI 证据`（基于 `2274661`，仅新增 `host-b/` 与 `remote-ui-backend-audit-b.md`；未改业务代码/UI/schema，未推送 main，未 force push）。
- 汇总：`docs/test/evidence/ui-backend-audit-20261227/remote-ui-backend-audit-b.md`；日志 16 个在 `host-b/logs/`；真实截图 41 张在 `host-b/screenshots/`。
- 实测：VS-01 首开/翻页/切章/退出重进/重启/清缓存重进全部通过；VS-02 豆沙主题、思源宋体真实下载并应用、字号/字距/行距/段距/缩进、简繁转换、覆盖/滑动/滚动、预览边界、重启保持全部通过；滚动模式实际滚轮与偏移落盘验证通过。
- 受限未执行：Android 11 crate aarch64 check（无 NDK/目标，`host-b/logs/b3_android.txt`）；fixture 200 源（缺 `corpus/private/unique.json`，`host-b/logs/b4_fixture.txt` exit 2）；托管 CI 未实跑（本机等价命令留证）。
- 观察项：`OBS-001` 返回箭头符合 `XY-ARCH-008` 返回语义；`OBS-002` 滚动 400ms 节流符合 `XY-IMPL-053` 已登记边界；均不改代码，详见 `03_gap_register.md`。

## 5. 合并状态与未执行项

- host-a 结果在 `task/ui-backend-audit-a`（最新 `b524f22`，基于 `2274661`）；host-b 结果在 `origin/task/ui-backend-audit-b`（`00607a0`，基于 `2274661`）。两分支仅新增本证据目录文档/截图/日志及 host-a 的状态文档更新，无业务代码/UI/schema 冲突。
- 主机 A 已在独立干净集成工作树核验并合并两分支（集成分支 `integrate/ui-backend-audit-20261227`：`813a5dd` 合入 host-a、`2c191cb` 合入 host-b），核验差异仅文档/证据、41 张截图/16 个日志齐全；随后快进 `main` 并同步 `origin/main`。
- 尚未执行：VS-05～VS-21 逐片审计（VS-04 双主机复核见 §9/§10，修复方案 `XY-PLAN-019` 待确认启动，GAP-012 移交 VS-16；暂不判 A）、其余 UI 模块阶段 3 专项、B3 Android check、B4 fixture 200 源；B3/B4 待具备 NDK/私有语料环境时补。GAP-001 整改已完成并复核合入 `main 6c6eac7`；既证 GAP-005/006/007 修复已完成并合入 `main`（见 §8）；VS-03 初检与修复证据均已入主线。

## 6. host-b VS-03 回传证据（已完成并集成）

- 分支/提交：`origin/task/vs03-audit-b` @ `1d44a75`（父 `8e12cd1`，仅新增 `remote-vs03-b*` 证据，不改业务代码/UI/schema/依赖）。
- 报告：`remote-vs03-b.md`；日志 14 个：`remote-vs03-b-{environment,b1-a_source_ready,b2-app-lib,b3-xy-doctor,b4-desktop-test,b5-workspace-test,b5-workspace-nonroot,b6-fmt-gates,b7-limited,b8-ui-build,db-before-restart,db-final,app-stderr}.txt`；真实 UI 截图 49 张：`remote-vs03-b-screenshots/remote-vs03-b-*.png`。
- 结论：自动化全绿；真实 UI 主链路/持久化/窄屏可操作通过；新发现 GAP-005/006/007（详见 `03_gap_register.md` 与 `remote-vs03-b.md §5`）；OBS-004 ①撤销、②确认；建议 VS-03 验收前优先修 GAP-005。
- 主机 A 已在独立干净集成工作树复核并快进合入 `main`（含 `9fb2006`、`8e12cd1`、`1d44a75` 与本次文档状态同步提交），仅文档/测试/证据变更，无业务代码/UI/schema/依赖改动；未 force push、未改写历史。

## 7. 后续 GAP-005/006/007 修复计划（历史规划，已执行完成；最终证据见 §8）

- 方案：`docs/plan/XY-PLAN-018_VS03书源缺口GAP-005至007修复方案_v1.0.md`（2026-12-27 v1.0；后已执行完成，状态已回填）。
- 计划证据目录：`docs/test/evidence/vs03-gap-fix-20261227/`（实施阶段创建；主机 A 日志、主机 B 报告/日志/目标截图；本次仅为规划，目录尚未创建）。
- 当前未执行：业务代码/UI/schema/依赖均未改动；无新增测试或截图；主机分工与资源估算见方案 §5。


## 8. GAP-005/006/007 修复证据（已完成并合入 `main`）

- 证据根：`docs/test/evidence/vs03-gap-fix-20261227/`；实施记录：`docs/engineering/XY-IMPL-059_VS03书源缺口GAP-005至007修复实施记录_v1.0.md`。
- 主机 A：分支 `task/vs03-gap-fix-a` @ `9f9ad46`（实现 `f08b3bd`、实施记录/主机 A 证据 `a7c481e`、桌面壳格式修正 `9f9ad46`）；`host-a/host-a-validation.md`、`host-a/gap005_006_*.txt`（7 份首轮日志）、`host-a/gap005_006_desktop_fmt_fix.txt`、`host-a/integration-checks.txt`、夹具 `gap005_006_source_fixture.json` / `gap005_006_source_reexport_fixture.json`。
- 主机 B：分支 `task/vs03-gap-fix-b` @ `d35cab4`（父 `a7c481e`，仅新增 `remote-b*` 证据）；报告 `remote-b.md`；日志 `remote-b-{environment,a-source-tests,app-lib,app-log,app-restart-log,db-before,db-after-save,db-errors-check,db-final,desktop-build,desktop-test,fmt-gates,limited,workspace-test,workspace-nonroot,xy-doctor}.txt`；截图 `remote-b-screenshots/` 25 张（`01`～`25`）。
- 主机 B 自动化结果：`a_source_error_messages` 2/0、`a_source_ready` 3/0、`xy-reader-app --lib` 25/0、`xy-doctor` 7/0、桌面壳 **28 passed / 0 failed / 2 ignored**、根 **410 passed / 1 failed / 0 ignored**（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，`nobody` 复验 7/7，有效 **411 passed / 0 failed**，不宣称 root 全绿）、桌面 build exit 0、根 fmt、`ui_gate` 741 0/0、`engine_gate` v1.6 0/0；初检桌面壳 `cargo fmt -- --check` 失败（3 处仅空白差异）→ 主机 A `9f9ad46` 修正并复跑根/桌面壳 fmt 0；集成工作树复验 fmt/两门禁 0/0。
- 主机 B 真实 UI：GAP-005 保存/再导入/行内启停重排稳定 `source_id` 与 toast 归属正确（截图 06～09、23～24）；GAP-006 空名称/重复 URL/非法 JSON 安全中文且旧错不重现（02～04、10～17、DB 日志）；GAP-007 窄屏 toast 避让、单击一次保存、4s 自动消失（18～20、25）；宽屏不遮挡（06）；重启/返回/窄屏导入回归通过（21～24）。
- 合并状态：主机 A 在独立干净集成工作树合并 A+B（`5278e42`）并推送 `main`；未改 schema v11/依赖/迁移/`app.slint`；受限项：Android NDK check、fixture 200 源私有语料、托管 CI 实跑未执行；GAP-005/006/007 关闭，VS-03 判 A；OBS-003/OBS-004②/GAP-004 经用户确认三项一起暂停（保留登记）；下一片 VS-04 找书加书架完成主机 A 初检与主机 B 复核（见 §9/§10），暂不判 A；2026-12-27 后续用户决定 GAP-012 移交 VS-16，其余修复方案 `XY-PLAN-019` 待确认启动（见 §11，仅规划）。

## 9. VS-04 找书加书架主机 A 初检证据（历史记录；主机 B 复核见 §10）

- 审计基线：`main 797b3e8`（VS-03 文档同步后），工作树 `/home/user/Doubao/chats/38461405970773506-vs04-audit-20261227`，分支 `task/vs04-audit-a`（本批证据与文档提交后推送该 `task/*` 分支，不改 `main`）。
- 详表：`06_vs04_audit.md`；初检缺口：GAP-008（D-P1）、GAP-009～012（D/E-P2）；观察：OBS-005～007；均已写入 `03_gap_register.md`（主机 B 复核后补充 OBS-008，GAP-008～012 均已确认，见 §10）。
- 主机 A 日志（`host-a/`）：
  - `vs04_b_find_and_add_book.txt`：1 passed / 0 failed（冷编译 240s 超时后缓存热复跑通过，日志为最终通过结果）；
  - `vs04_u_p3_real_source_host.txt`：2 passed / 0 failed（真实源搜索→详情→加书架→更新目录→阅读→失败换源保留旧源）；
  - `vs04_o_explore.txt`：6 passed / 0 failed；
  - `vs04_app_lib.txt`：25 passed / 0 failed；
  - `vs04_probe.txt`：临时只读探测 1 passed / 0 failed（源码已删除）；输出 `empty_query_ready_count=3`、`add_invalid_group_action=Error("invalid input: 「全部」「默认」为内置分组名，不能使用")` 但 `shelf_after_failed_add=Ready 1 本`、`chapters_after_failed_add=4`、`explore_after_bad_error/explore_after_good_selected_error` 同为 `chapter content unavailable: 发现源适配器尚未接入` 且 `good_categories_status=Ready`；
  - `vs04_fmt_root.txt` exit 0、`vs04_fmt_desktop.txt` exit 0、`vs04_ui_gate.txt` 741 0/0、`vs04_engine_gate.txt` v1.6 members=15 11/11 壳 2 0/0。
- 主机 A 未执行：桌面壳完整测试、根 workspace 全量、真实 UI 截图（交 8 GiB host-b）；Android NDK 与 fixture 200 源私有语料仍受限。
- 主机 B 回传：已完成并合入 `main`，见 §10（`remote-vs04-b.md` + `remote-vs04-b-*`，37 张截图；GAP-008～012 全部确认，无新增 D，补充 OBS-008）。

## 10. VS-04 主机 B 真实 UI 复核证据（已完成并合入 `main`）

- 分支/提交：`origin/task/vs04-audit-b` @ `844fdca92af7cc9a4145e30254ffe17662cb5723`（父 `task/vs04-audit-a` @ `7dc118d`，仅新增 `remote-vs04-b-*` 证据，未改业务代码/UI/schema/依赖，未触碰已暂停项）。
- 报告：`remote-vs04-b.md`；日志/DB 快照 16 个 txt：`remote-vs04-b-{environment,desktop-test,workspace-test,workspace-nonroot,desktop-build,b_find_and_add_book,u_p3_real_source_host,fmt-gates,limited,app-log,app-restart-log,db-before-mainflow,db-after-invalid-group,db-after-valid-group,db-before-restart,db-final}.txt`（另有本地 `.test` 夹具 2 份 JSON）；真实 UI 截图 37 张在 `remote-vs04-b-screenshots/`（`remote-vs04-b-01`～`37_*.png`）。
- 自动化实测：桌面壳 **28 passed / 0 failed / 2 ignored**，exit 0；根 workspace **410 passed / 1 failed / 0 ignored**（唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 复验 7 passed / 0 failed，有效 **411 passed / 0 failed**，不宣称 root 全绿）；`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0；根/桌面壳 fmt exit 0；`ui_gate` 741 0/0、`engine_gate` v1.6 0/0；桌面 build exit 0；schema 仍 v11（`0001`～`0011`，无 `0012+`）。
- 真实 UI 结论：主链路（发现→搜索→宽/窄屏详情→合法分组加入→更新目录→开始阅读→返回书架→分组内搜索→重启保持）通过；**GAP-008 确认**（输入「全部」/13 字失败后 `books` 新增《苍穹剑录》4 章、`book_groups` 空、书架已出现，截图 08～11、`db-after-invalid-group`）；**GAP-009 确认**（宽屏 07/窄屏 33 残留「正在加载详情…」）；**GAP-010 确认**（发现页空回车无反应 04、夹具空词返回 3 条 06、真实源空词 26 报「全部源失败：…：书源规则未匹配」）；**GAP-011 确认**普通路径（09/11/21 英文前缀；25 `SourceFailed` 为中文；禁用源详情/空目录更新离线未自然触发，静态+host-a 探针确认）；**GAP-012 确认**（21 坏源→22 切好源分类 Ready 仍残留→23 点分类书单后清；窄屏 30 卡片通用文案）；OBS-006/OBS-007 静态维持；新增 OBS-008（真实源全失败与空结果占位并存）。
- 受限未执行：Android `aarch64-linux-android` check（离线缺 `android-activity v0.6.2`，exit 101）、fixture 200 源（缺 `corpus/private/unique.json`，exit 2）、托管 CI、真实外网书源；报告如实登记，未冒充通过。
- 集成：主机 A 在独立干净集成工作树 `/home/user/Doubao/chats/38461405970773506-integrate-vs04-20261227` 核对 A/B 差异仅文档/证据（56 个 `remote-vs04-b*` 文件、37 张 PNG 齐全、`git diff --check` 通过），快进合入 `main` 并回填本索引/矩阵；无业务代码/UI/schema/依赖改动；VS-04 暂不判 A。

## 11. VS-04 修复方案（历史规划快照；后已实施并复核完成，见 §12/§13）

- 方案文档：`docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md`（v1.0，2026-12-27，创建时状态：已整理·待确认启动；后续已完成并经主机 B 两轮复核，见 §12/§13）。
- 用户决定：**GAP-012 移交 VS-16**；GAP-008（P1）、GAP-009/010/011（P2）与 OBS-008 纳入 `XY-PLAN-019`；OBS-005 随 GAP-004 暂停，OBS-006/OBS-007 默认不纳入。
- 方案范围：问题事实/根因、修复设计、测试断言、文件/行数边界、规范与最新整合原型约束、主机 A/B 分工与资源估算（估算非性能实测）、真实 UI 验收最小集、可直接转发提示词（§8）、文档同步清单（§6）。
- 执行状态：**未启动、未改业务代码/UI/schema/依赖**；尚未产生 `docs/test/evidence/vs04-gap-fix-20261227/` 或 `XY-IMPL-060`；待用户确认启动后按方案执行；GAP-012 不在本轮修复。
- 当前结论：VS-04 暂不判 A；主机 A 实现 + 主机 B 复核通过并回填 `XY-IMPL-060` 后才可重新判定。

## 12. VS-04 GAP-008～011 修复与 N1～N3 复核证据（2026-12-27）

- 状态同步：`XY-PLAN-019` 已由主机 A 实现并经主机 B 复核生效；复核新增 N1/N3/N2，用户确认一起修，方案 `docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md`（已确认启动·主机 A 实施中，主机 B 复核待执行）；GAP-012 仍移交 VS-16；VS-04 暂不判 A。
- 主机 A：`task/vs04-gap-fix-a @ b269e10`（父 `aaf3680`），证据 `docs/test/evidence/vs04-gap-fix-20261227/host-a/`：报告 `host-a-validation.md`，日志 `host-a-cargo-test-vs04-gap-fixes.txt`（3/0）、`host-a-cargo-test-lib.txt`（30/0）、`host-a-cargo-test-regression.txt`（1/0、6/0、2/0）、`host-a-format-and-gates.txt`（fmt/`ui_gate` 742 0/0、`engine_gate` v1.6 0/0）、`host-a-cargo-check-desktop-tests.txt`（exit 0）；实现 GAP-008 写前分组校验、GAP-009 详情消息纯助手、GAP-010/OBS-008 空词与状态投影、GAP-011 `safe_error_text` 安全中文。
- 主机 B：`origin/task/vs04-gap-fix-b @ bf26521`（父 `b269e10`，仅新增 60 个证据文件）：报告 `docs/test/evidence/vs04-gap-fix-20261227/remote-b.md`，日志 `remote-b-*.txt`（桌面测试/build、根 workspace/非 root、目标/回归、fmt/门禁、app/重启日志、DB 快照、受限项），夹具 2 份 JSON，真实 UI 截图 37 张 `remote-b-screenshots/`（含 N1 截图 28/38、N2 01~03/32/40、N3 25）；自动化桌面壳 34 passed/2 ignored、根 412 passed/1 failed 既有 root 权限项 `nobody` 同二进制 7/7 有效 413/0、app lib 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0；结论 GAP-008～011 + OBS-008 行为修复均真实生效；新增 N1（P2）、N3（P3）、N2（P3）。
- 待补：N1～N3 修复后主机 A 轻量日志（`host-a/n1n3n2-*`）与主机 B 二轮复核报告/截图（`remote-b-n1n3n2*`）；合并后回填 `XY-IMPL-060` 与最终 VS-04 判定。

## 13. VS-04 最终复核与收口（2026-12-27，N1～N3 关闭，VS-04 判 A）

- 状态：`XY-IMPL-060` 已完成；**GAP-008/009/010/011 + OBS-008 + N1/N2/N3 全部关闭，VS-04 判定为 A**；GAP-012 移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入。
- 主机 A 修复补充：`task/vs04-gap-fix-a @ 94c810f`（N1～N3，父 `f72a336` 方案、`b269e10` GAP 修复）；主机 A N1～N3 日志 `docs/test/evidence/vs04-gap-fix-20261227/host-a/n1n3n2-*`（`vs04_gap_fixes` 3/0、app lib 30/0、回归 1/0、6/0、2/0、fmt/两门禁 0/0、桌面 check exit 0）。
- 主机 B 二轮：`origin/task/vs04-gap-fix-b-r2 @ bfcecfd`（父 `94c810f`，仅新增 39 个 `remote-b-n1n3n2*` 文件，22 张截图 `remote-b-n1n3n2-screenshots/`）：报告 `remote-b-n1n3n2.md`（N1 通过：12/17/54/56；N3 通过：20/21/22/27/55；N2 通过：02/03/05/10/11；GAP 快速回归通过：18/26/30/43、GAP 回归前后 DB 一致）；日志 `remote-b-n1n3n2-*.txt` 与夹具/DB 快照；自动化桌面壳 34 passed/2 ignored、根 418 passed/1 failed 既有 root 权限项 `nobody` 7/0 有效 419/0、`vs04_gap_fixes` 3/0、app lib 30/0、fmt/两门禁 0/0；受限项见报告 §4。
- 集成：独立干净集成工作树合并 `task/vs04-gap-fix-a`（快进）后合并 `task/vs04-gap-fix-b`（`b4d840a`）与 `task/vs04-gap-fix-b-r2`（`f6de6f0`），提交 `XY-IMPL-060` 与文档收口并推送 `main`；集成复验日志 `host-a/integration-checks.txt`（fmt/两门禁 0/0、`git diff --check` 通过）；未 force push、未改写历史。

## 14. VS-05 订阅阅读主机 A 初检证据（2026-12-27，待主机 B 复核）

- 审计基线：`main 2091113`（VS-04 收口后），工作树 `/home/user/Doubao/chats/38461405970773506-vs05-audit-a-20261227`，分支 `task/vs05-audit-a`（基于 `2091113`，本批仅新增审计文档/证据，不改业务代码/UI/schema/依赖）；待推送该 `task/*` 分支，不改 `main`。
- 详表：`07_vs05_audit.md`；初检缺口：**GAP-013（D-P1，探针确认）**、**GAP-014（D/E-P2，探针+既有截图确认）**、**GAP-015（D/UI-P2，静态发现，待 host-b 真实 UI 确认）**；观察项 OBS-009～011；C 边界见 `07_vs05_audit.md §5` 与 `03_gap_register.md`。
- 主机 A 日志（`host-a/`）：
  - `vs05_probe.txt`：临时只读探测测试 **1 passed / 0 failed**（源码 `crates/xy-reader-app/tests/vs05_probe.rs` 运行后已删除，不入库）；输出 `empty_add_error=invalid input: 订阅地址不能为空`、`refresh_failure_error=chapter content unavailable: 模拟订阅抓取失败: fixture://feed/fail.xml`、`refresh_failure_stored_error` 同串、`article_manual_mark_read save_ok=true is_read_after=false progress_after=0`、单页文章 `page_count=1 next_ok=false mark_save_ok=true is_read_after=false`、`probe_done=1`；
  - `vs05_d_subscription.txt`：**1 passed / 0 failed**（夹具添加/幂等更新、两次刷新 3→4 保留已读进度、失败保留旧条目、文章末页已读、音频/漫画进度、重启保持）；
  - `vs05_u_p4_dictionary_feed_host.txt`：**2 passed / 0 failed**（本地回环真实 RSS/Atom 刷新、500/坏 XML 保留旧条目与安全错误）；
  - `vs05_app_lib.txt`：**30 passed / 0 failed**；
  - `vs05_net_feed_fetch.txt`：**4 passed / 0 failed**（RSS/Atom 解析、4xx 不重试、非 http 拒绝、解析失败安全）；
  - `vs05_format_and_gates.txt`：根/桌面壳 fmt exit 0、`ui_gate` `app.slint=742 行；errors=0 warnings=0`、`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0。
- 主机 A 未执行：桌面壳完整构建/测试、根 workspace 全量、真实 UI 截图（交 8 GiB 主机 B）；真实外网订阅源（仅本地回环自动化覆盖）；Android NDK、fixture 200 源私有语料、托管 CI 仍受限。
- 主机 B 复核提示词：见 `07_vs05_audit.md §7`；约定分支 `task/vs05-audit-b`（基于 `origin/task/vs05-audit-a` 最新提交，只新增 `remote-vs05-b*` 证据），待回传后由主机 A 汇总确认 GAP-013/014/015、观察项与新增问题，再交用户确认修复批次。

## 15. VS-06 基础维护主机 A 初检 + 主机 B 复核证据（2026-12-27/28，复核已完成）

- 审计基线：`task/vs05-audit-a @ 5fa9943`（基于 `main 2091113` + VS-05 初检文档），工作树 `/home/user/Doubao/chats/38461405970773506-vs06-audit-a-20261227`，分支 `task/vs06-audit-a`（仅新增审计文档/证据，不改业务代码/UI/schema/依赖，不改 `main`）。
- 详表：`08_vs06_audit.md`；初检缺口：**GAP-016（D/E-P2，维护页错误文案直出英文前缀/OS 错误/缓存 key/绝对路径）**、**GAP-017（D/UI-P2，关闭维护页重进备份区虚假显示「已取消恢复」）**；观察：OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡高度偏紧待 host-b 真实 UI 确认）、OBS-014（备份无清理/每次进页同步解析全部备份）；C 边界见 `08_vs06_audit.md §5` 与 `03_gap_register.md`。
- 主机 A 日志（`host-a/`）：
  - `vs06_probe.txt`：临时只读探针 1 passed / 0 failed（源码 `crates/xy-reader-app/tests/vs06_probe.rs` 运行后已删除，不入库）；输出 `initial_backup_message=None`、`after_close_reopen_backup_message=Some("已取消恢复")`、`backup_id=backup-1000`、`diagnostics_report_path=/tmp/.tmpDJWOff/cache/diagnostics/xingyue-diagnostic-2000.txt`、`diagnostics_message_contains_abs_path=true`、`restore_incompatible_error=invalid input: 备份格式版本不兼容: 99（当前支持 1）`、`export_backup_error_display=chapter content unavailable: Not a directory (os error 20)`、`export_diagnostics_error_display=storage error: 创建诊断目录失败：File exists (os error 17)`、`clear_cache_error_display=storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：remove /tmp/.tmpDJWOff/cache/cache-blobs/blocked failed: Is a directory (os error 21)`、`clear_cache_snapshot_error=Some("清理音频缓存失败：storage error: ...")`、`probe_done=1`；
  - `vs06_e_basic_maintenance.txt`：**7 passed / 0 failed / 0 ignored**（当前 uid=1234 非 root，既有 chmod 0o555 用例通过，未声称 root 全绿）；
  - `vs06_q_cache_maintenance.txt`：**3 passed / 0 failed**；
  - `vs06_r_appearance.txt`：**5 passed / 0 failed**；
  - `vs06_n_export_diagnostics.txt`：**3 passed / 0 failed**；
  - `vs06_app_lib.txt`：**30 passed / 0 failed**；
  - `vs06_format_and_gates.txt`：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；schema v11 无 `0012+`；`bindings/maintenance.rs=436`、`MaintenancePage.slint=527`、`bindings/appearance.rs=159`。
- 主机 A 未执行：桌面壳完整测试、根 workspace 全量、真实 UI 与截图（交主机 B）；Android NDK、fixture 200 源私有语料、托管 CI、真实外网受限。
- 主机 B 复核（已完成，2026-12-28）：分支 `task/vs06-audit-b @ c16ddf8`（基于 `daed518`），历史提示词见 `08_vs06_audit.md §7`；只读复核仅新增 `remote-vs06-b*` 证据，已由主机 A 将证据合入 `task/vs21-audit-a` 最新审计链并同步文档。
- **主机 B 复核证据（2026-12-28）**：
  - 报告：`remote-vs06-b.md`；源码/测试命令、环境、真实 UI 主链路与限制。
  - 日志（15 份）：`remote-vs06-b-environment.txt`、`remote-vs06-b-desktop-build.txt`、`remote-vs06-b-desktop-test.txt`、`remote-vs06-b-workspace-test.txt`、`remote-vs06-b-e_basic_maintenance.txt`、`remote-vs06-b-e_basic_maintenance-nonroot.txt`、`remote-vs06-b-q_cache_maintenance.txt`、`remote-vs06-b-r_appearance.txt`、`remote-vs06-b-n_export_diagnostics.txt`、`remote-vs06-b-app-lib.txt`、`remote-vs06-b-xy-doctor.txt`、`remote-vs06-b-fmt-gates.txt`、`remote-vs06-b-app-log.txt`、`remote-vs06-b-db-after-cache-failure.txt`、`remote-vs06-b-db-final.txt`。
  - 截图（36 张）：`remote-vs06-b-screenshots/01_bookshelf_initial.png` ～ `36_reader_page2_progress_saved.png`（关键：10/17/18/19/20/32 GAP-016，15/25 GAP-017，16/23 OBS-012，04/11/23/29 OBS-013→GAP-082，34 OBS-014，09 GAP-081，33 重启干净）。
  - 结论：桌面壳 34/0/2 ignored；根 418/1（既有 root 权限项，`nobody` 7/0 有效 419/0）；`q_cache_maintenance` 3/0；`r_appearance` 5/0；`n_export_diagnostics` 3/0；`xy-reader-app --lib` 30/0；`xy-doctor` 7/0；fmt exit 0；`ui_gate` 742 0/0；`engine_gate` v1.6 0/0；schema v11；确认 GAP-016/017 与 OBS-012/013/014，新增 GAP-080/081/082；VS-06 暂不判 A，待用户确认修复批次。

## 16. VS-07 统计与首页续读（合并 VS-14/VS-20/Phase 1 首页）主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机暂不可用）

- 审计基线：`task/vs06-audit-a @ daed518`，工作树 `/home/user/Doubao/chats/38461405970773506-vs07-audit-a-20261227`，分支 `task/vs07-audit-a`（基于 `daed518`，仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`；待推送该 `task/*` 分支）。
- 详表：`09_vs07_audit.md`；初检缺口：**GAP-018（D/UI-P2）** 首页阅读记录行按 record 下标错查仅含 recent（≤3）的 `home_book_ids` 致错书/越界无响应，『全部记录』映射 `open-home-book-detail(0)` 打开 recent[0] 非 records[0]，维护页「阅读记录」入口进首页后「查看书架」经 `close-home` 回维护页；**GAP-019（D/E-P2）** 首页错误文案直出 `storage error:`/`invalid input:`/`chapter content unavailable:`/`content source error:` 与源失败 `（search）`/token 细节，未走 `safe_error_text`；**GAP-020（D/E-P2）** 首页「今日一句」`HomePage.slint:557-558` 写死原型引文与《山河入卷》第二章，空数据目录截图仍展示，背离 `XY-PLAN-016 §1.2/§3` 与 `XY-IMPL-052 §5`；**GAP-021（D/UI-P2）** 单条损坏 `reading.goal` 使 `LoadReadingHome` 整体失败，已有旧状态时清目标后不自动重载，`apply_refresh_result` 推荐成功无条件 `stale=false`/`any_ok=true` 掩盖本地失败；观察 OBS-015（目标非法输入后取消编辑校验错误残留）、OBS-016（本地日期汇总重建失败/标记读错仅 stderr，`Host::ensure_local_date_summaries` `.ok().flatten()` 吞读错与 `XY-IMPL-025 §4` 口径偏差）、OBS-017（推荐 `SearchBooks("")` 真源空词/部分源失败静默边界）、OBS-018（记录时长按秒/`chapter_index=None` 显示第 0 章/`home-today` 默认值重复标题小口径）。
- 主机 A 日志（`host-a/`）：
  - `vs07_probe.txt`：临时只读探针 1 passed / 0 failed（`crates/xy-reader-app/tests/vs07_probe.rs` 运行后已删除，不入库）；输出 `records_mapping: recent=["书A", "书B", "书C"] records=["书A", "书A", "书B", "书C"] binder_maps_record_idx_to_recent=["书A", "书B", "书C", "<无响应>"]`、`record1_is_bookA_but_binder_maps_to=Some("书B"); record3_is_bookC_but_binder_maps_to=None`、`goal_cancel_after_invalid: editing=false error_still=Some("每日阅读时长请输入 1～上限范围内的整数")`、`corrupt_goal_load: error=Some("invalid input: 阅读目标 JSON 无效：expected ident at line 1 column 2") total_books=3 today_read_ms=0 recent_len=3 records_len=4`、`after_clear_corrupt_goal_without_refresh: error=None total_books=3 ...`、`refresh_storage_error: error=Some("storage error: network down") stale=true recs_kept=3`、`refresh_all_sources_failed: error="测试源（search）：搜索词为空 token=secret" stale=true contains_stage=true contains_secret=true`、`open_bad_book_status=Error last_error=Some("chapter content unavailable: content source error: simulated failure for chapter 01a2b7be-0827-77e2-8241-bfecaf6fa7d1")`、`fresh_corrupt_goal_load: error=Some("invalid input: ...") total_books=0 today_read_ms=0 recent_len=0 records_len=0 recommendations=3`；
  - `vs07_f_home_statistics.txt`：**4 passed / 0 failed / 0 ignored**；
  - `vs07_m_home_completion.txt`：**3 passed / 0 failed / 0 ignored**；
  - `vs07_s_vs20_home_goal.txt`：**7 passed / 0 failed / 0 ignored**；
  - `vs07_app_lib.txt`：**30 passed / 0 failed / 0 ignored**；
  - `vs07_format_and_gates.txt`：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；schema v11 无 `0012+`；`HomePage.slint=596`、`bindings/home.rs=413`、`features/home/feature.rs=338`、`page_ui.slint HomeUi=13 属性/12 回调`。
- 主机 A 未执行：桌面壳完整测试、根 workspace 全量、真实 UI 截图（交主机 B）；Android/Windows 实机、真实外网、fixture 200 源私有语料、托管 CI 受限；首页书签区块/本周阅读/累计读完/连续天数/进度百分比不在 `XY-PLAN-016` Phase 1 首页范围（`XY-IMPL-042 §4.3`），独立记录页与真实发现/推荐源后续接入。
- 主机 B 复核提示词：见 `09_vs07_audit.md §7`；约定分支 `task/vs07-audit-b`（基于 `origin/task/vs07-audit-a` 最新提交，只新增 `remote-vs07-b*` 证据）；VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）主机 B 复核仍待另一台主机恢复后执行。


## 17. VS-08 书签主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机暂不可用）

- 审计基线：`task/vs07-audit-a @ 6d344e9`，工作树 `/home/user/Doubao/chats/38461405970773506-vs08-audit-a-20261227`，分支 `task/vs08-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`；待推送该 `task/*` 分支）。
- 详表：`10_vs08_audit.md`；初检缺口：**GAP-022（D/UI-P2）** 独立书签页「← 书架」经 `routes.back()` 实际回「设置与维护」（唯一入口为维护页功能入口，注释写“返回回到维护页”；仅启动恢复路径回书架），源码+旧构建辅助 UI 截图确认；**GAP-023（D/UI-P2）** 独立页 `BookmarksPage.slint:58` 说明写“全部书签按书籍与阅读位置排序”，实际 `list_bookmarks(None) ORDER BY updated_at DESC, created_at DESC` 最近更新排序、可跨书交错（探针 `global_order` 确认），与 `XY-IMPL-009`“最近更新排序”相反；**GAP-024（D/E-P2）** 书签 Feature 5 处 `error.user_message()` + Binder `bookmark.rs:83/156/255` + 阅读抽屉 `reader.rs:1882/1918` 直出错误，探针实测 `storage error: SQLITE_BUSY: database is locked`、`删除书签失败：storage error: ...`、`跳转书签失败：chapter content unavailable: content source error: simulated failure for chapter <uuid>`；观察 OBS-019（`XY-SPEC-001 §3` excerpt 模糊恢复未实现，Anchor 仅 clamp 偏移无提示）、OBS-020（独立页只清界面成功条不清 Feature.message，删除失败时旧「已加入书签」可能残留）；C 边界：`偏移 N/按章节与偏移排序` 已在 `XY-IMPL-020 §7.2` 登记为不伪造第 N 屏的阶段性口径、`book_marks`/笔记/搜索/同步范围外、首页书签区块属 VS-07 后续数据切片。
- 主机 A 日志（`host-a/`）：
  - `vs08_probe.txt`：临时只读探针 1 passed / 0 failed（`crates/xy-reader-app/tests/vs08_probe.rs` 运行后已删除，不入库）；输出 `global_order=["书A|ch1|off20|t3000|u3000", "书B|ch0|off5|t2000|u2000", "书A|ch0|off10|t1000|u1000"]`、`global_matches_recent_update_order=true`、`per_book_order=["书A|ch0|off10", "书A|ch1|off20"]`、`load_all_error=Some("storage error: SQLITE_BUSY: database is locked")`、`load_all_error_is_user_message=true`、`toggle_error_display=Some("storage error: SQLITE_BUSY: database is locked")`、`toggle_binder_text=Some("toggle_error_text=storage error: SQLITE_BUSY: database is locked")`、`remove_error_display=Some("storage error: SQLITE_BUSY: database is locked")`、`remove_binder_text=Some("删除书签失败：storage error: SQLITE_BUSY: database is locked")`、`jump_status=Error`、`jump_last_error` / `jump_binder_text` 含 `chapter content unavailable: content source error: simulated failure for chapter 01a2b7d8-8a8e-7135-9c01-9ad44d5d871f`、`toggle_same_anchor_outcome=Ok(true)`；
  - `vs08_g_bookmarks.txt`：**3 passed / 0 failed / 0 ignored**（toggle 幂等+锚点跳转、清缓存保留+备份往返、删书级联删除）；
  - `vs08_related_integrations.txt`：`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0；
  - `vs08_app_lib.txt`：**30 passed / 0 failed / 0 ignored**；
  - `vs08_format_and_gates.txt`：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；schema v11 无 `0012+`；`BookmarksPage.slint=202`、`ReaderPage.slint=1489`、`bindings/bookmark.rs=259`、`features/bookmark/feature.rs=134`、`state.rs=10`、`bookmark_store.rs=117`；
  - `vs08_summary.txt`：以上日志汇总；`vs08_prescreen_notes.txt` + `vs08_prescreen_{bookmarks_list,back_returns_maintenance,toc_bookmarks,maintenance_entry}.png`：旧构建（2026-12-26 05:41，`/home/user/.cache/xy-slice-target/debug/xingyue-reader-slice`）补充 UI 预观察，已注明早于 `31c9407` 但书签页差异经 `git diff 413ba71 31c9407` 仅为 PaperButton/字体、文案/路由/错误逻辑未变，**不作为当前基线正式复核截图**。
- 主机 A 未执行：桌面壳完整测试、根 workspace 全量、当前基线构建真实 UI 截图（含删除确认弹层/错误文案/宽窄屏/深浅主题，交主机 B）；Android/Windows 实机、真实外网、fixture 200 源私有语料、托管 CI 受限。
- 主机 B 复核提示词：见 `10_vs08_audit.md §7`；约定分支 `task/vs08-audit-b`（基于 `origin/task/vs08-audit-a` 最新提交，只新增 `remote-vs08-b*` 证据）；VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）、VS-07（`task/vs07-audit-b`）主机 B 复核仍待另一台主机恢复后执行。

## 18. VS-09 规则管理主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs08-audit-a @ 10a7d4f`，工作树 `/home/user/Doubao/chats/38461405970773506-vs09-audit-a-20261227`，分支 `task/vs09-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`；待推送该 `task/*` 分支）。
- 详表：`11_vs09_audit.md`；初检缺口：
  - **GAP-025（B/D-P2）** 词典规则编辑重命名撞已存在名称时，`rule_store.rs` UPDATE 分支未捕获 `UNIQUE` 返回 `storage error: UNIQUE constraint failed: dict_rules.name`（探针 `dict_dup_update_display`），违反 `XY-IMPL-010 §1`「词典名称唯一、重复保存返回明确错误」；
  - **GAP-026（D/E-P2）** `RuleFeature` 用 `error.user_message()`、Binder 删除/启停用 `error.to_string()` 覆盖，规则错误直出 `invalid input:`/`storage error:`/正则多行英文解析/内部 ID；探针实测 `invalid input: 规则名称不能为空`、`invalid input: 正则表达式无法编译: regex parse error: …`、`invalid input: replace rule not found: missing-rule-id`；旧构建辅助截图错误条直出；
  - **GAP-027（D/UI-P2）** `on_cancel_rule_edit` → `RuleNavAction::Close`，宽屏/窄屏点「取消」、Esc、Alt+Left 退出整个规则页回维护页/书架而非退出编辑回列表，与 `XY-IMPL-020 §10` Esc 取消编辑口径相反（旧构建辅助截图 `vs09_prescreen_after_cancel.png` 落回设置与维护页）；
  - **GAP-028（D/UI-P2）** 规则页结构/文案偏离最新整合原型（`规则中心`/三分类页签/卡片三按钮 vs 原型「规则」计数副标题/分组单列表+右侧开关/右栏规则类型·作用范围·匹配模式下拉+重置/保存；缺规则类型/匹配模式选择与重置，词典/字典术语混用，说明称立即保存而实际显式保存且 TXT 规则仅新导入生效），`XY-IMPL-020` 三页签记录不豁免原型差异、`XY-PLAN-016 Phase 7` 未登记规则页对齐验收；
  - **GAP-029（D/UI-P2）** 编辑字段仅 placeholder 作标签，超时 `3000`/排序 `0` 预填值无可见标签（辅助截图裸数字）、`匹配模式`占位歧义、开关仅按钮文字；
  - 观察 **OBS-021**（`RuleFeature` 失败不清旧 `message`，探针 `save_empty_both_present=true`，同页绿成功条+红错误条并存）、**OBS-022**（`timeout_ms` 存而校验不用，`ReplaceRuleTextFilter` 未消费）、**OBS-023**（TXT 章节/卷名坏正则 `(` 保存不校验，探针 `txt_bad_regex_saved=true`，导入跳过）；
  - C 边界：规则导入导出/调试器/正则测试器/高亮标签/规则订阅属 `XY-IMPL-010` 范围外；`XY-DESIGN-004` 215 行「P0 不实现列表/编辑 UI」为历史阶段口径；规则执行/TXT 解析/词典查词归 VS-10/13/21，本片仅核对下游接线与回归；三页签既有实现不豁免与最新原型差异；旧构建辅助截图非正式复核。
- 主机 A 日志（`host-a/`）：
  - `vs09_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs09_probe.rs` 运行后已删除，不入库）；输出 `save_ok_message=Some("已保存替换净化规则")`、`save_empty_display=Err("invalid input: 规则名称不能为空")`、`save_empty_message_still=Some("已保存替换净化规则")`、`save_empty_both_present=true`、`toggle_message=Some("已停用规则「正常规则」")`、`bad_regex_display=Err("invalid input: 正则表达式无法编译: regex parse error:\n    (\n    ^\nerror: unclosed group")`、`bad_regex_message_still=Some("已停用规则「正常规则」")`、`dict_dup_create_display=Err("invalid input: 词典规则名称已存在: 词典甲")`、`dict_dup_update_display=Err("storage error: UNIQUE constraint failed: dict_rules.name")`、`missing_update_display=Err("invalid input: replace rule not found: missing-rule-id")`、`txt_bad_regex_saved=true`；
  - `vs09_h_rules.txt`：`h_rules` **3 passed / 0 failed / 0 ignored**（三分类 CRUD/排序/启停、非法输入拒绝、清缓存保留+备份往返+不影响阅读）；
  - `vs09_related_integrations.txt`：`i_rule_application` **4 passed / 0 failed**、`t_vs21_dictionary` **2 passed / 0 failed**、`u_p4_dictionary_feed_host` **2 passed / 0 failed**（合计 8/0）；
  - `vs09_app_lib.txt`：`xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**；
  - `vs09_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；迁移 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`、无 `0012+`；`RulePage.slint=539`、`bindings/rule.rs=541`、`features/rule/feature.rs=203`、`state.rs=12`、`rule_store.rs=335`、`model/source/rule.rs=191`；
  - `vs09_prescreen_{rules_empty,rules_new,save_error,after_cancel}.png`：旧构建（2026-12-26 05:41，`/home/user/.cache/xy-slice-target/debug/xingyue-reader-slice`，隔离数据目录 `/tmp/vs09-old-data`，Xvfb `:99`）补充 UI 预观察；`git diff 413ba71 31c9407` 显示规则页仅 PaperButton/PaperIconButton 控件替换、标题字体/高度与绑定导入路径调整，未改路由/错误/取消/字段语义；**不作为当前基线正式复核截图**，当前基线正式 UI 交主机 B。
- 主机 A 未执行：桌面壳完整测试、根 workspace 全量、当前基线构建真实 UI 截图（三类规则入口/宽窄屏/编辑/错误/取消/Esc/原型差异，交主机 B）；Android/Windows 实机、真实外网词典源、fixture 私有语料、托管 CI 受限。
- 主机 B 复核提示词：见 `11_vs09_audit.md §7`；约定分支 `task/vs09-audit-b`（基于 `origin/task/vs09-audit-a` 最新提交，只新增 `remote-vs09-b*` 证据）；VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）、VS-07（`task/vs07-audit-b`）、VS-08（`task/vs08-audit-b`）主机 B 复核仍待另一台主机恢复后执行。

## 19. VS-10 替换净化应用主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs09-audit-a @ c73b24c`，工作树 `/home/user/Doubao/chats/38461405970773506-vs10-audit-a-20261227`，分支 `task/vs10-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`12_vs10_audit.md`；初检缺口：
  - **GAP-030（D+B-P2）** 刷新/重试当前章复用已过滤章节对象，`scope_matches` 按过滤后标题重判作用域；探针 `first_open title=Some("第1章 保留") text="Z"` → `retry_current ok=true title=Some("第1章 保留") text="X"`（`begin_retry_current`/`on_refresh_current_chapter` 路径）；
  - **GAP-031（D+B-P2）** 同 `sort_order=0` 启停/编辑改变 `updated_at`（SQL 次级排序 `updated_at DESC`）导致生效顺序与输出漂移；探针 `order_before names=["乙变丙", "甲变乙"] text="乙丙"` → `order_after names=["甲变乙", "乙变丙"] enabled=[("甲变乙", true), ("乙变丙", true)] text="丙丙"`；
  - **GAP-032（B+D-P2）** 历史/外部空 `pattern` 无运行期防护，字面量/空正则逐字符插入膨胀；探针 `empty_literal_text="X甲X乙X" chars=5`、`literal_and_empty_regex_text="YXYAYXYBYXY"`（旧审计 10-2 复核）；
  - **GAP-033（D+E-P2）** `ReplaceRuleTextFilter::filter_chapter` 读取规则表失败静默返回未净化正文，无日志/状态/错误通道，违背 `XY-ENG-001 §7.3`（旧审计 10-1 复核）；
  - **GAP-034（D/UI-P2）** 最新整合原型阅读选项「替换净化」行（`ui-prototype-paper-ink-integrated-v1.html:6180`）与 `purifyReaderChapter()` toast（`:6211-6214`）缺失；当前 `ReaderPage.slint:909-915` 阅读菜单 6 项无净化、无 `ReaderUi` 回调/后端手动重净用例；
  - 观察 **OBS-025**（保存过滤后坐标，停用规则重开 `offset=4` 字符由过滤文本 `B` 落到原文 `A`；记录已声明 clamp，待产品确认）、**OBS-026**（每章每条规则重复编译正则，旧审计 10-3）；OBS-022 沿用 VS-09。
- 主机 A 日志（`host-a/`）：
  - `vs10_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs10_probe.rs` 运行后已删除，不入库）；输出 `capture_text="[123]结束"`、上述 GAP-030/031/032 与 OBS-025 全部实测值；
  - `vs10_i_rule_application.txt`：`i_rule_application` **4 passed / 0 failed / 0 ignored**；
  - `vs10_h_rules.txt`：`h_rules` **3 passed / 0 failed / 0 ignored**；
  - `vs10_app_lib.txt`：`xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**；
  - `vs10_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；迁移 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`、无 `0012+`；文件行数 `chapter_text_filter_port.rs=19`、`load_chapter.rs=197`、`replace_filter.rs=108`、`rule_repository.rs=86`、`rule_store.rs=335`、`features/reader/feature.rs=708`、`ReaderPage.slint=1489`、`bindings/reader.rs=2170`、`assemble.rs=257`。
- 主机 A 未执行：当前基线桌面壳构建与真实 UI 截图（自动过滤/规则改停重开/刷新 GAP-030/菜单无净化 GAP-034/宽窄屏，交主机 B）、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、真实外网源、fixture 私有语料、托管 CI；探针为隔离内存/临时目录测试，不改生产代码。
- 主机 B 复核提示词：见 `12_vs10_audit.md §7`；约定分支 `task/vs10-audit-b`（基于 `origin/task/vs10-audit-a` 最新提交，只新增 `remote-vs10-b*` 证据）；VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）、VS-07（`task/vs07-audit-b`）、VS-08（`task/vs08-audit-b`）、VS-09（`task/vs09-audit-b`）主机 B 复核仍待另一台主机恢复后执行。

## 20. VS-11 换源主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs10-audit-a @ 5009d83`，工作树 `/home/user/Doubao/chats/38461405970773506-vs11-audit-a-20261227`，分支 `task/vs11-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`13_vs11_audit.md`；初检缺口：
  - **GAP-035（D/UI-P2）** 换源选项 8 项（默认 95）仅存 `AppState.book_switch_options`，`on_confirm_switch_options` 只写回位掩码并 toast「换源选项已保存 · 已启用 N 项」，无 Host/Core/日志；`SwitchBookSource::execute(book_id, detail_key, now_ms)` 不接收 options，实际固定语义覆盖目标封面/简介/作者且无自定义封面/标签/备注/每书阅读设置/删除已下载章节后端路径（`XY-DESIGN-006 §4.9` 已登记会话级边界，按本轮 UI 后端闭环口径记 D）；
  - **GAP-036（D/UI+E-P2）** 顶部 `⋮` 菜单 `CHECK_AUTHOR`/`LOAD_DETAIL` 从未被读取（仅翻转掩码），候选始终全量 `load_book_detail`+`fetch_chapters`；`LOAD_CATALOG` 只显示已预取章数、`SHOW_MORE` 只控制附加行；菜单/选项切换均不写阅读日志，仅换源成功 `:846` 写 `record_reader_log`，违背 `XY-DESIGN-006 §4.3`；
  - **GAP-037（D-P2）** 逐条校验/暂停/进度为 `bindings/book_switch.rs` 约 `:657-744` 的 520ms 本地定时器，按初次 `chapter_count>0/==0` 枚举可用/失败，无后端校验调用/作者校验/失败原因；
  - **GAP-038（D/E-P2）** 探针 `same_err_display="invalid input: 目标书源与当前书源相同"`、`missing_err_display="book not found: missing-source"`，`snapshot_error` 同值投影到 UI；Feature/Binder 用 `error.user_message()`/`{error}` 未走 `safe_error_text`，换源后打开新目录/结束会话失败拼接原始 Display；
  - **GAP-039（B/D-P2）** `replace_book_with_chapters` 不清理 `content_cache_entries`（无外键）；探针 `cache_before count=1` → 换源成功 `old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true`；「删除已下载章节」选项无后端清理路径；
  - 观察 **OBS-027**（`FindBookSourceCandidates` 详情失败 `continue` 静默丢弃候选、`fetch_chapters(...).unwrap_or(0)` 吞目录错误）；**OBS-028**（切换失败 `snapshot_message=Some("正在切换书源…")` 与 `snapshot_error` 并存投影）；
  - C 边界：`XY-IMPL-012` 旧路径 `apps/reader-slice` 不记缺陷；单源 `⋮` 置顶/禁用/详情为占位、候选不显示最新章节/匹配章节/字数/失败原因、分组筛选会话级本地状态在 `XY-IMPL-044`/`XY-DESIGN-006 §4.9` 已登记。
- 主机 A 日志（`host-a/`）：
  - `vs11_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs11_probe.rs` 运行后已删除，不入库）；输出上述 `cache_before`、`candidates`、`same_err_display`/`snapshot_message`/`snapshot_error`、`missing_err_display`、`source_preserved=true`、`switch_ok source=星阅备用源 chapters=5`、`after_switch old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true`、`progress chapter=0 offset=4 title="第一章 山雨欲来"`、`bookmark chapter_id_matches_new=true chapter_index=0 offset=4`；
  - `vs11_j_book_switch.txt`：`j_book_switch` **2 passed / 0 failed / 0 ignored**（正常换源保 book_id/进度/书签/新目录可读；非法同源/缺失目标回滚保旧源）；
  - `vs11_app_lib.txt`：`xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**；
  - `vs11_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0（临时探针删除后复跑根 fmt）；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；迁移 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`、无 `0012+`；文件行数 `switch_book_source.rs=132`、`find_book_source_candidates.rs=62`、`content_relocation.rs=57`、`features/book_switch/feature.rs=168`、`bindings/book_switch.rs=907`、`app_state.rs=172`、`book_store.rs=365`、`ReaderPage.slint=1489`、`j_book_switch.rs=152`。
- 主机 A 未执行：当前基线桌面壳构建与真实 UI 截图（换源选项/菜单/校验/错误条/缓存验证/宽窄屏，交主机 B）、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、真实外网源、fixture 私有语料、托管 CI；探针为隔离内存/临时目录测试，不改生产代码。
- 主机 B 复核提示词：见 `13_vs11_audit.md §7`；约定分支 `task/vs11-audit-b`（基于 `origin/task/vs11-audit-a` 最新提交，只新增 `remote-vs11-b*` 证据）；VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）、VS-07（`task/vs07-audit-b`）、VS-08（`task/vs08-audit-b`）、VS-09（`task/vs09-audit-b`）、VS-10（`task/vs10-audit-b`）主机 B 复核仍待另一台主机恢复后执行。

## 21. VS-12 书架管理主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs11-audit-a @ 34d93f0`，工作树 `/home/user/Doubao/chats/38461405970773506-vs12-audit-a-20261227`，分支 `task/vs12-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`14_vs12_audit.md`；范围：`XY-IMPL-013` VS-12 书架管理（置顶/取消、删除两步确认/级联、统一排序、反馈）+ 当前书架页叠加的 `XY-IMPL-022` VS-17 分组/编辑态/拖拽/信息/书架换源增量 + `XY-IMPL-046` Phase 2 卡片视觉。
- 初检缺口：
  - **GAP-040（D+UI+E-P2）** 最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:3615,3626` 明确「移出书架不会删除本地文件或阅读进度缓存」；当前 `DeleteShelfBook` 硬删 `books` 经 FK 级联清 chapters/read_progress/bookmarks/book_group_members/local_book_files 关系（实际本地文件未删），Toast 提示「相关进度与书签已清理」；探针删除前 `cache_count=2`、删除后仍 `cache_count=2` 且 `blob_exists=true`（`content_cache_entries` 无 FK 成孤儿），同时 `progress_exists=false bookmarks=0 chapters=0`；
  - **GAP-041（D+UI-P2）** `BookshelfPage.slint:451-466` 搜索行 `visible: (root.search-open || root.query != "")`，点击「收起」仅设 `search-open=false`，query 非空时行仍显示且过滤不解除；
  - **GAP-042（D+UI-P2）** `BookshelfPage.slint:558` `can-drag: root.can-drag && !root.selection-mode` 未排除 `book.pinned`、`DropArea` 未禁置顶落点，探针 Feature 返回 `invalid input: 置顶书籍不可拖拽跨区排序` / `invalid input: 拖拽目标不可为置顶书籍`，Binder 原样拼「排序未生效：{error}」；
  - **GAP-043（D+E-P2）** 错误未走 `safe_error_text`：探针 `missing_pin_display=Err("book not found: missing-vs12")`、`empty_delete_display=Err("invalid input: 书籍 ID 不能为空")`、拖拽错误带 `invalid input:`；Binder `clean_error_text` 剥前缀后仍显示内部 ID `missing-vs12`；`on_open_book`/`on_back_to_shelf` 直接拼 `{error}`；
  - **GAP-044（D+UI-P2）** 删除二次确认覆盖层 `BookshelfPage.slint:299-315` 仅按钮有 `TouchArea`，遮罩 `Rectangle`/文字无指针拦截，可能穿透触发下层卡片 `open-book`/拖拽（源码静态，待 host-b 真实 UI 复现；顺带核对移动/信息/换源遮罩）；
  - **GAP-045（D+UI-P2）** `BookshelfPage.slint:512-539` 空态仅按 `query == ""` 判断，空自定义/默认分组也显示「书架还没有书/从发现添加书籍…/去发现」；最新原型分组空态为「这个分组还没有书/切换分组…/添加分组」；
  - 观察 **OBS-029**（最新原型菜单列表视图/排序/分组管理/书架管理弹层/导入导出/添加本地书籍 vs 当前菜单分组管理/书架管理选择模式/导入-URL/书源管理/规则中心；`XY-IMPL-022 §7` 已登记 M2 布局排序 P2，导入导出/本地书归 VS-15/VS-13，不判 D）、**OBS-030**（置顶卡作者行+subtitle+封面徽标最多三处「已置顶」；`XY-IMPL-022` 卡片信息按钮描述已被 Phase 2 移除，文档滞后）；
  - C 边界：`XY-IMPL-013` 旧路径/旧测试数不记缺陷；`XY-IMPL-046 §2/§4` 卡片不新增伪造进度/状态字段；M2 布局/未读角标/私密书架/系列/下载/同步范围外；VS-17 分组/编辑态/拖拽/信息/书架换源归 VS-17（GAP-042/044 跨切片建议随 VS-17 批次收口）；VS-11 GAP-035～039 不重复编号；暂停项与 GAP-012 未动。
- 主机 A 日志（`host-a/`）：
  - `vs12_tests.txt`：`cargo test -p xy-reader-app --test k_bookshelf_management --test p_bookshelf_groups --lib --offline -j 1` 真实结果：`k_bookshelf_management` **2 passed / 0 failed / 0 ignored**；`p_bookshelf_groups` **5 passed / 0 failed / 0 ignored**；`xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**；整条命令约 3m31s（增量编译 35.96s 级）；
  - `vs12_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs12_probe.rs` 运行后已删除，不入库）；输出 `before_delete ... cache_count=2`、`after_delete cache_count=2 entries=[(Some(旧book-id), Some(旧chapter-id), "chapter"), …]`、`after_delete blob_exists=true progress_exists=false bookmarks=0 book_exists=false chapters=0`、`missing_pin_display=Err("book not found: missing-vs12")`、`empty_delete_display=Err("invalid input: 书籍 ID 不能为空")`、`pin_manual_order=1000000000000 pin_updated_at=200 pin_base=1000000000000`、`drag_pinned_source_err_display=Err("invalid input: 置顶书籍不可拖拽跨区排序")`、`drag_pinned_target_err_display=Err("invalid input: 拖拽目标不可为置顶书籍")`；
  - `vs12_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0（探针源码删除后执行）；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` 0/0；迁移 `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`、无 `0012+`；文件行数 `BookshelfPage.slint=703`、`bindings/bookshelf.rs=1129`、`features/bookshelf/feature.rs=520`、`book_store.rs=365`、`book_group_store.rs=444`、`k_bookshelf_management.rs=137`、`p_bookshelf_groups.rs=471`。
- 主机 A 未执行：当前基线桌面壳构建与真实 UI 截图（书架/卡片/搜索收起/置顶拖拽/删除确认遮罩/空分组/宽 1280×800 与窄 720×520，交主机 B）、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、真实外网源、fixture 私有语料、托管 CI；旧构建截图不作当前基线证据；探针为隔离内存/临时目录测试，不改生产代码。
- 主机 B 复核提示词：见 `14_vs12_audit.md §7`；约定分支 `task/vs12-audit-b`（基于 `origin/task/vs12-audit-a` 最新提交，只新增 `remote-vs12-b*` 证据）；VS-05（`task/vs05-audit-b`）～VS-11（`task/vs11-audit-b`）主机 B 复核仍待另一台主机恢复后执行。


## 22. VS-13 本地导入与添加 URL 主机 A 初检证据（2026-12-27，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs12-audit-a @ 8305bac`，工作树 `/home/user/Doubao/chats/38461405970773506-vs13-audit-a-20261227`，分支 `task/vs13-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`15_vs13_audit.md`；范围：`XY-IMPL-014` VS-13 本地导入与添加 URL（TXT 路径/编码/目录规则/回退/重导重定位/删书保文件/备份映射；URL 校验/发现源解析/加书架幂等更新目录）+ TXT 卷规则 `is_volume` 消费 + 最新整合原型书架「添加本地书籍」入口/模态/归组/反馈对照；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型。
- 初检缺口：
  - **GAP-046（D+E-P1）** `apps/reader-desktop/src/bindings/import_book.rs:43-79` 两个 Slint 回调直接同步调用 `import_txt`/`add_by_url`，未走 `AsyncTasks`；`add_by_url` 可同步执行发现源网络抓取，`import_txt` 按每条启用 TXT 规则各整本 `std::fs::read`+解码，逐章读取又整本重读解码，违反 `XY-ARCH-008 §5.2`；无 busy/禁用/取消，存在 UI 冻结风险。
  - **GAP-047（D+E-P2）** `features/import_book/feature.rs:39-41,64-66` 用 `error.user_message()`，`ImportPage` 直显 `root.error`；探针得 `invalid input: TXT 文件路径不能为空`、`invalid input: 仅支持导入 .txt 文件`、`invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)`、`invalid input: URL 格式无效，应包含 scheme://`、`chapter content unavailable: 当前内置示例源未收录该 URL：fixture://nope（可用示例：fixture://yanhai）`；与 GAP-019/024/026/038/043 同族，建议统一 `safe_error_text`。
  - **GAP-048（D+UI-P2）** 成功写 `message`，失败只写 `last_error` 不清 `message`；探针成功导入《残留提示》后再空路径失败，`message=Some("已导入《残留提示》：…")` 与 `error=Some("invalid input: …")` 并存，`ImportPage.slint:60-93` 同时显示绿色成功条与红色错误条。
  - **GAP-049（D+B-P2）** `add_book_to_shelf.rs:98` 对已存在 URL 书仍 `replace_book_with_chapters(..., None, &[], None, now_ms)`；`book_store.rs:243-250` 删旧章再以新 UUID 重插，`0001`/`0007` 的 `chapter_id ... ON DELETE SET NULL` 将旧进度/书签 `chapter_id` 置空。探针重复 `add_by_url("fixture://yanhai")`：`created=false chapters_before=3 chapters_after=3 old_ch1≠new_ch1`、`url_readd_progress chapter_id=None`、`url_readd_bookmarks chapter_id=None`（URL/index/title 仍在）；本地重导已有 `relocate_progress/bookmarks`，URL 路径缺重定位，应按 URL/标题/序号复用重定位并补测试。
  - **GAP-050（D+B+UI-P2）** 卷规则 `is_volume=true` 卷条被计入 `chapters`/`total_chapter_count`/导入提示且阅读目录、前后章未过滤；探针导入 1 卷 2 章得 `volume_import result_chapters=3 total_chapter_count=3`、`message=已导入《分卷书》：3 章…`；`open_at(volume idx0)` 返回 `Ready title=Some("第一卷 风起") text_len=0 text="" can_next_chapter=true`（空白页）；`load_shelf_book_info.rs:34` 过滤卷后算 2 章，计数/提示不一致，应统一卷语义并补测试。
  - **GAP-051（D+B-P2）** `import_local_txt_book.rs:73-76` 幂等键直接拼 `local-txt://{trimmed raw path}`，未规范化。探针同文件以绝对路径与 `…/sub/../重复同文件.txt` 各导一次：`first_created=true second_created=true same_book=false shelf_before=3 shelf_after=5`、`local_file_exists=true`，生成两本重复书；应先 canonicalize/规范化为绝对路径并兼容旧键。
  - **GAP-052（D+UI+E-P2）** 最新原型 `ui-prototype-paper-ink-integrated-v1.html:2108-2115,3637-3653` 为书架菜单「导入导出 / 添加本地书籍」→模态（dropzone TXT/EPUB 单/多选、不上传云端、关闭+toast）；当前 `BookshelfPage.slint:581-604` 入口为「导入 / URL」→ `Route::Import` 独立页 `ImportPage.slint`（路径输入与 URL 输入两张固定高度卡片、页内反馈），无模态；`XY-ARCH-008` 旧“Import 临时独立页”与最新原型 modal 口径冲突。原生选择器/EPUB/多选/拖放为 C 边界不判，但入口命名/形态/反馈/文档口径需产品确认并同步。
  - **GAP-053（D+B+UI-P2）** 最新原型 `:3639-3652` 本地书按文件名生成书名、归入现有分组优先「文学」否则默认/首组、关闭模态 toast；当前 `import_local_txt_book.rs:78-152` 不写 `book_group_members` 落默认组，`bindings/import_book.rs` 成功仅回填页内 `message`/清输入不关页；应先确认归组口径，首次创建单事务归入现有「文学」优先分组、重导不覆盖手动移组并补测试。
  - 观察 **OBS-031**（每次 `parse`/`parse_whole`/`fetch_text` 整本读+解码、每条启用规则重复一次、坏正则/读错误 `Err(_) => continue` 无日志；`XY-IMPL-014` 已登记整体解码为后续增强）、**OBS-032**（`XY-IMPL-014` 旧路径 `apps/reader-slice`/`xy-reader-host` 与“resolve_book_url 仅内置示例 fixture”描述滞后于当前 `xy-reader-app`/`xy-reader-local`/native 真源能力）。
  - C 边界：`XY-IMPL-014` 旧路径/旧测试数不记缺陷；系统原生文件选择器、EPUB、多选/拖放、云上传（明确不上传）、流式大文件索引/更高性能解码为记录/平台/后续增强边界；删除本地书保留源文件满足记录，移出/硬删进度缓存冲突归 VS-12 GAP-040；TXT 规则管理页归 VS-09、替换净化归 VS-10；外网真源/Android/桌面真实 UI 未执行；暂停项与 GAP-012 未动。
- 主机 A 日志（`host-a/`）：
  - `vs13_tests.txt`：`cargo test -p xy-reader-app --test l_local_import --offline -j 1` **6 passed / 0 failed / 0 ignored**（`add_book_by_url_uses_discovery_and_is_idempotent`、`backup_round_trips_local_book_file_mapping`、`deleting_local_book_cascades_file_record_but_keeps_source_file`、`import_txt_applies_enabled_toc_rule_and_reads_chapters`、`import_txt_falls_back_to_single_chapter_and_rejects_bad_inputs`、`reimport_relocates_progress_and_bookmarks_to_new_catalog`）；`xy-reader-local --lib` **0/0**（无单测目标）；`xy-reader-app --lib` **30/0/0**；编译约 3 分钟，`l_local_import` 运行 1.46s；仅有测试支持模块 `dead_code` warning。
  - `vs13_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs13_probe.rs` 运行后已删除，不入库）；输出错误原文/成功与失败提示并存、URL 重导后 `chapter_id=None`、分卷 `result_chapters=3 total_chapter_count=3` 与 `volume_open ... text_len=0 can_next_chapter=true`、重复路径变体 `same_book=false shelf 3→5`、坏正则跳过后由有效规则解析 `rule_name=卷章规则`。
  - `vs13_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0（探针源码删除后执行）；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor'] errors=0 warnings=0`；迁移 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`；`git status` 仅 `docs/test/evidence/ui-backend-audit-20261227/host-a/vs13_{tests,probe,format_and_gates}.txt` 未跟踪。
- 主机 A 未执行：当前基线桌面壳构建与真实 UI 截图（导入入口/表单/长错误/大文件卡顿/URL 添加/卷条阅读/重复路径导入/空分组与「文学」归组，宽 1280×800 与窄 720×520，交主机 B）、桌面壳完整测试、根 workspace 全量、Android NDK、真实外网书源 URL 抓取、系统原生文件选择器、Windows 实机。
- 主机 B 复核提示词：见 `15_vs13_audit.md §7`；约定分支 `task/vs13-audit-b`（基于 `origin/task/vs13-audit-a` 最新提交，只新增 `remote-vs13-b*` 证据）；VS-05（`task/vs05-audit-b`）～VS-12（`task/vs12-audit-b`）主机 B 复核队列仍待另一台主机恢复后执行。


## 23. VS-15 导出与诊断主机 A 初检证据（2026-12-28，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs13-audit-a @ 91ad38d`，工作树 `/home/user/Doubao/chats/38461405970773506-vs15-audit-a-20261227`，分支 `task/vs15-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。VS-14 首页补全已随 VS-07 综合初检完成，顺序跳过。
- 详表：`16_vs15_audit.md`；范围：`XY-IMPL-016` VS-15 应用诊断报告导出（应用版本/schema/各域计数/最近备份摘要、纯文本写 `<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`、不含正文/规则/书签备注；完整书架导出/导入、WebDAV、日志中心按 P2 边界不扩）；遵循 `XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 §5.2`、`XY-ARCH-011 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3` 与最新整合原型「我的/账户菜单→诊断模态」（约 2488/3391/3442-3449）。
- 初检缺口：**GAP-054（D+E-P2）** 报告仅 11/22 张表计数、缺平台能力矩阵摘要与最近错误摘要（`XY-ARCH-011 §5.2`/`XY-IMPL-016 §3`；探针建分组后 `content_has_group_domain_line=false` 等）；**GAP-055（D+E-P2）** `bindings/maintenance.rs:328-346` 在 Slint UI 回调同步执行 DB 计数+`latest_backup` 全量扫描解析+写文件，未走 AsyncTasks/无在途禁用（探针 `same_ms_paths_equal=true`）；**GAP-056（D+UI-P2）** 失败分支不清 `diagnostics_message`，探针成功 `20002` 后失败 `20003` 旧消息（含绝对路径）与 `last_error=storage error: 创建诊断目录失败：File exists (os error 17)` 并存；观察 **OBS-033**（损坏备份报告行直出 `invalid input: … backup-1: invalid data: 备份文件不是有效 JSON: …`；直接 `fs::write` 非临时+rename、同毫秒同名覆盖；`XY-IMPL-016` 旧 schema 9/路径/旧数字滞后）。
- 与既有缺口关系：VS-06 已登记 GAP-016（维护页错误安全文案，含 `on_export_diagnostics` 原始 `error.to_string()` 覆盖）、GAP-017（关闭重进假「已取消恢复」/跨页残留）、OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡固定高度待 host-b）、OBS-014（备份累积/进页同步全量解析）；本片不重复编号，仅补 GAP-054 内容缺口、GAP-055 线程模型与 GAP-056 失败分支残留。
- 主机 A 日志（`host-a/`）：
  - `vs15_tests.txt`：`cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1` **3 passed / 0 failed / 0 ignored**；`cargo test -p xy-reader-app --lib --offline -j 1` **30 passed / 0 failed / 0 ignored**。
  - `vs15_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs15_probe.rs` 运行后已删除，不入库）；输出 `group_name=诊断分组`、`content_has_group_domain_line=false`、`content_has_series_line=false`、`content_has_stats_line=false`、`content_has_progress_line=false`、`same_ms_paths_equal=true`、`backup_failure_line=最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`、`degraded_export_still_succeeds=true`、`write_fail_display=storage error: 创建诊断目录失败：File exists (os error 17)`、`write_fail_message_retained=诊断报告已导出：/tmp/.tmpSAsGqJ/cache/diagnostics/xingyue-diagnostic-20002.txt`。
  - `vs15_format_and_gates.txt`：根 workspace / `apps/reader-desktop` `cargo fmt --check` 均 exit 0（探针源码删除后执行）；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']` errors=0 warnings=0；schema `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`；`CREATE TABLE` 共 22 张；行数 `export_diagnostic_report.rs=94`、`diagnostics.rs=74`、`maintenance.rs=372`、`bindings/maintenance.rs=436`、`MaintenancePage.slint=527`、`n_export_diagnostics.rs=84`。
- 主机 A 未执行：当前基线桌面壳构建与真实 UI 截图（诊断卡导出/宽窄屏/长路径省略/按钮贴底/目录占用错误/成功→失败残留/有备份大库卡顿，1280×800 与 720×520，交主机 B）、桌面壳完整/根全量测试、Android/Windows 实机/真实外网/托管 CI；旧构建截图不作当前基线证据。
- 主机 B 复核提示词：见 `16_vs15_audit.md §7`；约定分支 `task/vs15-audit-b`（基于 `origin/task/vs15-audit-a` 最新提交，只新增 `remote-vs15-b*` 证据）；VS-05～VS-13 host-b 复核队列仍待另一台主机恢复后执行。


## 24. VS-16 发现页主机 A 初检证据（2026-12-28，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs15-audit-a @ bbd1ded`，工作树 `/home/user/Doubao/chats/38461405970773506-vs16-audit-a-20261227`，分支 `task/vs16-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`17_vs16_audit.md`；范围：`XY-IMPL-021` VS-16 发现页（发现入口仅 `is_enabled && is_explore_enabled`、排序/置顶/分组 chips/宽屏双栏与窄屏手风琴与 `ExploreBooksPage`/懒加载分类/分类书单夹具分页 `BOOK_PAGE_SIZE=2`/加载更多/空错重试/详情来源 `DetailOrigin::Discover` 与返回恢复/编辑四字段/刷新源/发现搜索进 Search 并返回/示例源默认关闭且 `XINGYUE_SLICE_SEED_SAMPLE=1` + 标记防复活/`cache_entries` TTL 30 分钟不进备份）+ 最新整合原型发现页段落 + 用户要求遵守架构、UI 架构、其他文档规范与最新整合原型。
- 初检缺口：
  - **GAP-012（既有，D+UI-P2，确认仍存在）**：`select_source` 坏源失败后切正常源（分类 Ready）旧 `error="该源未配置发现入口"`、`stale=true` 仍保留（探针 `gap012_good_error/good_stale`）；`load_categories_for` 成功不清理错误/stale，共享单值跨源覆盖。
  - **GAP-057（D+UI-P2）**：`refresh_source` 分类成功后忽略 `load_books_page` 失败并写「已刷新发现源」清 error/stale（探针 `refresh_partial_error=None/stale=false/message=已刷新发现源/books Ready=1`）；违背 `XY-PLAN-006` VS-16 失败保旧并提示、`XY-ENG-001 §7.3`。
  - **GAP-058（D+UI-P2）**：`apply_entries` 不校正 `group_filter`，改分组后筛选滞留（探针 `group_filter=Some("玄幻")`、选项 `["全部","都市"]`、`visible_entries=0`、`entries_status=Ready`），列表空白且「全部」未选中。
  - **GAP-059（D+UI-P2，待 host-b）**：`DiscoverPage.slint` `SourceEditorOverlay` 外层仅 `Rectangle` 无全屏/面板 `TouchArea` 拦截（同 GAP-044 族），可穿透下层；固定 `height:396px` 无响应式/滚动，错误态 720×520 可能裁切；无遮罩点击取消。
  - **GAP-060（D+UI-P2，待 host-b）**：`on_open_sources` 未判 dirty 即弹 `DiscardExploreSource`；确认只关弹层不继续打开书源管理/关闭发现页，返回/关闭同需二次点击。
  - **GAP-061（D+UI-P2）**：`ExploreUi.entries_message`/`entries_stale` 已投影但 UI 未绑定未显示；Feature 旧 `message` 在 `load()` 成功与后续失败后不清理（探针 `msg_after_load`/`refresh_books_msg_still` 旧成功与错误并存）。
  - **GAP-062（D+B+E-P2）**：发现缓存 key 仅 source_id；书源 upsert 改 `explore_url=""` 后 `load()` 仍保留 3 分类/2 书单、缓存条目存在且无错误（探针 `rows_explore_url=""`/`cache_cats=true`/`cache_books=true`/`error=None`）。
  - 观察 **OBS-034**（`XY-IMPL-021` 旧路径/schema 10/`app.slint=819`/78 passed 滞后；`close_search` 注释称重载 Explore 实际未调用 `load()`）、**OBS-035**（来源行增加分组/类型+3 按钮 vs 最新原型仅名称+箭头、默认未选分类、`books-page-label` 未渲染、宽屏右栏无单独刷新书单）、**OBS-036**（`list_entries` N+1、`write_cache` 失败拖垮读、追加分页无 `detail_key` 去重、写后 reload 失败报失败但已写库、刷新源仅强刷当前分类页）。
  - C 边界：真实网络/JS 发现源、超时/取消/并发去重归后续源适配；源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题不在 VS-16；`cache_entries` 不进备份/不参与 `CacheRepository`；编辑仅四字段；旧文档路径/旧数字不判 D；暂停项与其它 VS 已登记缺口不重复。
- 主机 A 日志（`host-a/`）：
  - `vs16_tests.txt`：`cargo test --offline -j 1 -p xy-reader-app --test o_explore` **6 passed / 0 failed / 0 ignored**（1.79s）；`cargo test --offline -j 1 -p xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**。
  - `vs16_probe.txt`：临时只读探针 **1 passed / 0 failed**（`crates/xy-reader-app/tests/vs16_probe.rs` 运行后已删除，不入库）；输出见 `17_vs16_audit.md §3` 与 `03_gap_register.md VS-16 段`。
  - `vs16_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` 均 exit 0（探针源码删除后执行）；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 0/0；迁移 `0001`～`0011`。
- 主机 A 未执行：当前基线桌面壳构建/真实 UI 截图（宽 1280×800、窄 720×520，交主机 B）、桌面壳完整测试、根 workspace 全量、真实外网发现源、Android/Windows 实机、托管 CI；旧构建截图不作当前基线证据；探针为隔离内存/临时目录测试。
- 主机 B 复核提示词：见 `17_vs16_audit.md §7`；约定分支 `task/vs16-audit-b`（基于 `origin/task/vs16-audit-a` 最新提交，只新增 `remote-vs16-b*` 证据）；VS-05～VS-13、VS-15 host-b 复核队列仍待另一台主机恢复后执行。


## 25. VS-17 书架分组与编辑态主机 A 初检证据（2026-12-28，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs16-audit-a @ 14c1c3c`，工作树 `/home/user/Doubao/chats/38461405970773506-vs17-audit-a-20261228`，分支 `task/vs17-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`18_vs17_audit.md`；范围：`XY-IMPL-022` VS-17「书架分组与编辑态」（内置虚拟只读「全部」「默认」、自定义分组新建/重命名/排序/删除与校验、S17 选择模式批量移动/删除、拖拽与置顶边界、书籍信息只读、书架换源、`Route::BookGroups=15`/S10 与 `window-state.conf`、迁移 `0011`）+ 最新整合原型书架/分组/选择/拖拽/信息/换源/订阅源段落；遵循 `XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002` 与最新整合原型。
- 初检缺口：
  - **GAP-063（D+UI+E-P2，待产品口径）**：最新原型分组管理为书架模态（仅添加/删除、删除去向「未分组」、toast 本数、`maxlength=12`）；当前按 `XY-PLAN-007` 为独立页 S10、有重命名/上移/下移、删除去向「默认」、无本数 toast、输入无前端限长、720 行内 5 按钮被挤压。
  - **GAP-064（D+UI-P2，待 host-b 确认）**：`BookshelfPage.slint:609-641/643-700` 移动分组/书籍信息弹层仅背景 `Rectangle`，无全屏/面板 `TouchArea` 拦截（同 GAP-044/059 族），可穿透下层且遮罩点击不关闭。
  - **GAP-065（D+UI-P2，源码确认）**：`shell/window.rs:429-438` Esc/返回先判 `shelf_selection_mode` 再判 `shelf_move_menu_open`，移动弹层打开时先退选择且弹层不关（`exit_selection`/`refresh_shelf_view` 不清菜单），空选择移动错误被遮罩挡住。
  - **GAP-066（D+UI-P2，源码确认）**：`bindings/bookshelf.rs:1097-1117` 换源成功后仅 `set_shelf_info_source`，信息弹层目录数/进度/作者/加入时间仍为旧值。
  - **GAP-067（D+E-P2，探针确认）**：`0011` 只改遗留真实内置行（`is_builtin=1`/`group_code='all'/'default'`）名称，未归一标志/编码；摘要出现虚拟内置+只读“旧分组-…”影子组，移动选项选中报 `invalid data: 不能移动到内置分组`。
  - 观察 **OBS-037**（`XY-IMPL-022`/`XY-PLAN-006`/`XY-DESIGN-006 §7` 订阅源网格记录已被 `XY-IMPL-040`～`052` 按最新原型改回行式源列表覆盖，非缺功能）、**OBS-038**（BookGroupsPage 固定 `parent.height - 210px` 滚动区/输入无 `maxlength`/720 按钮挤压）、**OBS-039**（筛选切换旧 shelf 消息残留、取消重命名旧消息、Feature 刷新摘要失败成功/错误并存）。
  - C 边界：M2 布局设置、私密书架/书系/下载/WebDAV/导入导出/本地书入口不在 VS-17；VS-12 GAP-040～045 沿用原编号不重复；真实桌面 UI/Windows/Android/多源换源未执行。
- 主机 A 日志（`host-a/`）：
  - `vs17_tests.txt`：`p_bookshelf_groups` **5 passed / 0 failed**（1.43s）；`k_bookshelf_management` **2 passed / 0 failed**（1.01s）；`xy-reader-app --lib` **30 passed / 0 failed**。
  - `vs17_probe.txt`：临时只读探针 **1 passed / 0 failed**（0.08s；`crates/xy-reader-store/tests/vs17_probe.rs` 运行后已删除，不入库）；输出 `summary id=None code=all/default …`、`id=Some("legacy-all") code=Some("all") name=旧分组-legacy-a builtin=true count=1`、`id=Some("legacy-default") code=Some("default") name=旧分组-legacy-d builtin=true count=0`、`move_to_legacy_builtin_err=Some("invalid data: 不能移动到内置分组")`、`schema_version=11`。
  - `vs17_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` exit 0（探针源码删除后）；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 0/0；未改生产代码。
- 主机 A 未执行：当前基线桌面壳构建/真实 UI 截图（分组管理新建/重命名/排序/删除、选择模式批量移动/删除、移动弹层 Esc/遮罩穿透、换源后信息字段、拖拽置顶、1280×800 与 720×520，交主机 B）、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、真实多源换源、托管 CI；探针为临时 SQLite/目录隔离测试。
- 主机 B 复核提示词：见 `18_vs17_audit.md §7`；约定分支 `task/vs17-audit-b`（基于 `origin/task/vs17-audit-a` 最新提交，只新增 `remote-vs17-b*` 证据）；VS-05～VS-13、VS-15、VS-16 host-b 复核队列仍待另一台主机恢复后执行。

## 26. VS-18 缓存查看与维护补全主机 A 初检证据（2026-12-28，待主机 B 复核；另一台主机仍不可用）

- 审计基线：`task/vs17-audit-a @ e9e8a70`，工作树 `/home/user/Doubao/chats/38461405970773506-vs18-audit-a-20261228`，分支 `task/vs18-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`19_vs18_audit.md`；范围：`XY-IMPL-023` VS-18「缓存查看与维护补全」+ `XY-IMPL-051` 阅读页离线缓存浮层（六分类概览/Other 兜底、按类/全部清理、失败保留行报告阶段+key、二次确认、维护页缓存卡/分项行、账户菜单缓存入口、阅读页浮层汇总/当前章/成功日志与 toast）+ 最新整合原型账户菜单缓存入口/维护页/阅读页离线缓存段落；遵循 `XY-PLAN-006/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`。
- 初检缺口：
  - **GAP-068（D+B+UI-P2，探针确认）**：`bindings/reader.rs:898-910` 用 `content.cached && chapter_cache_entries > 0` 推断当前章；探针首次从源加载已写缓存仍 `binder_says_cached=false`（`cached=Some(false), entries=1`），清理当前章后写入他章缓存残留 `cached=Some(true), entries=1` 却 `binder_says_cached=true`；`CacheRepository` 无当前章存在性查询，`XY-DESIGN-006 §1.4`/`XY-IMPL-051` 把该推断写为现行口径。
  - **GAP-069（D+E-P2，源码确认）**：`bindings/maintenance.rs:120-131,238-247`、`on_open_maintenance→load`、`project_reader_cache` 在 UI 回调同步执行概览 SQL 与逐条 blob 删除+SQLite 删行，未走 AsyncTasks、无忙态/防重/进度/取消，违反 `XY-ARCH-011 §1.2/§6.1`；同 GAP-046/055 族。
  - **GAP-070（D+UI-P2，源码确认）**：`MaintenanceFeature::refresh_cache_overview` Ok/Err 均不清旧 `cache_message`，`reload_overview_after_clear` 失败也保留旧成功；`MaintenancePage.slint:294-307` 同屏渲染错误+成功；与 GAP-017/048/056/061/OBS-039 同族。
  - **GAP-071（D+UI-P2，源码确认，待 host-b 确认）**：阅读页离线缓存清理失败仅写全局 `error_text`，不投影 `reader-cache-error`/剩余概览；全局错误条位于 `y=height-220` 且声明在浮层之后，按 `XY-DESIGN-006` 面板尺寸 1280×800 覆盖底部按钮区/720×520 覆盖中部，待真实 UI 确认遮挡。
  - 观察 **OBS-040**（缓存错误/成功单行 elide 截断、固定高度每条 +30px，待 host-b 实测）、**OBS-041**（最新整合原型缓存模态仍写“缓存查看将在 VS-18 补齐”/仅章节封面/仅清理缓存；当前六分类维护页超出旧占位，阅读页逐章/缓存全部按已登记边界；`XY-IMPL-023` 旧路径归 GAP-004 暂停族）、**OBS-042**（部分清理失败不提示已清理 N 条，`XY-IMPL-023 §7.3` 语义已登记，建议返回部分计数/明确文案）。
  - C 边界：无逐章明细/单章清理/缓存全部章节/TTL/LRU/配额/命中率；Other 仅全部清理可删；失败不回滚已删条目；备份/恢复不含 `cache_entries`；损坏非法路径行只登记风险；真实桌面 UI/大量缓存性能未执行。
- 主机 A 日志（`host-a/`）：
  - `vs18_tests.txt`：`q_cache_maintenance` **3 passed / 0 failed**（1.34s）；`e_basic_maintenance` **7 passed / 0 failed**（2.32s）；`xy-reader-app --lib` **30 passed / 0 failed**。
  - `vs18_probe.txt`：临时只读探针 **1 passed / 0 failed**（1.01s；`crates/xy-reader-app/tests/vs18_probe.rs` 运行后已删除，不入库）；输出 `fresh_open_content_cached=Some(false) chapter_entries=1 binder_says_cached=false`、`second_open_content_cached=Some(true) chapter_entries=1 binder_says_cached=true`、`after_clear_content_cached=Some(true) chapter_entries=0 binder_says_cached=false`、`current_cleared_other_present_content_cached=Some(true) chapter_entries=1 binder_says_cached=true`。
  - `vs18_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` exit 0（探针源码删除后）；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`；未改生产代码。
- 主机 A 未执行：当前基线桌面壳构建/真实 UI 截图（账户菜单缓存入口维护页、概览刷新、六分类行/按类/全部二次确认、成功后统计与错误路径、阅读页离线缓存浮层当前章/清理成功/失败/重叠，1280×800 与 720×520，交主机 B）、大量缓存性能/主线程耗时、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、托管 CI；探针为内存库/临时目录隔离测试。
- 主机 B 复核提示词：见 `19_vs18_audit.md §7`；约定分支 `task/vs18-audit-b`（基于 `origin/task/vs18-audit-a` 最新提交，只新增 `remote-vs18-b*` 证据）；VS-05～VS-13、VS-15、VS-16、VS-17 host-b 复核队列仍待另一台主机恢复后执行。

## 27. VS-19 应用外观基础设置主机 A 初检证据（2026-12-28，待主机 B 复核）

- 审计基线：`task/vs18-audit-a @ 68520ef`，工作树 `/home/user/Doubao/chats/38461405970773506-vs19-audit-a-20261228`，分支 `task/vs19-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`20_vs19_audit.md`；范围：`XY-IMPL-024` VS-19「应用外观基础设置」（`AppearanceSettings`/主题三档/字体缩放三档/`show_covers`/`ShelfDensity`、`appearance.settings` 与 `reader.settings` 隔离、`SystemThemeSource` 与 `resolve_dark_mode`、`AppearanceFeature` 保存/失败/损坏/恢复、启动与维护页重投影、`Theme` 深浅+font-scale、书架封面/密度、侧栏主题切换）+ 最新整合原型「我的→外观」模态对照；遵循 `XY-PLAN-016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-19 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`。编号避让 `main` VS-05 B 已占用的 GAP-072/073。
- 初检缺口：
  - **GAP-074（D+UI-P2，源码确认）**：`BookshelfPage.slint:553 compact: root.density == 1` 已由 Store→Feature→Binder→UI 投影，但 `ShelfBookCard.compact`（`:104`）在卡片高度 `:123-124`/封面/标题/无封面行/网格列数间距 `:385-393` 中 0 引用；切换舒适/紧凑只改勾选与 DB `shelf_density`，书架视觉/列数/高度完全不变；`XY-IMPL-024 §1` 紧凑高度 `108/92`/大字号 `+14px` 与实现不符。
  - **GAP-075（D+E-P2，源码确认，同 GAP-069 族）**：`bindings/bookshelf.rs:38-47 load_cover_image` 对本地 `cover_url` 同步 `Path::is_file`+`slint::Image::load_from_path`；`shelf_items_with_query:126` 无条件调用（不检查 `show_covers`）；`refresh_shelf_view:266-290` 被 25+ UI 回调同步调用，无后台/代次/缓存，违反 `XY-ARCH-011 §1.2`（UI 线程不阻塞）。
  - **GAP-076（D+UI-P2，源码确认）**：`app.slint:156 toggle-theme()` 经 `MaintenanceUi` 回调进 `AppearanceFeature::set_theme_mode`（真实接线，非假按钮）；保存失败时 `run_appearance_action:71-86` 仅 stderr+重投影，错误只写 `maintenance_appearance_error`（仅 `MaintenancePage.slint:154-156` 可见）；在书架/发现/订阅/首页点击主题切换失败时无可见错误、主题保持旧值，用户误以为按钮失灵。
  - 观察 **OBS-043**（`MaintenancePage.slint:125-256` 外观区固定 256px、行高 34px、标签宽 92px、`PaperButton` preferred 38px 压缩；115% 大字号 6 字「书架显示封面」约 96.6px > 92px；`appearance-error` 单行 22px elide 截断长 JSON 错误；待 host-b 1280×800/960×700/720×520 × 100%/115% 实测）、**OBS-044**（最新整合原型 `:3413-3434` 外观模态含实时预览/主题色 4 色/显示首页开关/恢复默认，当前维护页内联仅主题三档/字体三档/封面/密度；`XY-SPEC-004` 注记与 `XY-IMPL-024 §8` 已列不做项/基础子集，按 C 边界不判 D，若以最新原型为验收唯一依据则属未实现项，待用户确认口径/同步原型注记或另立切片）。
  - C 边界：Windows 注册表系统主题仅映射单测/非 Windows `Unknown`→浅色；不监听系统主题变化；远程封面不抓取、仅本地路径/`file://`；仅 S14/S21 基础子集；字体缩放只作用应用壳层；外观挂维护页无新 Route/迁移，schema v11；外观错误细节归 GAP-016 同口径、跨进页瞬态消息归 GAP-017、错误态高度归 OBS-013 不重复。
- 主机 A 日志（`host-a/`）：
  - `vs19_tests.txt`：`r_appearance` **5 passed / 0 failed**（1.61s）；`s_vs20_home_goal` **7 passed / 0 failed**（1.89s）；`xy-reader-app --lib` **30 passed / 0 failed**。
  - `vs19_model_store_platform.txt`：`xy-reader-model settings` **14 passed / 0 failed**；`xy-reader-store --lib settings` **0 passed / 0 failed**（过滤无匹配）；`xy-reader-platform --lib system_theme` **2 passed / 0 failed**。
  - `vs19_store_tests.txt`：`xy-reader-store --lib` **20 passed / 0 failed**（0.35s）。
  - `vs19_static_checks.txt`：`compact`/`density` 全引用、`load_cover_image`/`shelf_items_with_query`/`refresh_shelf_view` 25+ 调用点、`toggle-theme`/`on_set_maintenance_appearance_theme_mode`/`run_appearance_action`/错误槽投影的 `rg` 输出。
  - `vs19_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`；未改生产代码。
- 主机 A 未执行：当前基线桌面壳构建/真实 UI 截图与交互（主题切换/侧栏切换、90/100/115%、封面开关本地/远程/缺失、密度对比、115% 维护页外观区/错误态布局、失败注入反馈、重启/备份恢复，1280×800/960×700/720×520，交主机 B）、100～300 本大封面性能压测、桌面壳完整测试、根 workspace 全量、Android/Windows 实机、托管 CI；均为只读静态/轻量隔离测试。
- 主机 B 复核提示词：见 `20_vs19_audit.md §7`；约定分支 `task/vs19-audit-b`（基于 `origin/task/vs19-audit-a` 最新提交，只新增 `remote-vs19-b*` 证据，排在 VS-18 后）；VS-05～VS-13、VS-15、VS-16、VS-17、VS-18 host-b 复核队列仍待执行。


## 28. VS-21 词典查词主机 A 初检证据（2026-12-28，待主机 B 复核）

- 审计基线：`task/vs19-audit-a @ 8e679fd`，工作树 `/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`，分支 `task/vs21-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`21_vs21_audit.md`；范围：`XY-IMPL-026` VS-21「词典查词」+ 最新整合原型词典浮层/JS 对照；遵循 `XY-PLAN-016/017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §4.7/§4.8`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-21 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`；编号避让 `main` GAP-072/073、VS-19 GAP-074～076/OBS-043～044。
- 初检缺口：
  - **GAP-077（D+UI-P2，源码确认，待 host-b 真实 UI）**：`ReaderDictionarySheet.slint` 的 `panel` 普通 Rectangle 无拦截 TouchArea，全屏 backdrop TouchArea 在下方；点击查询词/释义/来源/底部说明等面板空白区穿透关闭浮层；兄弟浮层 `ReaderFontSettings`/`ReaderSourceOptionSheet`/`ReaderSourceGroupSheet` 均有面板拦截 TouchArea。
  - **GAP-078（D+E-P2，源码确认）**：词典查词后台任务不可取消；`RealDictionaryExecutor` 每规则 `SourceCancel::new()`、默认 15s、顺序执行多条规则；`generations.dictionary` 仅丢弃过期 UI 结果，关闭/重试/换词/离页仍遗留后台任务占用默认 4 worker `AsyncTasks`，最坏 `N×15s`，违反 `XY-ARCH-011 §1.2/§6.1`。
  - **GAP-079（D+E-P2，源码确认）**：`DictionaryFeature::format_lookup_error` 非 `RuleFailed` 走 `format!("查词失败：{other}")`，规则读取/DB 失败会显示 `storage error:` 等英文前缀/SQLite 细节，与 Feature 注释及 GAP-016/019/026 同口径不一致。
  - 观察 **OBS-045**（最新整合原型词典浮层拼音/生词本/收起/本地词库/鼠标选中触发 vs 当前 `XY-DESIGN-006 §4.8` 长按+操作条+规则六态/无拼音生词本，待用户确认口径）、**OBS-046**（滚动模式选区完全滚出视口时高亮 rect=0 但 selection-active 保持，操作条固定左上 `(8,10)`，待 host-b 实测）、**OBS-047**（`XY-SPEC-003 v1.5 §2.12` 主表 `FixtureDictionaryExecutor`/不联网滞后、`XY-IMPL-026` 旧 `apps/reader-slice`/同步夹具/旧行数滞后、「不做在线词典」术语与用户 http(s) 规则真实请求歧义）、**OBS-048**（`dispatch_dictionary_task` 忽略 `tasks.spawn` 返回 bool，队列满 256/关闭时永久 loading 无错误，跨任务系统性问题）。
  - C 边界：结果区无内部滚动（panel 无 clip/ScrollView，`XY-IMPL-026 §8` 已知）；不内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本/拼音生成；`FixtureDictionaryExecutor` 仅 `fixture://dict` 夹具路由；schema v11；不改页码/进度/书签/缓存/阅读会话；真实桌面 UI/慢网/多规则/Windows/Android/CI 未执行。
- 主机 A 日志（`host-a/`）：
  - `vs21_tests.txt`：`t_vs21_dictionary` **2 passed / 0 failed**（0.86s）；`u_p4_dictionary_feed_host` **2 passed / 0 failed**（1.06s）；`xy-reader-app --lib` **30 passed / 0 failed**；`xy-reader-rule dictionary` **2 passed / 0 failed**（0.08s，其余目标 0/过滤）；`xy-reader-store --lib` **20 passed / 0 failed**（0.35s）。
  - `vs21_static_checks.txt`：五层定位、`DictionaryLookupTask`/`dispatch_dictionary_task`/`generations.dictionary`、`RealDictionaryExecutor` `SourceCancel::new()`/15s、`AsyncTasks` 4 workers、`ReaderDictionarySheet` 面板无 TouchArea 与兄弟浮层拦截对比/无 ScrollView、`format_lookup_error` 原文、Esc/选区、原型词典浮层与 JS、文档滞后引用。
  - `vs21_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`；未改生产代码。
- 主机 A 未执行：当前基线桌面壳构建/真实 UI 截图（长按选词/操作条/六态浮层/真实规则/取消并发/面板穿透/滚动选区/响应式/115%）、桌面壳完整测试、根 workspace 全量、真实外网词典、Windows/Android 实机、托管 CI；均为只读静态/轻量隔离测试。
- 主机 B 复核提示词：见 `21_vs21_audit.md §7`；约定分支 `task/vs21-audit-b`（基于 `origin/task/vs21-audit-a` 最新提交，只新增 `remote-vs21-b*` 证据，排在 VS-19 后）；VS-05～VS-13/VS-15/VS-16/VS-17/VS-18/VS-19 host-b 复核队列仍待执行。

## 29. 阶段 3 主机 A 只读初检证据（2026-12-28，待主机 B 复核）

- 审计基线：`task/vs21-audit-a @ 01472e3`，分支 `task/stage3-audit-a`（仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`）。
- 详表：`22_stage3_audit.md`；范围：`XY-PLAN-016` Phase 0–7 增量专项（Phase 6A 设置子页、Phase 6B 搜索/缓存/日志浮层、Phase 7 滚动模式）+ 页面数据边界/Overlay/异步/错误安全/原型一致性；遵守 `XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.13.4`、`XY-SPEC-004`、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002` 与最新整合原型。
- 初检缺口：**GAP-083（D+E-P2）** 阅读搜索跳转/刷新当前章/保存进度/日志失败直出原始错误前缀与内部细节；**GAP-084（D+UI-P2）** 搜索浮层纯空白输入/正文未加载误显示「没有找到匹配内容」且无结果文案与规范不一致；OBS-049（逐键同步全章扫描）、OBS-050（原型日志上限 80/20 vs 30、`XY-IMPL-050` 未加 Phase 7 注记）、OBS-051（`AsyncTasks` 队列满溢出行为更正 OBS-048）；阶段 3 暂不判定整体 A。
- 日志/证据：
  - `host-a/stage3_format_and_gates.txt`：根/桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 0/0；schema 迁移 0001～0011（v11）。
  - `host-a/stage3_static_checks.txt`：搜索空态/trim/同步扫描、`ReadingError::user_message`、`bindings/reader.rs` 直拼错误行、Overlay 登记、页面直读 global 计数 0、组件行数、`AsyncTasks` 溢出、文档/原型日志上限、`let _ =` 清单、`02_ui_delta_matrix` 阶段 3 行。
  - `host-a/stage3_callback_wiring.txt`：ReaderPage 根回调 78 声明/77 业务回调全部在 `app.slint` 映射（`clicked` 为内部通用事件）、168 属性投影、子浮层回调在父组件/ReaderPage 接线、`Overlay` priority（ReaderCache/Log/Search=1，Dictionary=7）与组件引用核对（对应 `22_stage3_audit.md §8`）。
- 主机 B 复核提示词：见 `22_stage3_audit.md §7`；约定分支 `task/stage3-audit-b`（基于 `origin/task/stage3-audit-a` 最新提交，只新增 `remote-stage3-b*` 证据，排在 VS-21 复核后）；后续新编号自 GAP-085/OBS-052 起。

## 30. 阶段 3 补充：UI 改造增量全量矩阵与 UI 专项项证据（2026-12-28）

- 详表：`23_ui_increment_trace_matrix.md`；范围：`XY-PLAN-016 Phase 0–7` + §12 原型区块对照清单 + 4 个 UI 专项项（`UI-P1-01` 根壳/账户菜单 9 项/共享控件、`UI-P4-01` 订阅 Route16/17 与资源详情/舞台、`UI-P6-01` 阅读回归浮层、`UI-P7-01` Phase 7 未逐项重放清单）；基线 `0dfcfa9`；未改业务代码/UI/schema/依赖。
- 静态证据：`host-a/stage3_ui_increment_checks.txt`（`app.slint=742`、`ui_gate` 0/0、`engine_gate` 0/0、Route 0～17 挂载、Overlay 14 项 priority、页面直读 `*Ui` global 0、账户菜单 9 项、Phase 证据目录计数）；`host-a/stage3_callback_wiring.txt`（ReaderPage 77 业务回调映射）。
- 结论：Phase 0–7 全量映射完成；无新增 GAP/OBS（后续新问题自 GAP-085/OBS-052 起）；阶段 3 仍暂不判定整体 A，host-b 阶段 3 复核清单已并入 `22_stage3_audit.md §7`。

## 31. VS-07 接替轻量复核证据（2026-12-28，`task/vs07-audit-b @ a60c237`，真实 UI 受限）

- 详表：`remote-vs07-b.md`；范围：VS-07 统计与首页续读（含 VS-14/VS-20/Phase 1 首页）阶段 2 接替复核；基于 `origin/task/vs07-audit-a @ 6d344e9`；仅新增 `remote-vs07-b*` 证据，不改业务代码/UI/schema/依赖。
- 自动化日志：`remote-vs07-b-f_home_statistics.txt`（4/0）、`remote-vs07-b-m_home_completion.txt`（3/0）、`remote-vs07-b-s_vs20_home_goal.txt`（7/0）、`remote-vs07-b-app_lib.txt`（30/0）、`remote-vs07-b-xy-doctor.txt`（7/0）、`remote-vs07-b-fmt-gates.txt`（fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）。
- 大内存受限：`remote-vs07-b-build-memory.txt`、`remote-vs07-b-desktop-build.txt`、`remote-vs07-b-environment.txt`：桌面壳 `cargo build` RSS 约 3.35 GiB、无 swap，19 分钟未产出二进制，手动停止；真实 UI 截图 0 张、DB 快照未生成，待集中大内存补证。
- 结论：GAP-018/019/020/021、OBS-015～018 仍存在（源码/现有探针复核）；无新增 GAP/OBS；VS-07 暂不判 A。

## 32. VS-08 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 624a54e`，真实 UI 待大内存补证）

- 详表：`10_vs08_audit.md §8`；范围：VS-08 书签阶段 2（`XY-IMPL-009`、`XY-IMPL-020 §7.1/§7.2`、`XY-DESIGN-006 §2.1/§2.2`、最新整合原型书签段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs08_single_tests.txt`：`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`xy-reader-app --lib` 30/0、`xy-doctor` 7/0。
- 门禁/静态：`host-a/vs08_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` `app.slint=742` 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs08_single_source_checks.txt`（书签按钮/排序文案、路由返回栈、Binder/Feature 错误直出、全局/按书排序 SQL、`open_at` 仅偏移 clamp、文档/原型引用）。
- 结论：GAP-022/023/024 与 OBS-019/020 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-08 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 33. VS-09 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ d6c6ee8`，真实 UI 待大内存补证）

- 详表：`11_vs09_audit.md §9`；范围：VS-09 规则管理（`XY-IMPL-010`、`XY-IMPL-020 §7.3/§9/§10`、`XY-DESIGN-004/005/006`、最新整合原型规则管理段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs09_single_tests.txt`：`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs09_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs09_single_source_checks.txt`（`save_dict_rule` UPDATE/INSERT 分支、`RuleFeature` 错误/旧消息、`bindings/rule.rs` `to_string`/取消编辑、`RulePage` 标题/页签/字段与 placeholder、`timeout_ms` 消费、TXT 正则校验）。
- 结论：GAP-025～029 与 OBS-021～023 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-09 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 34. VS-10 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ ef4a702`，真实 UI 待大内存补证）

- 详表：`12_vs10_audit.md §9`；范围：VS-10 替换净化应用（`XY-IMPL-011`、`XY-ENG-001 §7.3`、`XY-ARCH-005/007/008/009`、`XY-SPEC-006 replace_rules`、`XY-SPEC-007`、`XY-DESIGN-004/005/006`、最新整合原型阅读选项/替换净化段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs10_single_tests.txt`：`i_rule_application` 4/0、`h_rules` 3/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs10_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs10_single_source_checks.txt`（`begin_retry_current`/`display_chapter`、`list_rules` 排序与 `set_rule_enabled`、`replace_filter` 空模式/错误吞没/正则重编译、非 Result 端口、阅读菜单 6 项与无 `purify`、偏移 clamp、`timeout_ms` 未消费）。
- 结论：GAP-030～034 与 OBS-025/026 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-10 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 35. VS-11 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 3c05f0f`，真实 UI 待大内存补证）

- 详表：`13_vs11_audit.md §9`；范围：VS-11 换源（`XY-IMPL-012`、`XY-IMPL-044`、`XY-DESIGN-006 §4.1–§4.9`、`XY-ARCH-005/007/008/009`、`XY-ENG-001 §7.3`、`XY-SPEC-007`、最新整合原型换源段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs11_single_tests.txt`：`j_book_switch` 2/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs11_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs11_single_source_checks.txt`（`on_confirm_switch_options` 仅写 `AppState`、`SwitchBookSource::execute` 无 options、菜单位翻转/日志单点、`on_switch_verify_tick` 本地计时、错误直出、换源路径无缓存清理、候选失败静默、`apply_switch_result` 旧消息残留）。
- 结论：GAP-035～039 与 OBS-027/028 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-11 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 36. VS-12 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 784de40`，真实 UI 待大内存补证）

- 详表：`14_vs12_audit.md §9`；范围：VS-12 书架管理（`XY-IMPL-013`、叠加 `XY-IMPL-022`/`XY-IMPL-046`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`、最新整合原型书架段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs12_single_tests.txt`：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs12_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs12_single_source_checks.txt`（`DeleteShelfBook`/`bookshelf.rs` 删除提示/无缓存清理、搜索行与收起按钮、`DropArea`/`DragArea` 未排除 pinned、错误直出路径、确认覆盖层无拦截、空态仅按 query、原型口径 grep、菜单与置顶重复标记）。
- 结论：GAP-040～045 与 OBS-029/030 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-12 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 37. VS-13 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 05016bd`，真实 UI 待大内存补证）

- 详表：`15_vs13_audit.md §9`；范围：VS-13 本地导入与添加 URL（`XY-IMPL-014`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`、最新整合原型「添加本地书籍」段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs13_single_tests.txt`：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs13_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs13_single_source_checks.txt`（同步回调、无 `safe_error_text`/失败不清 message、`AddBookToShelf` 未重定位、`is_volume` 未在 reader 过滤、路径幂等键无规范化、菜单/ImportPage 文案与入口、无分组写入、整本重读与 `Err(_) => continue`）。
- 结论：GAP-046～053 与 OBS-031/032 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-13 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 38. VS-15 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 8fbc5fb`，真实 UI 待大内存补证）

- 详表：`16_vs15_audit.md §9`；范围：VS-15 导出与诊断（`XY-IMPL-016`、`XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-011 §5.2`、`XY-ARCH-008 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/007`、`XY-ENG-001 §7.3`、最新整合原型诊断段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs15_single_tests.txt`：`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs15_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs15_single_source_checks.txt`（`DiagnosticSnapshot` 字段与 `collect_snapshot` 11 项、`render_report` 字段、`CREATE TABLE` 22 张、`on_export_diagnostics` 同步调用、失败不清 `diagnostics_message`、`MaintenancePage` 错误/诊断消息、备份读取错误行与 `fs::write`）。
- 结论：GAP-054～056 与 OBS-033 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-15 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 39. VS-16 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ bc5ebea`，真实 UI 待大内存补证）

- 详表：`17_vs16_audit.md §9`；范围：VS-16 发现页（`XY-IMPL-021`、`XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`、最新整合原型发现页段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs16_single_tests.txt`：`o_explore` 6/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs16_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`）；`host-a/vs16_single_source_checks.txt`（`select_source`/`load_categories_for` 不清 `error/stale`、`refresh_source` 吞 `load_books_page` 结果、`apply_entries` 无 group_filter 修正、`DiscoverPage` 编辑层无 `TouchArea`、`on_open_sources`/`discard_explore_source_edit`/`confirm` 续动作缺失、`entries-message`/`entries-stale` 无绑定、`explore:` 缓存 key 与无清理）。
- 结论：GAP-012、GAP-057～062 与 OBS-034～036 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-16 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 40. VS-17 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 8c9b915`，真实 UI 待大内存补证）

- 详表：`18_vs17_audit.md §9`；范围：VS-17 书架分组与编辑态（`XY-IMPL-022/046`、`XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006 §7`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3/002`、最新整合原型相关段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs17_single_tests.txt`：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs17_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；`host-a/vs17_single_source_checks.txt`（BookGroupsPage 独立页/固定高度/无 maxlength；移动/信息弹层无 TouchArea；window 返回序 selection 先于 move_menu；换源仅 set_shelf_info_source；0011 仅 UPDATE name、summary 全表查、移动拒 is_builtin；订阅源行式；旧消息清理缺口）。
- 结论：GAP-063～067 与 OBS-037～039 源码复核仍存在；GAP-040～045 沿用 VS-12 单轨复核结论；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-17 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 41. VS-18 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 50b350f`，真实 UI 待大内存补证）

- 详表：`19_vs18_audit.md §9`；范围：VS-18 缓存查看与维护补全（`XY-IMPL-023/051`、`XY-IMPL-020 §7`、`XY-ARCH-005/007/008/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006 §1.4/§7`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3/002`、最新整合原型相关段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs18_single_tests.txt`：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`xy-reader-app --lib` 30/0。
- 门禁/静态：`host-a/vs18_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；`host-a/vs18_single_source_checks.txt`（readers 当前章推断条件、无按章存在性查询；维护 Binder 同步 load/refresh/clear、无 AsyncTasks；refresh/reload 不清旧 message；阅读页失败只 set_error_text、浮层 cache-error 绑定与全局条位置；MaintenancePage 单行 elide 与 +30px 高度；原型旧占位文本；VS-06 旧错误/取消恢复消息仍存在）。
- 结论：GAP-068～071 与 OBS-040～042、VS-06 GAP-016/017 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-18 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 42. VS-19 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ f4ba64e`，真实 UI 待大内存补证）

- 详表：`20_vs19_audit.md §9`；范围：VS-19 应用外观基础设置（`XY-IMPL-024`、`XY-IMPL-007/016/023/051`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/004/007`、`XY-PLAN-016`、`XY-ENG-001 §7.3/002`、最新整合原型外观模态段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs19_single_tests.txt`：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`xy-reader-app --lib` 30/0、`xy-reader-model settings` 14/0、`xy-reader-platform --lib system_theme` 2/0、`xy-reader-store --lib` 20/0。
- 门禁/静态：`host-a/vs19_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；`host-a/vs19_single_source_checks.txt`（BookshelfPage `compact` 仅声明/传参、卡片布局无引用；`load_cover_image` 同步 `Image::load_from_path`、`shelf_items_with_query` 无条件调用、`refresh_shelf_view` 同步调用；`run_appearance_action` 失败仅 stderr、错误只投影 `maintenance-appearance-error`；MaintenancePage 固定 256/34/92px 与单行 elide；原型外观模态差异）。
- 结论：GAP-074～076 与 OBS-043～044、VS-06 GAP-016 同口径源码复核仍存在；无新增 GAP/OBS（GAP-072/073 为历史 VS-05 编号，后续自 GAP-085/OBS-052 起）；VS-19 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 43. VS-21 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ d6a69c8`，真实 UI 待大内存补证）

- 详表：`21_vs21_audit.md §9`；范围：VS-21 词典查词（`XY-IMPL-026`、`XY-DESIGN-006 §4.7/§4.8/§6/§7`、`XY-DESIGN-007`、`XY-SPEC-003 §2.12`、`XY-SPEC-004`、`XY-SPEC-007`、`XY-PLAN-016/017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005`、`XY-ENG-001/002`、最新整合原型词典浮层段落）；按单轨策略在当前审计链复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/vs21_single_tests.txt`：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0、`xy-reader-rule dictionary` 2/0、`xy-reader-store --lib` 20/0。
- 门禁/静态：`host-a/vs21_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；`host-a/vs21_single_source_checks.txt`（ReaderDictionarySheet 面板无拦截 TouchArea；dispatch 仅 spawn+代次、执行器 `SourceCancel::new()`、Feature/端口无取消；`format_lookup_error` 直拼 other；selection rect=0 仍 active、bar 坐标；AsyncTasks spawn 溢出语义；原型词典浮层；XY-SPEC-003/XY-IMPL-026 旧路径/夹具描述）。
- 结论：GAP-077～079 与 OBS-045～048 源码复核仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-21 单轨轻量复核完成，暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/截图/DB 快照列入待大内存集中补证清单。

## 44. 阶段 3 单轨轻量复核证据（2026-12-28，`task/stage3-audit-a @ 3ee8ac9`，真实 UI 待大内存补证）

- 详表：`22_stage3_audit.md §10`、`23_ui_increment_trace_matrix.md §7`；范围：阶段 3 Phase 6A/6B/7 增量与 UI 增量矩阵（`XY-PLAN-017` 阶段 3、`XY-PLAN-016` Phase 0–7、`XY-IMPL-041/050/051/052/053`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §1.3/§1.4/§4.7/§4.8`、`XY-SPEC-003 §2.13.4`、`XY-SPEC-004/007`、`XY-ENG-001/002`、最新整合原型相关段落）；按单轨策略复核，未改业务代码/UI/schema/依赖。
- 自动化日志：`host-a/stage3_single_tests.txt`：`xy-reader-app --lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0。
- 门禁/静态：`host-a/stage3_single_fmt_gates.txt`（根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；`host-a/stage3_single_source_checks.txt`（reader 原始错误直拼路径与 `user_message`；搜索 `has-query`/空态文案/trim 回写；`find_text_hits` 同步逐字符扫描；原型 80/20 与规范 30、`XY-IMPL-050` 弱化注记；`AsyncTasks` 溢出；三浮层 TouchArea、Overlay priority、页面直读 global 0、词典面板仍缺拦截）。
- 结论：GAP-083/084 与 OBS-049～051 源码复核仍存在；Phase 6 静态接线/门禁通过；UI 专项项 `UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01` 结论维持；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；阶段 3 单轨轻量复核完成，整体暂不判 A；桌面壳构建/测试、根全量、Xvfb 真实 UI/异常路径/慢章压测/截图/DB 快照列入待大内存集中补证清单。


## 45. 第一批（P0）修复证据（2026-12-28，`task/ui-backend-fix-a`，真实 UI 待大内存复核）

- 范围：原型/实现口径注记 + 暂停项恢复（GAP-004、OBS-003、OBS-004②、OBS-005）；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md`。
- 代码/文档：`apps/reader-desktop/ui/pages/SourcePage.slint` 返回图标描述改为「返回」；`SourceNavAction::OpenImport` 复用 `PendingConfirm::DiscardSource`；`XY-IMPL-003/004/049` 顶部旧→新映射注记；最新整合原型末尾追加已确认口径注释。
- 自动化/门禁/静态日志：`docs/test/evidence/ui-backend-fix-20261228/host-a/first_batch_tests.txt`（`xy-reader-app --lib` 30/0）、`first_batch_fmt.txt`（根/桌面 fmt exit 0）、`first_batch_gates.txt`（`ui_gate` 742 0/0、`engine_gate` v1.6 0/0）、`first_batch_source_checks.txt`。
- 结论：第一批文档与暂停项实现已落盘；schema v11、无新依赖；本机未构建桌面壳/未跑真实 UI，OBS-003/OBS-004② 待真实 UI 复核，不宣称关闭全部 UI 项。


## 46. 第二批（P1 安全错误文案批）修复证据（2026-12-28，`task/ui-backend-fix-a`，真实 UI 待大内存复核）

- 范围：GAP-014/016/019/024/025/026/038/043/047/079/083；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §7`。
- 代码：`crates/xy-reader-app/src/shared/error_text.rs` 统一映射；订阅/刷新持久化、维护/外观、首页、书签、换书源、导入、规则、词典、书架、阅读 Feature 与桌面 Binder 改为安全中文；`crates/xy-reader-store/src/database/stores/rule_store.rs::map_dict_rule_err` 处理词典规则 UNIQUE。
- 自动化/门禁/静态日志：`docs/test/evidence/ui-backend-fix-20261228/host-a/second_batch_fmt.txt`（根/桌面 fmt 0）、`second_batch_tests.txt`（`xy-reader-app --lib` 30/0、`xy-reader-store --lib` 20/0）、`second_batch_gates.txt`（`ui_gate` 742 0/0、`engine_gate` v1.6 0/0）、`second_batch_source_checks.txt`。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 行数基线未抬高；最新整合原型未改内容；本机未构建桌面壳/未跑真实 UI，相关项均待大内存复核，不宣称关闭。


## 47. 第三批（P2 弹层/返回/反馈槽批）修复证据（2026-12-28，`task/ui-backend-fix-a`，真实 UI 待大内存复核）

- 范围：GAP-027/044/059/060/064/065/077、GAP-033/017/048/056/061/070/071/076/080；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §8`。
- 代码要点：规则取消只关编辑器；发现/书架/词典浮层事件拦截与自适应高度；发现退出动作确认后继续执行；书架返回顺序与移动菜单关闭；`FilteredChapterText.warning`→`LoadChapterResult.filter_warning`→`ReaderState.filter_warning`→`ReaderUi.filter-warning` 顶部警告；维护/导入/发现/外观/缓存反馈槽清理与错误条位置；全局 `app-toast`。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/third_batch_fmt.txt`、`third_batch_tests.txt`、`third_batch_gates.txt`、`third_batch_source_checks.txt`（以及桌面壳 check 日志若完成）。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 行数基线未抬高、`app.slint=754`（≤760）；`XY-SPEC-003`/`XY-ARCH-005` 已记 GAP-033 契约增量；本机真实 UI 交互验收受限，相关项均待大内存复核，不宣称关闭。


## 48. 第四批（P3 缓存/维护/小修批 + GAP-084）修复证据（2026-12-28，`task/ui-backend-fix-a`，真实 UI 待大内存复核）

- 范围：GAP-068/081/082、GAP-023/041/042/045/074、GAP-084；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §9`。
- 代码要点：`CacheRepository::chapter_cached`/`chapter_cache_key_for`/`ChapterCacheExists`/`Host::chapter_cached`；阅读缓存当前章真实键查询；`CacheKindRow.enabled` 与维护投影单测；诊断卡高度；书签/书架文案与搜索收起；置顶禁拖拽；`active-group-code` 分组空态；紧凑密度布局；搜索 `empty-kind` 空态区分。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/fourth_batch_fmt.txt`、`fourth_batch_tests.txt`、`fourth_batch_gates.txt`、`fourth_batch_desktop_check.txt`、`fourth_batch_source_checks.txt`。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 行数基线未抬高、`app.slint=756`（≤760）；文档同步 `XY-DESIGN-006 §7`、`XY-SPEC-003 v1.5`、`XY-ARCH-005 v1.2`、`XY-IMPL-023/024/051`；真实 UI 复核前不关闭。

## 49. 第五批（P4 UI 线程后台化/取消批）修复证据（2026-12-28，`task/ui-backend-fix-a`，真实 UI 待大内存复核）

- 范围：GAP-046/055/069/075/078、OBS-049/051；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §10`。
- 代码要点：词典取消令牌贯通 Model/Store/Rule/App/Feature/Binder 并补 `clear_cancels_inflight_lookup_task`；导入与维护概览/清理/诊断导出后台任务+代次+busy+提交失败安全错误回退；`features/settings/maintenance.rs` 拆出 `maintenance_tasks.rs`（≤400）；书架封面 `CoverEntry` 缓存/后台 metadata 探测/`show_covers=false` 不读盘（解码仍 UI 线程一次性，已注明边界）；阅读搜索后台扫描+预计算小写+loading/error 空态；`AsyncTasks` worker 统计/`catch_unwind`/失败返回 false 且所有生产 `tasks.spawn` 已检查并回退（`spawn_fallbacks.rs`）。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/fifth_batch_fmt.txt`、`fifth_batch_tests.txt`、`fifth_batch_gates.txt`、`fifth_batch_desktop_check.txt`、`fifth_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`e_basic_maintenance` 7/0、`n_export_diagnostics` 3/0、`q_cache_maintenance` 3/0、`l_local_import` 6/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0；`ui_gate`（app.slint=759，0/0）与 `engine_gate` v1.6（0/0）；桌面壳离线 `cargo check` EXIT=0、0 warning。桌面测试 `--no-run` 在本机 240s 超时未完成；真实 Slint 交互/性能/慢源取消/大缓存与桌面单测执行待大内存主机补证。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 行数基线保持、新文件均 ≤400 行、`app.slint=759`（≤760）；真实 UI 复核前不关闭。

## 50. 第六批（P5-A 订阅/首页/书签切片批）修复证据（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-013/015/072/073、GAP-018/020/021、GAP-022；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §11`。
- 代码要点：Store 已读文章进度 `MAX` 不回退+Feature 镜像+`mark_article_read_now`；`subscription_add.rs` 添加成功选源/清筛选/关弹窗；`SubscriptionStagePage` 操作区固定底栏；`ReadingHomeView/HomeState/AppState` 记录真实 book 存在性；`home_actions.rs` 拆分查看书架与系统返回；今日一句诚实空态；损坏 reading.goal 降级+安全中文错误+stale 修正；书签按钮/系统返回拆分。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/sixth_batch_fmt.txt`、`sixth_batch_tests.txt`、`sixth_batch_gates.txt`、`sixth_batch_desktop_check.txt`、`sixth_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`d_subscription` 2/0、`f_home_statistics` 4/0、`s_vs20_home_goal` 7/0、`m_home_completion` 3/0、`g_bookmarks` 3/0、`v_p5_home_goal` 1/0；`ui_gate`（app.slint=759，0/0）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 行数基线保持、`app.slint=759`（≤760）；真实 Slint 交互/窄屏/视觉待大内存主机复核，复核前不关闭。

## 51. 第七批（P5-B1 规则正确性与阅读手动重净批）修复证据（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-030/031/032/034；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §12`。
- 代码要点：`features/reader/reapply.rs` 原始目录章节输入与手动重净；`rule_store.rs` 稳定排序 `sort_order, created_at, id`；`replace_filter.rs` 空 pattern 跳过+告警；`ChapterTextFilterPort::enabled_rule_count` 贯通与阅读菜单“替换净化”+`bindings/reader_purify.rs` 后台调用/日志/toast。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/seventh_batch_fmt.txt`、`seventh_batch_tests.txt`、`seventh_batch_gates.txt`、`seventh_batch_desktop_check.txt`、`seventh_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`w_p5_rule_closure` 3/0、`i_rule_application` 4/0、`h_rules` 3/0、`c_reading_resume` 12/0；`ui_gate`（app.slint=759，0/0）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` 通过。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 基线保持、新文件 ≤400 行、`app.slint=759`（≤760）；真实 UI/长章性能待大内存复核，复核前不关闭。

## 52. 第八批（P5-C 剩余缺口/OBS 收口批）修复证据（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-028/029、035/036/037/039、040、049/050/051/052/053、054、063/066/067、012/057/058/062 与 OBS-046/050；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §13-§14`。
- 代码要点：`RulePage` 标签/术语/启用计数/启停删除按钮，`RuleUi.rule-enabled-count` 投影；换源 `execute_with_options` 可用 4 位/默认 163/关闭进度落新目录首章偏移 0/成功后清旧缓存/真实 `VerifyBookSourceCandidate` 后台逐条校验与作者不一致阻止；`CacheRepository::clear_book`+删书事务清索引；`apply_shelf_info` 全字段刷新；分组 12 字截断/删除按本数提示/旧内置行只读归一；URL/本地重导进度书签重定位、canonicalize 查重、现有「文学」归组、卷条跳过；诊断 22 表计数+矩阵基线摘要+最近错误摘要+`xy-doctor` 去重；发现带源版本指纹缓存键/失败不假成功/筛选校正/切换清 stale；阅读选区视口外隐藏操作条；日志统一 30 条并同步原型与 `XY-IMPL-050`。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/eighth_batch_fmt.txt`、`eighth_batch_tests.txt`、`eighth_batch_gates.txt`、`eighth_batch_desktop_check.txt`、`eighth_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app` 全测试 35 个 test binary/doc-test 均 ok、`xy-reader-store --lib` 22/0、`xy-doctor` 7/0；`ui_gate`（app.slint=760，0 error/1 warning 上限提示）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0、`xy-doctor` check EXIT=0。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 基线未抬高、新文件 ≤400 行、`app.slint=760` 冻结上限；原型差异已加“当前口径/后续完善”注记；真实 UI/Windows 构建待后续复核，复核前不关闭。


## 53. 第九批（P5-D 可确定 OBS 收口批）修复证据（2026-12-28，`task/ui-backend-fix-a2`）

- 范围：GAP-002/003、OBS-006/007/009/010/015/016/018/020/021/026/030/033/034/038/039/047；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §15-§16`。
- 代码要点：`ExploreUi.search-back-label` 清理；书签/详情关闭代次清理；`SubscriptionAddDialog` 文案；`subscription_forward.rs` 订阅前进快照恢复；`home_format.rs` 时长格式与首页错误投影；书签/规则失败清旧成功消息；`replace_filter.rs` 编译缓存；置顶标记去重/分组滚动/取消重命名清反馈；诊断备份安全文本与原子 rename/同名后缀；`XY-IMPL-001/002/014/021` 与 `XY-SPEC-003 v1.5` 文档注记。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/ninth_batch_fmt.txt`、`ninth_batch_tests.txt`、`ninth_batch_gates.txt`、`ninth_batch_desktop_check.txt`、`ninth_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app` 全测试通过（35 test binary/doc-test ok）、`xy-reader-store --lib` 22/0、`xy-doctor` check/test 通过；`ui_gate`（app.slint=760，0 error/1 上限 warning）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 基线未抬高、新文件 ≤400 行、`app.slint=760` 冻结上限；本批外保留项与原型注记项未改，真实 UI/Windows 构建待后续复核，复核前不关闭。


## 54. 第十批（剩余 OBS 全量收口批）修复证据（2026-12-28，`task/ui-backend-fix-a3`）

- 范围：OBS-014/019/022/023/025/031/036/040/042/043；方案见 `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md §17-§18`。
- 代码要点：`LoadChapter::execute_with_anchor` 与书签摘录打开链路；`DefaultRuleRepository` TXT 正则保存校验与 timeout 兼容标签；`LocalTxtParserPort::parse_import` 一次解码与跳过规则提示；`SourceStore::list_book_source_group_names_all`、发现缓存写失败降级、追加去重、写后重载反馈；维护页错误/提示条换行与外观布局；`CacheClearResult.failed_entries` 部分清理进度；`FileBackupArchive` 保留 10 份与指纹缓存；新增 `anchor_support.rs`/`explore/paging.rs`/`explore/write_feedback.rs` 与 `backup_retention.rs` 测试。
- 证据文件：`docs/test/evidence/ui-backend-fix-20261228/host-a/tenth_batch_fmt.txt`、`tenth_batch_tests.txt`、`tenth_batch_gates.txt`、`tenth_batch_desktop_check.txt`、`tenth_batch_source_checks.txt`。
- 验证：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app` 全测试通过（36 test binary/doc-test ok）、`xy-reader-store --lib` 22/0、`xy-doctor` check/test 通过；`ui_gate`（app.slint=760，0 error/1 上限 warning）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0。
- 约束：schema v11、无新依赖/`Cargo.lock` 变更、G5 基线未抬高、新文件 ≤400 行、`app.slint=760` 冻结上限；原型注记项（GAP-040/052/063、OBS-044/045、GAP-028 等）因文档/ schema 边界未纳入本批，真实 UI/Windows 构建待后续复核。


## 55. XY-PLAN-017 最终收口证据（2026-12-29，main @ 8fe3c23，文档收口）

- 范围：汇总 `XY-PLAN-017` 阶段 0–5、VS-01～VS-21、UI 增量矩阵与 `XY-PLAN-021` 十批修复，形成 `XY-AUDIT-003`；更新切片矩阵/缺口登记/计划状态/总索引与 README。
- 证据文件：`host-a/final_fmt.txt`、`final_ui_gate.txt`、`final_engine_gate.txt`、`final_app_lib_test.txt`、`final_targeted_tests.txt`。
- 验证：根 fmt exit 0；`ui_gate` 0 error/0 warning（`app.slint=759`）；`engine_gate v1.6` 0/0（members=15、target_crates=11/11）；`xy-reader-app --lib` 35 passed/0 failed；`xy-reader-store --lib` 25/0；`h_rules` 4/0、`o_explore` 6/0、`q_cache_maintenance` 3/0、`d_subscription` 2/0；`git diff --check` 通过；schema v11、无新依赖/`Cargo.lock` 变更。
- 边界：真实 Slint 点击/窄屏/滚动截图、桌面壳大 crate 构建测试、Windows Release 真机验证与 GitHub Actions 构建不在本机执行，统一登记于 `XY-AUDIT-003 §5`；不宣称真机通过。
- 约束：遵守 `XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；保留原型注记项，不改历史记录。
