# XY-PLAN-032：XY-PLAN-030 / XY-ADR-0020 遗留问题清单与收口方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-032 |
| 日期 | 2026-12-31 |
| 状态 | 方案入档（未实施）；`XY-PLAN-030` 保持“实施中”，按本清单收口后再关闭 |
| 基线 | `task/adr0020-search-session-20261231`，HEAD `5840a3e`（Phase 6 实施与 CI 回填；CI #110 run `52949390501` success） |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/009/010/011`、`XY-SPEC-003 v2.1`、`XY-ENG-001/002`、`XY-PLAN-030 §5/§7` |
| 关联记录 | `XY-IMPL-087/090/091/092/093/094/095`、`docs/test/evidence/adr0020/phase6_verification.md`、`phase6_bench.json` |

## 1. 问题总览

| 编号 | 问题 | 级别 | 当前证据 | 收口目标 |
|---|---|---|---|---|
| P6-01 | 同步 HTTP 阻塞池截断 24/12 并发档位（原 P6-G1） | P0 阻塞 | Phase 6 合成压测：24/12 两档 `peak_concurrency=4`，墙钟 3601/3604ms；`blocking.rs` 固定 `(cores*2).clamp(4,16)` | HTTP 实际在途与并发档位一致，或由 ADR 明确修订档位口径并获接受 |
| P6-02 | 真实外网/低配/长窗口未压测，冻结项未定稿 | P0 收口 | 120/60+30/600s、补齐 8/30s、阈值 1000、低配单源 60s 仍候选；Phase 6 仅合成 20ms 加速窗口与 debug 2 核 | 真实/低配/长窗口证据归档，冻结项写入 ADR/ARCH 或明确保留候选理由 |
| P6-03 | GUI/Windows 真机未验（UI 架构与交互） | P0 收口 | 本地仅 `cargo check`；桌面完整测试由 CI 跑；Xvfb/Windows 真机未跑 | Xvfb 与 `build-win-*` 真机按清单验证并留证，未验不得写通过 |
| P6-04 | 同步桥线程/DB 阻塞/启动维护线程残留 | P1 | Phase 5 记录：校验 lane 1、换源补齐 8 为固定同步桥线程；DB 同步端口未全面 `spawn_blocking`；章节缓存启动维护 1 线程 | 线程基线内收口，或作为受控例外写入 ARCH-011 §1.1 并给上限/期限 |
| P6-05 | 校验阶段 JS `java.ajax` 仍走共享 JS/http 池，未走 Check host gate 2 | P1 | ARCH-010 §10、XY-IMPL-094 未迁项；`FETCH_CLASS` 仅 task-local 覆盖直连 fetch | 校验期 JS 发起的 HTTP 同受 Check 门 2 与单源 180s 共享预算约束 |
| P6-06 | 基准代表性不足与冻结方法未成文 | P1 | 合成基准为 debug/2 核/Mock、直接队列 merge=0；未测 release、高核、长尾 P50/P95 与单场景 RSS | release/高核/低配基准方法与结果落证据，支撑 P6-02 冻结 |

## 2. 逐项现状、方案与边界

### P6-01 同步 HTTP 阻塞池截断并发档位

- **现状**：`SearchSession` 按 `policy::effective_search_concurrency` 创建 24/12 个异步 worker，但单次 HTTP 实际经 `xy-reader-source/src/blocking.rs` 的进程级 `CpuPool`，线程数 `(cores*2).clamp(4,16)`：本机 2 核为 4，8 核及以上封顶 16。结果：24 档位最多 16 个 HTTP 在途，2 核机器 12 档位也被压到 4；搜索/换源/校验共用该池，校验 8/4 档位同样受影响。
- **对应方案（推荐两阶段，先定线程口径再改代码）**：
  1. **短期恢复档位（小切片）**：把阻塞池改为按 `EngineConfig.low_memory` 首次初始化的固定共享池——桌面 24、低配 12（硬上限 24，不再随 CPU 核数缩到 4/16），同进程只初始化一次；`SourceEngine::new`/桌面装配在首个 fetch 前注入档位，保留现有 `CpuPool` 接口与 `fetch_on_blocking_pool` 调用点。**前置**：先修订 `XY-ADR-0020 §3.1` 与 `XY-ARCH-011 §1.1` 线程基线，明确“需同步适配层时允许固定共享 HTTP 阻塞池 24/12，线程数仍不随书源数增长，不是每会话线程”；同步 `XY-IMPL-096` 记录与测试。
  2. **目标态（结构收口）**：为 `HttpFetcher` 增加异步端口或异步适配实现，让 24/12 在途以异步 permit 等待而非占用 OS 线程，阻塞池收缩到小容量；涉及 `xy-reader-model` 端口契约与 `xy-reader-net` 适配，需先升版 `XY-SPEC-003` 并归档旧版，再改 `xy-reader-source`/校验与换源路径。
- **验收**：①2 核/8 核/高核环境下，合成与真实请求峰值在途满足桌面 24（或修订后档位）/低配 12；②取消后阻塞池任务不泄漏、同 host 门 5 与校验门 2 不被绕过；③`xy-reader-source` 单测（并发/停止/校验）与 Phase 6 压测复跑通过；④不新增依赖、不改 `Cargo.lock`、不改 schema。
- **风险/回退**：方案 1 仅调固定池规模，回退即恢复原公式并保留 16 上限，同时把并发达标口径改回候选；方案 2 影响端口面，按端口适配层开关回退，不改变状态机与计数语义。
- **文档**：`XY-ADR-0020 §3.1/§5/§7`、`XY-ARCH-011 §1.1/§10`、`XY-ARCH-010 §10`、`XY-PLAN-030 §7`、`XY-IMPL-096`、`phase6_bench.json` 复跑证据。

### P6-02 真实外网、低配与长窗口压测缺口

- **现状**：Phase 6 只跑了合成 `MockFetcher`（debug/2 核、0～20ms 模拟延迟、20ms 加速软截止）；120s 搜索软截止、60s/30s 换源窗口、600s 校验软截止、800+ 源校验、候选补齐 8 并发/30s 超时、真实外网 711 源长尾、低配 `XINGYUE_LOW_MEMORY=1` 真机均未测。
- **对应方案**：建立“合成可重复 + 真实外网/低配角标”两级证据：
  1. 合成基准固定进 CI 冒烟；新增 release 档/8 核以上或 GitHub Actions `workflow_dispatch` 压测任务，输出 `xingyue.adr0020.phase6_bench.v1` 扩展字段（P50/P95、软截止轮次、deferred、队列满合并次数、分场景 RSS）。
  2. 真实外网与低配测试使用本地私有 corpus（不入库，遵守 `XY-IMPL-086` 语料边界）与脱敏书源清单；在 Linux/Windows 产物上各跑一轮：711 源搜索（记录首结果、软截止触发、继续、停止响应）、300～800+ 源校验（记录 600s 暂停/继续）、换源两轮与候选补齐（记录补齐失败“详情待补齐”与搜索互扰）、低配环境同脚本复跑。
  3. 每项结果按 `XY-ENG-002` 记入 `docs/test/evidence/adr0020/phase6_real_net_*.md` 与原始 JSON；依据结果把 120/60+30/600s、8/30s、1000、低配 60s 写入 ADR-0020/ARCH-010/011 或明确保留候选及原因。
- **验收**：真实/低配/合成三类证据字段齐全（环境、命令、源数、时长、结果、未测项）；所有冻结项均有“冻结/保留候选”结论且同步 ADR/ARCH/计划；未跑项不写成通过。
- **文档**：`XY-PLAN-030 §5/§7`、`XY-IMPL-096`、`docs/test/evidence/adr0020/`。

### P6-03 GUI 与 Windows 真机验证缺口（UI 架构约束）

- **现状**：UI 投影实现（搜索继续/停止、校验状态条、换源候选补齐标注）只有 Rust 单测/桌面 `cargo check` 与 CI 桌面测试覆盖；Xvfb 与 Windows 真机未验证。关键 UI 契约（`XY-ARCH-008`）：Binder 只读 App 快照，不复制状态机；16ms drain 合并刷新；按钮禁用态防连点；停止反馈 ≤1s 且不等后台 join；旧代次结果丢弃；不新增 Route/Overlay/页面 ID/global，`app.slint ≤760`。
- **对应方案**：先以现有产物做只读 GUI 验收，不先改 UI：
  1. Linux：CI 绿后推 `build-linux-*` 标签，Xvfb 加载离线夹具/本地 HTTP 夹具，覆盖搜索→首结果即时显示→暂停→继续→停止（确认 ≤1s 反馈、按钮禁用态、无重复提交）→新搜索替换旧会话（旧结果不覆盖新列表）；书源校验“校验全部→暂停→继续→停止→重试失败项”；换源两轮/候选补齐状态标注。
  2. Windows：`build-win-*` 真机构建产物按同清单复测，并补 IME/窗口缩放/Dpi 下的搜索状态条与校验状态条。
  3. 仅当真机复现缺陷时才改 UI；修改前先核对 `XY-ARCH-008`、`XY-DESIGN-005/006` 与原型，`app.slint` 不超过 760 行，不新增页面/浮层/页面 ID；修复走 `XY-IMPL-*` 与 `01_issue_register.md` 登记。
- **验收**：两平台清单逐项有结果与截图/日志；停止反馈 ≤1s、首结果即时、16ms 合并无重复整表刷新、旧代次不污染 UI；未真机不得宣称通过。
- **文档**：`XY-ARCH-008`（不改条目，仅核对）、`XY-PLAN-030 §5`、`XY-TEST-*` 对应测试清单、`01_issue_register.md`、证据目录。

### P6-04 同步桥线程、DB 阻塞与启动维护线程残留

- **现状**：Phase 5 如实保留：搜索 lane 1 是 ADR 设计要求（`Paused` 释放 lane、单会话），但书源校验 lane 1、换源补齐固定 8 线程仍为同步桥；DB 同步端口未全面改 `spawn_blocking`；章节缓存启动维护仍 1 个一次性线程。
- **对应方案**：
  1. **搜索 lane 1 保留**为 ADR 受控设计，不列为缺陷；继续确保 `Paused` 后 lane 线程释放。
  2. **校验/补齐桥**：把 `source_check_lane` 与 `switch_enrich` 的固定 OS 线程改为共享 engine runtime 的异步任务 + 有界许可（校验 8/4、补齐 8），保留会话取消/暂停语义与回调代次；若短期不改，则在 `XY-ARCH-011 §1.1` 记为受控例外并写明线程上限与后续替换点。
  3. **DB**：在 App/桌面调用层对可能 >16ms 的读写统一走 `spawn_blocking` 或后台任务通道，端口签名不变；内存库/文件库连接池保持 2/1，单写不变。
  4. **启动维护**：把一次性对账线程移入启动后 UI 任务池/后台任务，避免 `main` 装配早于 AppState 的旁路线程；超时与失败保持启动不阻断。
- **验收**：`XY-ARCH-011 §1.1` 线程表与实际线程一致（或例外登记完整）；`ps`/日志线程名无临时线程增长；UI 主线程无 DB/网络阻塞；`engine_gate`、`ui_gate` 0/0；相关 source/app/desktop 测试与 CI 通过。
- **文档**：`XY-ARCH-011 §1.1/§10`、`XY-PLAN-030`、`XY-IMPL-096`。

### P6-05 校验阶段 JS `java.ajax` 未走 Check host gate 2

- **现状**：Phase 4 的 `RequestClass::Check` 通过 `FETCH_CLASS` task-local 只覆盖直连 `fetch_spec`；书源规则内 `@js:java.ajax(...)` 仍走共享 JS 池的 HTTP 桥（Search 默认 host gate 5），未受校验 host gate 2 约束，且需确认共享预算 180s 是否覆盖 JS 内等待。
- **对应方案**：把请求类别从校验任务显式传入 JS 执行上下文（JS 池 HTTP 桥支持按任务传入 `RequestClass`/或包装为 Check 专用 fetcher），使校验期的 `java.ajax` 与直连 fetch 使用同一 `RequestClass::Check` host gate 2；JS 执行等待不持有 job permit，但计入单源 180s 共享预算；不改变 JS 池大小（4/2、词典 2/1）与超时 3s/可配 3～8s。
- **验收**：新增引擎测试——两个校验源同时 `java.ajax` 命中同 host 时峰值 ≤2；Search 同 host 仍 ≤5；JS 超时/取消按文档路径归一到 `timeout_stage=js` 或预算耗尽；`source_check_batch`、`search_session_phase1`、JS 池测试全通过。
- **文档**：`XY-ARCH-010 §3.2.2/§6/§10`、`XY-SPEC-003`（若新增端口参数则升版归档）、`XY-IMPL-096`。

### P6-06 基准代表性与冻结方法

- **现状**：`adr0020_phase6_bench` 为 debug/2 核/Mock，RSS 为全场景累计增量；队列直推为唯一 key（merge=0，合并仅单测覆盖）；未采集 P50/P95 与单场景 RSS；CI 只做冒烟不校验数值。
- **对应方案**：扩展基准报告 schema：①按场景记录 `profile`、`cpu_cores`、`rss_before/after/delta`；②会话输出每源 elapsed 的 P50/P95；③增加重复 `source_key` 合并场景与软截止窗口内“首轮/第二轮/deferred”计数；④release 与 desktop 8 核以上环境各跑并归档；⑤CI 冒烟保留但明确不作为性能达标证据。冻结判定规则：首结果延迟 ≤16ms 观测口径、计数守恒、内存/墙钟不显著劣于基线，才写入 ADR/ARCH。
- **验收**：基准 JSON 字段与脚本输出、证据文档一致；P6-01 修复后复跑并更新 `phase6_bench.json`；冻结项与 P6-02 联动收口。
- **文档**：`docs/test/evidence/adr0020/phase6_verification.md`、`XY-PLAN-030 §5/§7`、`XY-IMPL-096`。

## 3. 实施顺序与门禁

1. **先文档后代码**：P6-01 先修订 `XY-ADR-0020 §3.1` 与 `XY-ARCH-011 §1.1`（明确阻塞池口径或异步化路线），再改 `blocking.rs`/装配；涉及接口变更先升 `XY-SPEC-003` 并归档旧版至 `docs/archive/spec/`。
2. **顺序**：P6-01（并发恢复）→ P6-06（基准补强）→ P6-02（真实外网/低配/长窗口）→ P6-04/P6-05（结构收口）→ P6-03（Xvfb/Windows 真机）→ 冻结项回写 ADR/ARCH/计划/总索引 → 关闭 `XY-PLAN-030`。
3. **UI 约束**：任何真机缺陷修复不得新增 Route/Overlay/页面 ID/global、不得把状态机写入 `.slint`、`app.slint` 保持 ≤760 行；UI 状态/快照契约先落 `XY-SPEC-003` 再改壳层。
4. **编译/测试位置**：完整 workspace/桌面链接测试与构建继续放 GitHub Actions；本地只做 fmt、`cargo check`、非桌面轻量 test、`engine_gate`/`ui_gate`/`git diff --check`；真实外网/低配/真机验收走 `build-linux-*`/`build-win-*` 产物并人工回写。
5. **收口文档**：每完成一项新增 `XY-IMPL-096` 等实施记录与 `docs/test/evidence/adr0020/` 证据，同步 `XY-PLAN-030` 状态/§7 冻结结论、`XY-ARCH-010 §10`、`XY-ARCH-011 §10`、`XY-ADR-0020` 实施状态/§7、`XY-ADR-0000` 对应行与 `00-项目文档总索引.md` 顶部条目；未验项仍如实保留，不得写成达标。

## 4. 本轮边界

- 本文件只做问题与方案入档，不修改 `blocking.rs`、不扩展线程池、不新增依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global，不改 `app.slint`。
- `XY-PLAN-030` 状态保持“实施中”；`XY-ADR-0020` 决策与 `XY-ARCH-010/011` 规范条文不变（仅 §10 现状差距/索引指针补本方案引用）。
