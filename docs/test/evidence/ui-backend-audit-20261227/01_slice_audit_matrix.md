## 0. 最终收口状态（2026-12-29，XY-AUDIT-003）

- 最终结论：**VS-01～VS-21 全部完成审计、代码/文档修复与收口**；下表原 §10 的“暂不判 A”为审计当时状态，最终状态以本表为准。
- 口径：`A` = 入口→Binder→用例/端口→存储真实接通，且当前代码路径有离线测试/静态门禁证据；真实 Slint/Windows 交互、窄屏视觉与桌面大内存测试列入 `XY-AUDIT-003 §5` 集中补证，不宣称真机通过。
- 最终验证：`cargo fmt --all -- --check` 0；`ui_gate` 0/0（`app.slint=759`）；`engine_gate v1.6` 0/0；`xy-reader-app --lib` 35/0；`xy-reader-store --lib` 25/0；`h_rules` 4/0、`o_explore` 6/0、`q_cache_maintenance` 3/0、`d_subscription` 2/0。

| 切片 | 最终状态 | 说明 |
|---|---|---|
| VS-01 | A（已闭环） | host-b 实测通过，续读链路闭环 |
| VS-02 | A（已闭环） | GAP-001 已修复（`XY-IMPL-058`） |
| VS-03 | A（已闭环） | GAP-005～007 关闭（`XY-IMPL-059`） |
| VS-04 | A（已闭环） | GAP-008～011 + N1～N3 关闭（`XY-IMPL-060`） |
| VS-05 | A（代码闭环·离线验证） | GAP-013/014/015/072/073 + OBS；修复见 `XY-PLAN-021` |
| VS-06 | A（代码闭环·离线验证） | GAP-016/017/080/081/082 + OBS |
| VS-07（含 VS-14/VS-20） | A（代码闭环·离线验证） | GAP-018～021 + OBS |
| VS-08 | A（代码闭环·离线验证） | GAP-022～024 + OBS |
| VS-09 | A（代码闭环·离线验证） | GAP-025～029（下拉/重置保留原型注记） |
| VS-10 | A（代码闭环·离线验证） | GAP-030～034 |
| VS-11 | A（代码闭环·离线验证） | GAP-035～039，真实逐条校验 |
| VS-12 | A（代码闭环·离线验证） | GAP-040～045（删书清缓存口径） |
| VS-13 | A（代码闭环·离线验证） | GAP-046～053（独立添加页口径） |
| VS-15 | A（代码闭环·离线验证） | GAP-054～056 |
| VS-16 | A（代码闭环·离线验证） | GAP-012/057～062 |
| VS-17 | A（代码闭环·离线验证） | GAP-063～067（独立分组页口径） |
| VS-18 | A（代码闭环·离线验证） | GAP-068～071 |
| VS-19 | A（代码闭环·离线验证） | GAP-074～076 + OBS-044 注记 |
| VS-21 | A（代码闭环·离线验证） | GAP-077～079 + OBS-045 注记 |

# 01 垂直切片复核矩阵（阶段 0 骨架 + VS-01/VS-02 校准 + VS-03～VS-21 复核/初检）

- 单轨状态同步（2026-12-28 VS-08 轻量复核）：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ 624a54e` 复核 VS-08，定向测试/门禁/schema 全绿，GAP-022/023/024、OBS-019/020 源码确认仍存在，无新增缺口；真实 UI 待大内存集中补证，VS-08 暂不判 A；证据 `host-a/vs08_single_*`、`10_vs08_audit.md §8`。

- 判定口径：`A` 已闭环；`B` 合法本地状态/局部 UI 状态；`C` 已知能力边界；`D` 后端缺口或假闭环；`E` 文档或证据偏差。严重级 `P0/P1/P2`。
- 证据范围：阶段 0/VS-01/VS-02 为静态追溯 + host-a 静态/单测 + host-b 全量测试与真实桌面壳交互（Xvfb/openbox，41 张截图）；VS-03 初检为主机 A 静态/轻量 + host-b 桌面/全量/真实 UI 复核（49 张截图），发现 GAP-005/006/007；后续修复由 `XY-IMPL-059` 完成并经主机 B 25 张截图复核关闭。B3 Android 与 B4 fixture 受限未执行。
- 说明：切片文档写于旧目录结构；本表按 `00_baseline_and_sources.md §3` 映射到当前基线路径后核对。
- 状态同步（2026-12-27）：阶段 0/VS-01/VS-02 快照基于 `main 61f9e3a`；VS-02 的 GAP-001 已由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。VS-03 初检基于 `main bb9ba88`（见 §3.1、`05_vs03_audit.md`、`remote-vs03-b.md`）；新增 GAP-005/006/007（P2）已由 `XY-IMPL-059` 修复（基线 `main 540aea0`），主机 B 复核与真实 UI 通过，合并入 `main`，**VS-03 最终判定 A**；证据 `docs/test/evidence/vs03-gap-fix-20261227/`。
- 状态同步补充（2026-12-27 VS-04 初检 + 主机 B 复核）：VS-04 找书加书架主机 A 静态/轻量审计基于 `main 797b3e8`（分支 `task/vs04-audit-a` @ `7dc118d`，详见 §3.2、`06_vs04_audit.md`、`host-a/vs04_*`）；主机 B 基于 `task/vs04-audit-a` 完成 `task/vs04-audit-b` @ `844fdca` 真实 UI/自动化复核（`remote-vs04-b.md`、37 张截图、日志/DB 快照），**GAP-008（P1）与 GAP-009～012（P2）全部经真实 UI 确认**，无新增 D 级缺口；主机 A 独立干净集成工作树复核并快进合入 `main`；**VS-04 暂不判 A**；2026-12-27 后续用户决定：GAP-012 移交 VS-16，GAP-008/009/010/011 + OBS-008 方案 `XY-PLAN-019` 待确认启动。
- 状态同步补充（2026-12-27 VS-04 修复方案）：用户确认 **GAP-012 移交 VS-16**；GAP-008/009/010/011 + OBS-008 修复方案已整理为 `XY-PLAN-019`（状态：已整理·待确认启动，仅规划未改业务代码/UI/schema/依赖）；VS-04 仍暂不判 A，待确认启动后按方案实施与主机 B 复核。
- 状态同步补充（2026-12-27 VS-04 最终收口）：`XY-IMPL-060` 已完成，**GAP-008～011 + OBS-008 + N1～N3 全部关闭，VS-04 判定为 A**；GAP-012 移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 不纳入。
- 状态同步补充（2026-12-28 VS-16 主机 A 初检）：基于 `task/vs15-audit-a @ bbd1ded` 建 `task/vs16-audit-a` 完成发现页只读初检（`o_explore` 6/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-057（D+UI-P2 刷新源吞当前分类书单失败并虚假报成功）**、**GAP-058（D+UI-P2 分组筛选在来源改组后滞留致列表空白）**、**GAP-059（D+UI-P2 编辑来源弹层缺遮罩拦截/固定高 396 风险）**、**GAP-060（D+UI-P2 放弃编辑确认不继续原意图且无脏改动也弹确认）**、**GAP-061（D+UI-P2 成功 message/stale 投影未接入 UI 且旧成功消息不清理）**、**GAP-062（D+B+E-P2 书源更新 explore_url/导入后发现缓存不失效）**、OBS-034～036；既有 **GAP-012**（移交 VS-16）探针确认仍存在，不重复编号；详见 §3.14、§18、`17_vs16_audit.md`。
- 状态同步补充（2026-12-28 VS-18 主机 A 初检）：基于 `task/vs17-audit-a @ e9e8a70` 建 `task/vs18-audit-a` 完成缓存查看与维护补全只读初检（`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-068（D+B+UI-P2 当前章“已缓存/未缓存”按本次命中+章节总条目>0 推断，首次加载/他章残留误报，探针确认）**、**GAP-069（D+E-P2 缓存概览/清理在 UI 线程同步执行 SQLite+文件删除，未走 AsyncTasks）**、**GAP-070（D+UI-P2 刷新/重载失败保留旧成功消息与错误同屏）**、**GAP-071（D+UI-P2 阅读页离线缓存清理失败不投影浮层错误/概览，改写全局错误条并与浮层重叠，待 host-b）** 与 OBS-040～042；VS-06 GAP-016/017、OBS-012～014 等沿原编号不重复；详见 §3.16、§20、`19_vs18_audit.md`；**VS-18 暂不判 A**，待主机 B 复核与用户确认修复批次。
- 状态同步补充（2026-12-28 VS-19 主机 A 初检）：基于 `task/vs18-audit-a @ 68520ef` 建 `task/vs19-audit-a` 完成应用外观基础设置只读初检（`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11）；新增 **GAP-074（D+UI-P2 书架密度「舒适/紧凑」仅改勾选与 DB 值，`compact` 未被卡片布局引用、书架视觉完全不变且 `XY-IMPL-024 §1` 文档漂移）**、**GAP-075（D+E-P2 同族：书架本地封面在 UI 线程逐本同步 `Image::load_from_path`、无缓存/后台/代次，`show_covers=false` 仍加载，违反 `XY-ARCH-011 §1.2`）**、**GAP-076（D+UI-P2 侧栏/底栏主题切换保存失败仅写维护页错误槽，当前页面无可见错误反馈）** 与 OBS-043（外观区固定 256px/行 34px/标签 92px/38px 按钮压缩与 115% 裁切、错误单行 elide 待 host-b 实测）、OBS-044（最新整合原型外观模态含预览/主题色/显示首页/恢复默认 vs 当前维护页基础子集，VS-19 范围注记已排除，待用户确认口径）；编号避让 `main` VS-05 主机 B 的 GAP-072/073，自 GAP-074 起；详见 §3.17、§21、`20_vs19_audit.md`；**VS-19 暂不判 A**，待主机 B 复核与用户确认修复批次。
- 状态同步补充（2026-12-28 VS-21 主机 A 初检）：基于 `task/vs19-audit-a @ 8e679fd` 建 `task/vs21-audit-a` 完成词典查词只读初检（`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11）；新增 **GAP-077（D+UI-P2 词典浮层面板空白区点击穿透关闭，同遮罩族）**、**GAP-078（D+E-P2 查词关闭/重试/换词不取消在途 HTTP，15s/规则顺序执行并占用 4 worker AsyncTasks）**、**GAP-079（D+E-P2 非 RuleFailed 错误直拼 `查词失败：{other}` 泄漏 storage error 等英文/内部细节）** 与 OBS-045（最新整合原型词典浮层拼音/生词本/收起/本地词库/鼠标选中触发 vs 当前长按+操作条+规则六态）、OBS-046（滚动模式选区完全滚出视口操作条固定左上）、OBS-047（XY-SPEC-003/XY-IMPL-026 旧实现描述滞后与「不做在线词典」术语歧义）、OBS-048（dispatch_dictionary_task 忽略 tasks.spawn 返回 bool，队列满永久 loading 跨任务问题）；详见 §3.18、§22、`21_vs21_audit.md`；**VS-21 暂不判 A**，待主机 B 复核与用户确认修复批次。
- 状态同步补充（2026-12-28 VS-17 主机 A 初检）：基于 `task/vs16-audit-a @ 14c1c3c` 建 `task/vs17-audit-a`，完成书架分组与编辑态只读初检（`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-063（D+UI+E-P2 分组管理独立页/删除去向「默认」与最新原型模态/「未分组」冲突且输入无 maxlength）**、**GAP-064（D+UI-P2 移动分组/书籍信息弹层缺遮罩与面板拦截，可穿透且点遮罩不关闭）**、**GAP-065（D+UI-P2 移动弹层打开时 Esc/返回先退出选择模式且弹层残留）**、**GAP-066（D+UI-P2 书架换源成功后信息弹层仅刷新来源字段，目录/进度等仍为旧值）**、**GAP-067（D+E-P2 0011 未归一遗留真实内置行，摘要出现重复只读影子组且移动目标被拒）** 与 OBS-037～039（订阅源网格记录已被后续 UI 系列覆盖、BookGroupsPage 布局/限长卫生、旧反馈槽残留）；与 VS-12 GAP-040～045/042/043/044/045 同族不重复编号；详见 §3.15、§19、`18_vs17_audit.md`；**VS-17 暂不判 A**，待主机 B 复核与用户确认修复批次。
- 状态同步补充（2026-12-27 VS-05 主机 A 初检）：基线 `main 2091113`（分支 `task/vs05-audit-a`），VS-05 订阅阅读静态/轻量完成（`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`net feed_fetch` 4/0、fmt/两门禁 0/0），新增 **GAP-013（D-P1）/GAP-014（D/E-P2）/GAP-015（D/UI-P2，待 host-b 确认）** 与 OBS-009～011，详见 §3.3、`07_vs05_audit.md`、`host-a/vs05_probe.txt`；**VS-05 暂不判 A**，待主机 B 复核与用户确认修复批次。
- 状态同步补充（2026-12-27 VS-06 主机 A 初检，另一台主机暂不可用）：因主机 B 暂不可用，主机 A 基于 `task/vs05-audit-a @ 5fa9943` 建 `task/vs06-audit-a` 继续 VS-06 基础维护静态/轻量初检（`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0，探针 1/0），新增 **GAP-016（D/E-P2 维护页错误文案直出英文/OS 错误/key/绝对路径）、GAP-017（D/UI-P2 关闭维护页重进显示虚假「已取消恢复」）** 与 OBS-012～014，详见 §3.4、`08_vs06_audit.md`、`host-a/vs06_probe.txt`；**VS-06 暂不判 A**，待主机 B 复核；VS-05 主机 B 复核仍待执行。
- 状态同步补充（2026-12-27 VS-07 主机 A 初检，另一台主机暂不可用）：基于 `task/vs06-audit-a @ daed518` 建 `task/vs07-audit-a`，完成 VS-07「统计与首页续读」并合并核对 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准（`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0，探针 1/0）；新增 **GAP-018（D/UI-P2 首页阅读记录行/全部记录错绑 recent 下标、维护页入口「查看书架」回维护页）、GAP-019（D/E-P2 首页错误文案直出英文前缀/源失败内部细节）、GAP-020（D/E-P2 今日一句写死原型引文与《山河入卷》第二章）、GAP-021（D/UI-P2 损坏 reading.goal 阻断本地聚合、部分失败 stale 误清）** 与 OBS-015～018，详见 §3.5、`09_vs07_audit.md`、`host-a/vs07_probe.txt`；**VS-07 暂不判 A**，VS-14/VS-20 随此综合初检一并待 host-b 复核；VS-05/VS-06 主机 B 复核仍待执行。
- 状态同步补充（2026-12-27 VS-08 主机 A 初检，另一台主机暂不可用）：基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a`，完成 VS-08「书签」静态/轻量初检（`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`app lib` 30/0、fmt/两门禁 0/0，探针 1/0）；新增 **GAP-022（D/UI-P2 独立书签页「← 书架」实际返回设置与维护）、GAP-023（D/UI-P2 独立页说明称按书籍与阅读位置排序、实际全局按最近更新排序）、GAP-024（D/E-P2 书签错误文案直出英文前缀/内部细节）** 与 OBS-019（excerpt 模糊恢复未实现）/OBS-020（旧成功条残留），详见 §3.6、`10_vs08_audit.md`、`host-a/vs08_probe.txt`；**VS-08 暂不判 A**，待主机 B 复核；旧构建辅助截图已注明非正式复核。
- 状态同步补充（2026-12-27 VS-09 主机 A 初检，另一台主机仍不可用）：基于 `task/vs08-audit-a @ 10a7d4f` 建 `task/vs09-audit-a`，完成 VS-09「规则管理」静态/轻量初检（`h_rules` 3/0、关联集成 4+2+2=8/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0 源码已删）；新增 **GAP-025（B/D-P2 词典规则编辑重名直出 SQLite UNIQUE 错误）、GAP-026（D/E-P2 规则错误文案直出英文前缀/正则解析/SQLite 细节/内部 ID）、GAP-027（D/UI-P2 取消编辑/Esc/Alt+Left 误关闭整个规则页而非退出编辑）、GAP-028（D/UI-P2 规则页结构/文案偏离最新整合原型）、GAP-029（D/UI-P2 编辑器字段靠 placeholder、超时/排序无可见标签）** 与 OBS-021（旧成功条与错误并存）/OBS-022（timeout_ms 存而不用）/OBS-023（TXT 章节/卷名坏正则保存不校验），详见 §3.8、`11_vs09_audit.md`、`host-a/vs09_*`；**VS-09 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次。
- 状态同步补充（2026-12-27 VS-10 主机 A 初检，另一台主机仍不可用）：基于 `task/vs09-audit-a @ c73b24c` 建 `task/vs10-audit-a`，完成 VS-10「替换净化应用」静态/轻量初检（`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、fmt/两门禁 0/0、临时只读探针 1/0 源码已删）；新增 **GAP-030（D+B-P2 刷新/重试当前章使用已过滤章节标题重判作用域，首次 `Z` → 刷新 `X`）**、**GAP-031（D+B-P2 同 `sort_order` 启停/编辑改变 `updated_at` 导致生效顺序漂移，同一启用集合 `乙丙`→`丙丙`）**、**GAP-032（B+D-P2 历史/外部空 pattern 运行期无防护，正文边界插入膨胀 `X甲X乙X`/`YXYAYXYBYXY`）**、**GAP-033（D+E-P2 规则读取失败静默返回未净化正文，违背 `XY-ENG-001 §7.3`）**、**GAP-034（D/UI-P2 最新整合原型「阅读选项」的「替换净化」手动重净入口缺失）**；观察 OBS-025（保存过滤后坐标导致规则变更续读漂移，记录已声明 clamp）、OBS-026（每章重复编译正则，旧审计 10-3）；`OBS-022` 沿用 VS-09。详见 §3.9、`12_vs10_audit.md`、`host-a/vs10_*`；**VS-10 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次。
- 状态同步补充（2026-12-27 VS-11 主机 A 初检，另一台主机仍不可用）：基于 `task/vs10-audit-a @ 5009d83` 建 `task/vs11-audit-a`，完成 VS-11「换源」静态/轻量初检（`j_book_switch` 2/0、`app lib` 30/0、fmt/两门禁 0/0、临时只读探针 1/0 源码已删）；新增 **GAP-035（D/UI-P2 换源选项 8 项仅会话位掩码不传后端，toast 虚假生效）**、**GAP-036（D/UI+E-P2 顶部菜单校验作者/加载详情无行为、菜单与选项切换不写阅读日志）**、**GAP-037（D-P2 逐条校验为 520ms 本地计时按初始 `chapter_count` 枚举，无后端校验）**、**GAP-038（D/E-P2 换源错误文案直出 `invalid input:`/`book not found:` 与 detail_key）**、**GAP-039（B/D-P2 换源后旧章节缓存成孤儿且「删除已下载章节」无后端）** 与 OBS-027（详情失败候选静默丢弃/目录失败记 0 无原因）、OBS-028（切换失败旧「正在切换书源…」与错误并存）；详见 §3.10、`13_vs11_audit.md`、`host-a/vs11_*`；**VS-11 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次。

- 状态同步补充（2026-12-27 VS-12 主机 A 初检，另一台主机仍不可用）：基于 `task/vs11-audit-a @ 34d93f0` 建 `task/vs12-audit-a`，完成 VS-12「书架管理」静态/轻量初检（`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、fmt/两门禁 0/0、临时只读探针 1/0 源码已删、schema v11）；新增 **GAP-040（D+UI+E-P2 删除/移出语义与最新原型冲突且删除后章节缓存成孤儿）、GAP-041（D+UI-P2 搜索「收起」在 query 非空时无效）、GAP-042（D+UI-P2 置顶卡仍可拖拽/落点并报 `invalid input:`）、GAP-043（D+E-P2 书架错误文案直出英文前缀/内部 ID）、GAP-044（D+UI-P2 删除二次确认遮罩缺少指针拦截可穿透）、GAP-045（D+UI-P2 空自定义分组误套书架空态文案）** 与 OBS-029（原型菜单/管理弹层差异，已登记边界）/OBS-030（置顶标记重复与实现记录滞后）；详见 §3.11、`14_vs12_audit.md`、`host-a/vs12_*`；**VS-12 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次。
- 状态同步补充（2026-12-27 VS-13 主机 A 初检，另一台主机仍不可用）：基于 `task/vs12-audit-a @ 8305bac` 建 `task/vs13-audit-a`，完成 VS-13「本地导入与添加 URL」静态/轻量初检（`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、临时只读探针 1/0 后删源码、schema v11；未改业务代码/UI/schema/依赖）；新增 **GAP-046（D+E-P1 UI 线程同步执行导入/URL 网络抓取）**、**GAP-047（D+E-P2 导入/URL 错误文案直出英文前缀/OS 错误/示例 URL）**、**GAP-048（D+UI-P2 成功提示在后续失败后残留并与错误条并存）**、**GAP-049（D+B-P2 URL 重导更新目录后进度/书签 chapter_id 被置空未重定位）**、**GAP-050（D+B+UI-P2 卷规则 is_volume 卷条可打开空白页且章数/提示不一致）**、**GAP-051（D+B-P2 同文件不同路径写法重复建书）**、**GAP-052（D+UI+E-P2 导入入口/独立页形态与最新原型添加本地书籍模态不一致）**、**GAP-053（D+B+UI-P2 本地导入未按原型归入文学优先分组）**，观察 OBS-031（整本重复解码/逐规则重读/坏规则静默跳过）、OBS-032（XY-IMPL-014 旧路径与仅 fixture 描述滞后）；VS-13 暂不判 A，待主机 B 复核与用户确认修复口径；VS-05～VS-12 host-b 复核仍待另一台主机恢复后执行；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。
- 状态同步补充（2026-12-28 VS-15 主机 A 初检，另一台主机仍不可用）：基于 `task/vs13-audit-a @ 91ad38d` 建 `task/vs15-audit-a`，完成 VS-15「导出与诊断」只读初检（`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、临时只读探针 1/0 后删源码、schema v11）；新增 **GAP-054（D+E-P2 诊断报告未对齐 `XY-ARCH-011 §5.2`：仅 11/22 表计数，缺平台能力矩阵摘要与最近错误摘要）**、**GAP-055（D+E-P2 UI 回调同步执行诊断导出/全量备份解析/写文件，未走 AsyncTasks）**、**GAP-056（D+UI-P2 导出失败后残留上次成功消息与绝对路径，成功/错误同屏）**、OBS-033（报告最近备份失败行直出原始英文/JSON 解析错误与 backup id；同毫秒覆盖同名文件且直接 `fs::write` 非临时+rename；XY-IMPL-016 旧 schema/路径滞后）；VS-06 已登记 GAP-016/017、OBS-012～014 不重复编号；VS-15 暂不判 A；VS-05～VS-13 host-b 复核仍待另一台主机恢复后执行；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。- **状态同步补充（2026-12-28 VS-06 主机 B 复核完成）**：主机 B `task/vs06-audit-b @ c16ddf8`（基于 `daed518`）完成 VS-06 基础维护只读复核（5 vCPU/8.2 GiB，Xvfb 1280×800/960×700/720×520，36 张截图/15 份日志/DB 快照）：桌面壳 **34 passed/0 failed/2 ignored**、根 **418 passed/1 failed**（既有 root 权限项，`nobody` 7/0 有效 **419/0**）、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、`xy-doctor` 7/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；**GAP-016/017 与 OBS-012/013/014 全部确认复现**，新增 **GAP-080（D+UI-P2 原 N1 错误条不吸顶/底部失败不可见/成功外观操作后旧错残留）**、**GAP-081（D+UI-P3 原 N2 0 条缓存分类清理按钮未禁用）**，原 OBS-013 按定级条件升级 **GAP-082（D+UI-P3 诊断卡固定 104px 按钮压缩贴底）**；同步 `08_vs06_audit.md §8`、`remote-vs06-b.md`、01/02/03/04、`XY-PLAN-017 §8.16`、README、索引 v5.13、OVERVIEW 补记 34；**VS-06 暂不判 A**，未改业务代码/UI/schema/依赖。

## 1. 21 切片总览

| 切片 | 名称 | 实现记录 | 当前状态 | 备注 |
|---|---|---|---|---|
| VS-01 | 阅读续读 | `XY-IMPL-001 v1.2` | **A（host-b 实测通过）** | 校准试点；静态闭环、12 项 Host 集成测试、host-b 真实 UI/重启/清缓存实测通过 |
| VS-02 | 基础阅读设置 | `XY-IMPL-002 v1.0` | **A/C（阶段 0 另有 D-P2 GAP-001，已修复复核合入）** | 校准试点；主链路与 host-b 真实 UI/重启通过、合法预览有说明；GAP-001 已由 `XY-IMPL-058` 修复复核并合入 `main 6c6eac7` |
| VS-03 | 书源就绪 | `XY-IMPL-003` | **A（GAP-005～007 已修复关闭；`XY-IMPL-059`）** | 阶段 2 首片；初检自动化与真实 UI 主链路/持久化通过（a_source_ready 2/0，49 张截图），发现 GAP-005/006/007 三个 P2；随后 `XY-PLAN-018`/`XY-IMPL-059` 修复并由主机 B 复核（桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项有效 411/0、25 张截图全部通过），三项关闭；残余 GAP-004/OBS-003/004② 经用户确认三项一起暂停（保留登记）；下一片 VS-04 找书加书架待排查 |
| VS-04 | 找书加书架 | `XY-IMPL-004` | **初检/复核完成·修复方案已整理·暂不判 A（GAP-008 P1、GAP-009～011 P2 + OBS-008 纳入 `XY-PLAN-019` 待确认启动；GAP-012 已移交 VS-16）** | 主机 A `7dc118d`：`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、`o_explore` 6/0、`app lib` 25/0、fmt/门禁 0/0；主机 B `844fdca`：桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项 `nobody` 7/7 有效 411/0、真实 UI 37 张截图主链路/重启通过，确认 GAP-008～012、补充 OBS-008，无新增 D；2026-12-27 用户确认 GAP-012 移交 VS-16，其余四项+OBS-008 方案见 `XY-PLAN-019`（仅规划未改业务代码）；详见 §3.2、`06_vs04_audit.md`、`remote-vs04-b.md` |
| VS-05 | 订阅阅读 | `XY-IMPL-005` | **主机 A 初检完成·待主机 B 复核（GAP-013 P1、GAP-014 P2、GAP-015 D/UI-P2 待确认；暂不判 A）** | 基线 `main 2091113`；`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`net feed_fetch` 4/0、fmt/两门禁 0/0；探针确认文章手动标记已读无效/单页不可达、订阅错误文案直出英文前缀+URL；静态发现添加成功弹窗不关闭/不选中/筛选隐藏新源；详见 §3.3、`07_vs05_audit.md` |
| VS-06 | 基础维护 | `XY-IMPL-007` 叠加 VS-15 诊断/VS-18 缓存/VS-19 应用外观 | `e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0；**主机 B 复核（`task/vs06-audit-b @ c16ddf8`）**：桌面壳 34/0/2 ignored、根 418/1 既有 root 项 `nobody` 7/0 有效 419/0、`xy-doctor` 7/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11 | **暂不判 A**：主机 A 初检 GAP-016（D/E-P2 错误文案直出英文/OS/key/绝对路径）、GAP-017（D/UI-P2 关闭重进虚假「已取消恢复」）、OBS-012～014；**主机 B 真实 UI 确认 GAP-016/017 与 OBS-012/013/014（36 张截图）**，新增 **GAP-080（D+UI-P2 原 N1 错误条在滚动首行底部失败不可见 + 成功外观操作后旧错残留）**、**GAP-081（D+UI-P3 原 N2 0 条缓存清理按钮未禁用）**，原 OBS-013 升级 **GAP-082（D+UI-P3 诊断卡 104px 按钮约 30px 压缩贴底）**；证据 10/15/16/17/18/19/20/23/25/32/33/34 等；详 `08_vs06_audit.md §8`、`remote-vs06-b.md` | 主机 B 复核完成；待用户确认修复批次后修复并复验 |
| VS-07 | 统计与首页续读 | `XY-IMPL-008` | **主机 A 初检 + 接替轻量复核完成·真实 UI/大内存补证待集中批次（GAP-018/019/020/021；暂不判 A）** | 基于 `task/vs06-audit-a @ daed518`；`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；会话/汇总/目标/日期/备份/推荐主链路静态/测试通过；探针确认记录行错绑 recent、错误文案直出、损坏 goal 阻断本地聚合；今日一句写死与维护入口查看书架路由静态确认；详情 §3.5、`09_vs07_audit.md` |
| VS-08 | 书签 | `XY-IMPL-009` | **单轨轻量复核完成·待大内存集中补证（GAP-022 D/UI-P2、GAP-023 D/UI-P2、GAP-024 D/E-P2、OBS-019/020；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 624a54e` 单轨复核：`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`app lib` 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-022/023/024 与 OBS-019/020 均仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；`偏移 N/按章节与偏移排序` 按 `XY-IMPL-020 §7.2` C 边界；详情 §3.6、`10_vs08_audit.md §8` |
| VS-09 | 规则管理 | `XY-IMPL-010` | **单轨轻量复核完成·待大内存集中补证（GAP-025 B/D-P2、GAP-026 D/E-P2、GAP-027 D/UI-P2、GAP-028 D/UI-P2、GAP-029 D/UI-P2、OBS-021～023；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ d6c6ee8` 单轨复核：`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-025（编辑重名 UNIQUE 直出）、GAP-026（错误直出英文/正则解析/ID）、GAP-027（取消编辑关整页）、GAP-028（规则中心三页签与原型结构差异）、GAP-029（超时/排序预填裸值无持久标签等）与 OBS-021～023 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详情 §3.8、`11_vs09_audit.md §9` |
| VS-10 | 替换净化应用 | `XY-IMPL-011` | **单轨轻量复核完成·待大内存集中补证（GAP-030 D+B-P2、GAP-031 D+B-P2、GAP-032 B+D-P2、GAP-033 D+E-P2、GAP-034 D/UI-P2、OBS-025/026；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ ef4a702` 单轨复核：`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-030（刷新/重试按过滤后标题重判作用域）、GAP-031（同 sort_order 启停顺序漂移）、GAP-032（历史空模式膨胀）、GAP-033（规则读取失败静默降级）、GAP-034（阅读页缺「替换净化」入口）及 OBS-025/026 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详情 §3.9、`12_vs10_audit.md §9` |
| VS-11 | 换源 | `XY-IMPL-012` + `XY-IMPL-044` | **单轨轻量复核完成·待大内存集中补证（GAP-035 D/UI-P2、GAP-036 D/UI+E-P2、GAP-037 D-P2、GAP-038 D/E-P2、GAP-039 B/D-P2、OBS-027/028；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 3c05f0f` 单轨复核：`j_book_switch` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-035（8 项选项仅本地会话位掩码）、GAP-036（顶部菜单两项 no-op 且不写日志）、GAP-037（520ms 本地计时伪校验）、GAP-038（错误文案直出英文前缀/内部 ID）、GAP-039（换源后旧章节缓存孤儿与删除已下载章节无后端）及 OBS-027/028 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详情 §3.10、`13_vs11_audit.md §9` |
| VS-12 | 书架管理 | `XY-IMPL-013` | **单轨轻量复核完成·待大内存集中补证（GAP-040～045、OBS-029/030；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 784de40` 单轨复核：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-040（移出保留进度缓存原型口径 vs 硬删清进度+缓存孤儿）、GAP-041（query 非空时搜索收起无效）、GAP-042（置顶卡仍可拖拽/落点）、GAP-043（错误文案直出英文前缀/内部 ID）、GAP-044（删除确认遮罩缺拦截）、GAP-045（空分组套全局空态）及 OBS-029/030 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详见 §3.11、`14_vs12_audit.md §9` |
| VS-13 | 本地导入与添加 URL | `XY-IMPL-014` | **单轨轻量复核完成·待大内存集中补证（GAP-046 P1；GAP-047～053 P2；OBS-031/032；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 05016bd` 单轨复核：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-046（导入/URL 在 UI 回调同步执行）、GAP-047/048（错误直出英文/OS/示例 URL、成功条残留）、GAP-049（URL 重导 chapter_id 置空未重定位）、GAP-050（卷条 is_volume 未被阅读/计数正确消费）、GAP-051（路径未规范化重复建书）、GAP-052（入口/独立页偏离原型模态）、GAP-053（未自动归入「文学」组）及 OBS-031/032 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详表 `15_vs13_audit.md §9` |
| VS-14 | 首页补全 | `XY-IMPL-015` | **随 VS-07 综合初检完成·待 host-b（暂不判 A）** | 推荐加载/源循环/刷新保旧/推荐进详情由 `m_home_completion` 3/0 覆盖；相关缺口/观察见 VS-07（GAP-019/021、OBS-017）与 §3.5 |
| VS-15 | 导出与诊断 | `XY-IMPL-016` | **单轨轻量复核完成·待大内存集中补证（GAP-054、GAP-055、GAP-056 均 P2；OBS-033；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 8fbc5fb` 单轨复核：`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-054（报告仅统计 11/22 表且无平台能力矩阵/最近错误摘要）、GAP-055（UI 回调同步导出）、GAP-056（失败后旧成功消息+绝对路径残留）及 OBS-033（备份读取原始错误/同毫秒覆盖/直接覆盖写、文档滞后）仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详情 §3.13、`16_vs15_audit.md §9` |
| VS-16 | 发现页 | `XY-IMPL-021` | **单轨轻量复核完成·待大内存集中补证（GAP-012 仍存在；GAP-057～062 均 P2；OBS-034～036；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ bc5ebea` 单轨复核：`o_explore` 6/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-012（跨源旧错误/stale 残留）、GAP-057（刷新源吞书单失败）、GAP-058（分组筛选滞留）、GAP-059（编辑弹层无遮罩拦截/固定高）、GAP-060（放弃编辑确认不续动作、on_open_sources 干净也确认）、GAP-061（entries_message/stale 未接 UI、旧成功消息不清）、GAP-062（发现缓存不随书源更新失效）及 OBS-034～036 仍存在，无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详表 `17_vs16_audit.md §9` |
| VS-17 | 书架分组与编辑态 | `XY-IMPL-022` | **单轨轻量复核完成·待大内存集中补证（GAP-063～067 均 P2；OBS-037～039；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 8c9b915` 单轨复核：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-063（S10 独立页/默认 vs 原型模态/未分组、无 maxlength）、GAP-064（移动/信息弹层无遮罩与面板拦截）、GAP-065（Esc 先退选择且移动菜单残留）、GAP-066（换源后信息仅刷新来源）、GAP-067（0011 未归一真实内置行、影子组/移动被拒）及 OBS-037～039 仍存在，GAP-040～045 沿用 VS-12 结论；无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详 `18_vs17_audit.md §9` |
| VS-18 | 缓存查看与维护补全 | `XY-IMPL-023` + `XY-IMPL-051` | **单轨轻量复核完成·待大内存集中补证（GAP-068～071 均 P2；OBS-040～042；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ 50b350f` 单轨复核：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-068（当前章状态仍按本次命中+总条目推断、无按章存在性查询）、GAP-069（概览/清理同步 UI 线程、无 AsyncTasks/忙态/代次）、GAP-070（刷新/重载失败保留旧成功消息、错误成功同屏）、GAP-071（阅读页浮层失败不投影浮层错误/概览、全局条绘制在浮层后）及 OBS-040～042、VS-06 GAP-016/017 仍存在；无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详 `19_vs18_audit.md §9` |
| VS-19 | 应用外观基础设置 | `XY-IMPL-024` | **单轨轻量复核完成·待大内存集中补证（GAP-074～076 均 P2；OBS-043～044；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ f4ba64e` 单轨复核：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-074（`compact` 仍只在卡片声明/传参、布局无引用，舒适/紧凑视觉不变）、GAP-075（本地封面同步 `Image::load_from_path`、`show_covers=false` 仍加载、无缓存/代次）、GAP-076（侧栏/底栏主题保存失败仅 stderr+维护页 `maintenance-appearance-error`，当前页无可见反馈）及 OBS-043（固定 256/34/92px+单行 elide）、OBS-044（原型外观模态 vs 维护页内联基础子集）仍存在；无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详 `20_vs19_audit.md §9` |
| VS-20 | 首页补缺 | `XY-IMPL-025` | **随 VS-07 综合初检完成·待 host-b（暂不判 A）** | 目标/本地日期/最近上限/偏移重算/备份重建由 `s_vs20_home_goal` 7/0 覆盖；相关缺口/观察见 VS-07（GAP-019/021、OBS-015/016）与 §3.5 |
| VS-21 | 词典查词 | `XY-IMPL-026` | **单轨轻量复核完成·待大内存集中补证（GAP-077～079 均 P2；OBS-045～048；暂不判 A）** | 2026-12-28 在 `task/stage3-audit-a @ d6a69c8` 单轨复核：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-077（`ReaderDictionarySheet` 面板无拦截 TouchArea、点面板空白/文本穿透遮罩关闭）、GAP-078（`dispatch_dictionary_task` 无取消令牌、执行器仍 `SourceCancel::new()`、代次仅丢结果不中止请求）、GAP-079（非 RuleFailed 错误 `查词失败：{other}` 直出 `storage error:`/`invalid input:`）及 OBS-045～048 仍存在；无新增 GAP/OBS；真实 UI/桌面壳/全量列入待大内存集中补证；详 `21_vs21_audit.md §9` |

## 2. VS-01 阅读续读（校准）

证据来源：`apps/reader-desktop/src/bindings/{bookshelf,reader,maintenance}.rs`、`crates/xy-reader-app/src/features/reader/feature.rs`、`crates/xy-reader-app/src/reader/rules/reading_anchor.rs`、`crates/xy-reader-app/src/features/maintenance.rs`、`crates/xy-reader-app/tests/c_reading_resume.rs`、`XY-IMPL-001 v1.2`、`XY-ARCH-006 v1.0`。

| 验收点（文档要求） | UI/回调 → Binder → 用例/仓储 → 证据 | 判定 | 依据/缺口 |
|---|---|---|---|
| 1. 书架打开一本书进入阅读 | 书架卡片 `ShelfUi.open-book` → `bindings/bookshelf.rs:412 on_open_book` → `bindings/reader.rs:1186 open_reading_async` → `ReaderSliceHost.reader_mut().begin_open/open` → 成功后 `finish_open_success` 切 `Route::Reader` | A（host-b 实测通过） | `c_reading_resume::bookshelf_and_first_open_work` 通过；host-b 点击示例书进入第 1 章（`02_reader_open_ch1.png`） |
| 2. 无进度从第 1 章 offset=0 开始 | `ReaderFeature::open` + `reading_anchor::resolve_reading_anchor`（无进度走第 1 章、offset clamp） | A | `bookshelf_and_first_open_work`、`reading_anchor` 规则源文件 |
| 3. 翻页/切章后退出重进回到同一章、同一位置 | `ReaderUi` 翻页/章节回调 → `bindings/reader.rs:1439-1460` 调 `previous_page/next_page`，成功后 `save_progress(now)`；切章 `chapter_turn_async`（约 `:1388`）先保存旧进度→后台加载→成功提交→保存；返回书架 `leave_reader_session`（`:1151`）在跳转前保存并结束会话，保存失败记录错误但不阻断离开 | A（host-b 实测通过） | `page_navigation_maps_to_offset_and_resumes_after_restart`、`save_and_resume_across_restart` 通过；host-b 实测翻页/切章/退出重进/完全重启均回到第二章第 2 页，DB `(1,651)`（`04`～`13` 截图） |
| 4. 目录重排/插入后仍按章 URL 定位原章 | `resolve_reading_anchor`：`chapter_id` 失效时按 `chapter_url` 匹配当前目录，再按 index clamp；偏移独立 clamp | A | `reordered_catalog_resumes_by_chapter_url` 通过 |
| 5. 正文加载失败/空目录有明确状态、不写坏旧进度 | `ReaderFeature` 打开/切章失败保留旧章与旧进度；空目录返回空状态不产生进度；首次加载失败不写进度 | A | `chapter_load_failure_keeps_old_chapter_and_progress`、`initial_load_failure_does_not_write_progress`、`empty_catalog_is_empty_state_without_progress` 通过 |
| 6. 清正文缓存后阅读进度仍在，重进重新加载并回原偏移 | 维护页 `MaintenanceUi.clear-chapter-cache` → `bindings/maintenance.rs:285 on_clear_chapter_cache` → `MaintenanceFeature::clear_chapter_cache` → 删除正文缓存；`ReaderFeature` 保持进度仓储不动，重开重新走章节源 | A | `c_reading_resume::clear_cache_keeps_progress_and_reloads_content` 通过；`e_basic_maintenance.rs` 覆盖基础维护（本轮未单独复跑） |
| 7. UI 层不直接接触内容/持久化内部结构 | `ui/**` 为纯 Slint 模型/回调；`bindings/*.rs` 不直接访问 `rusqlite`/文件/`SqliteReaderStore`，经 `xy-reader-app` 用例；阅读页页图/文本场景由壳层 `reader_render.rs`/`reader_page.rs` 调用 `xy-reader-render`/`xy-reader-text` 做平台视图投影后写入 `ReaderUi` | A（口径注记，E-P2） | 符合 `XY-ARCH-007 v2.0 §2.8`（组合根/壳层注入实现、平台私有视图渲染）与 `XY-ARCH-008`（Slint 只消费投影）；`XY-IMPL-001` 写于旧壳阶段，“UI 不接触渲染内部结构”的旧表述及旧 crate 路径已过时，建议最终文档同步时补迁移注记（不作为功能缺陷） |
| 8. 旧时间戳进度不覆盖新进度 | 进度仓储按时间戳保护；`stale_progress_is_ignored` 覆盖 | A | 通过 |
| 9. 删书级联清理进度且无缓存/文件副作用错误 | 书删除用例级联清理；`deleting_book_cascades_without_cache_side_effects_errors` 覆盖 | A | 通过 |

**VS-01 证据运行**：
- `c_reading_resume`：**12 passed / 0 failed / 0 ignored**（约 3.03s，日志 `host-a/c_reading_resume_20261227.log`）。
- host-b 动态复核：**通过**。Xvfb+openbox 真实窗口（1280×800）执行「打开→翻页（offset 651）→下一章→再翻页→退出→重进→完全重启→清正文缓存→重进」；清缓存后 `content_cache_entries=0`、`read_progress` 仍 `(1,651)`，重进重新加载正文并写回 1 条缓存且回第二章第 2 页。证据：`remote-ui-backend-audit-b.md §3.1`、`host-b/logs/02_ui_interaction.md`、`host-b/screenshots/01`～`23`。

## 3. VS-02 基础阅读设置（校准）

证据来源：`apps/reader-desktop/src/bindings/{settings,fonts}.rs`、`apps/reader-desktop/ui/**`、`crates/xy-reader-app/src/features/settings/mod.rs`、`crates/xy-reader-app/src/features/reader/feature.rs`、`crates/xy-reader-app/src/host.rs`、`crates/xy-reader-model/src/reader/reader_settings.rs`、`crates/xy-reader-store/src/reader/repository/reader_settings_repository.rs`、`XY-IMPL-002 v1.0`、`XY-PLAN-015/016`、`XY-IMPL-050`。

| 核对项 | 链路与证据 | 判定 | 依据/缺口 |
|---|---|---|---|
| 1. 字号/字体/行距/段距/首行缩进/字距即时生效 | `ReaderSettingsSheet`/`ReaderLayoutSettings`/`ReaderFontSettings`/`ReaderScriptSettings` 回调 → `bindings/settings.rs install_settings_callbacks` → `run_settings_action` → `ReaderSettingsFeature::update` → `sync_reader_settings` → `ReaderFeature::apply_settings` → `bindings/reader.rs` 页图/投影刷新；`ReaderUi` 74/74 回调全绑定 | A（host-b 实测通过） | 静态链路通；`c_reading_resume::reading_settings_apply_immediately_and_persist_across_restart` 通过；host-b 实测字号/字距 0.33/行距 2.30/段距 2.0/不缩进/字体切换/简繁/主题/翻页模式均即时重排并写库 |
| 2. 支持范围与合法化（字号、行距、段距、缩进、字距、旧版字段兼容） | `reader_settings.rs:168 sanitized` + 范围常量 + `normalize_font_family_id`（`default/system/serif/思源宋体/imported:*`）；`xy-reader-model --lib` 复跑 **26 passed**（含设置/布局/兼容 7 项），日志 `host-a/reader_model_settings_tests_20261227.log` | A | 模型规整、旧 JSON 缺字段/未知值可加载 |
| 3. 持久化到 `app_settings` 并重启恢复；损坏/缺失回落默认 | `ReaderSettingsRepository` 整份 JSON 存 `"reader.settings"`；`SaveReaderSettings::execute` 先 sanitized 再保存；读取失败回落默认；schema v11 无新增迁移 | A | `reading_settings_apply_immediately_and_persist_across_restart` 通过；host-b 完全重启后设置与进度保持一致（`50`/`51` 截图） |
| 4. 字体切换走字体提供方并反映到排版/重建页图 | `bindings/fonts.rs:96 apply_font_by_id`：`provider.set_active(logical_id)` → `run_settings_action(set_font_family)`；仅当 action 返回 false 才回滚 provider active | A（失败路径原并入 GAP-001，已修复复核合入） | 阶段 0：成功路径通；失败时 `run_settings_action` 只反映保存成功，不反映重排成功，provider active 不回滚（`XY-IMPL-058` 已修复并复核合入 `main 6c6eac7`） |
| 5. 阅读主题（米白/墨夜/豆沙等）/翻页模式 | `ReadingTheme` → `ReaderSettingsSheet` → `commit_settings` → `apply_settings_to_window` 映射 `RenderTheme`/`page-turn-mode`；`ReaderSettingsSheet` 主题/翻页子页 | A（host-b 实测通过） | 投影链路完整；host-b 实测豆沙主题即时变底、覆盖→左右滑动→上下滚动切换并落库；滚动模式实际滚轮、底栏百分比/字符进度与重启恢复（`32`、`45`～`49`、`51` 截图） |
| 6. 对齐、页边距、自动翻页 | 仅 `ReaderLayoutSettings.slint`/`ReaderSettingsSheet.slint` 本地预览状态；底部诚实说明「对齐、页边距与自动翻页当前为界面预览」「页边距暂不改变实际排版」「自动翻页标注界面预览/尚未接入真实翻页」 | C（已知边界） | `XY-PLAN-016 Phase 6A`、`XY-IMPL-050` 已登记；UI 有说明，不判假闭环；host-b 实测点击对齐/页边距仅本地 UI 变化、不写 DB；自动翻页 toast 明示预览（`38`、`39`、`44` 截图） |
| 7. 滚动模式 | `XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已实现并接入；旧 `XY-IMPL-050` 的上下滚动 toast 仅历史 | A（历史口径） | 不按旧记录判缺失 |
| 8. 重排失败回滚语义（文档 `XY-IMPL-002 §3.1`） | 文档称「若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变」；实现：`ReaderSettingsFeature::update` 先 `save.execute(candidate)` 成功即更新 `self.current` 与 DB；随后 `sync_reader_settings` 调 `ReaderFeature::apply_settings`，失败只回滚 `ReaderFeature.settings`；`commit_settings` 重投影 `host.settings().current()`（新值）并报错「排版失败，已回滚阅读设置」 | **D/E-P2（GAP-001，已修复复核合入）** | 阶段 0 原判详见 `03_gap_register.md`；`XY-IMPL-058` 已补 3 项状态机单测 + 1 项真实视口失败集成测试与 3 项桌面文案单测，host-b 复核通过并合入 `main 6c6eac7` |

**VS-02 证据运行**：
- `xy-reader-model --lib`：**26 passed / 0 failed**（含设置相关 7 项）。
- `c_reading_resume::reading_settings_apply_immediately_and_persist_across_restart`：含在 12 passed 内。
- host-b 真实设置面板复核：**通过**。豆沙主题、思源宋体真实下载并应用、字号/字距/行距/段距/缩进、简繁转换（正文即时繁体）、覆盖→滑动→滚动、对齐/页边距/自动翻页预览边界、完全重启保持全部验证；证据 `remote-ui-backend-audit-b.md §3.2`、`host-b/logs/02_ui_interaction.md`、`host-b/screenshots/30`～`51`。
- 阶段 0 尚未执行项：排版失败回滚自动化测试（已在 `XY-IMPL-058` 补齐并通过复核）；GAP-001 已关闭；host-b 观察项见 `03_gap_register.md`。

## 3.1 VS-03 书源就绪（阶段 2 首片，主机 A 校准）

证据来源：`apps/reader-desktop/ui/{app.slint,routes/SourceRoute.slint,pages/SourcePage.slint,components/SourcePanels.slint}`、`apps/reader-desktop/src/bindings/source.rs`、`crates/xy-reader-app/src/{features/source/mod.rs,source/usecases/*.rs}`、`crates/xy-reader-model/src/source/**`、`crates/xy-reader-store/src/{source/**,database/stores/source_store.rs,database/mappers/source_mapper.rs}`、`apps/xy-doctor/src/sources.rs`、`crates/xy-reader-app/tests/a_source_ready.rs`、`XY-IMPL-003 v1.0`、`XY-ARCH-005 v1.2 §7.A`、`XY-DESIGN-004 v1.2 §4.2/§5`、`XY-IMPL-049 v1.0`；详表 `05_vs03_audit.md`。

| 验收点（文档要求） | UI/回调 → Binder → 用例/仓储 → 证据 | 判定 | 依据/缺口 |
|---|---|---|---|
| 1. Legado JSON 导入（单对象/数组/`bookSources`）、校验与失败不写脏数据 | 导入模态 `SearchUi.import-sources` → `bindings/source.rs on_import_sources` → `BookSourceFeature::import_json` → `ImportBookSources` / `LegadoBookSourceImport` → `DefaultSourceRepository` / SQLite；`a_source_ready` 覆盖数组、包装、单对象、非法 JSON、缺失 URL/规则、混合批量 | A（轻量测试通过） | `book_source_import_update_and_preserve_user_state`、`book_source_changes_persist_across_disk_restart` 通过；非法格式错误保留弹窗并本地化 |
| 2. 重复导入按 `source_url` 幂等，保留用户启停/探索/分组 | `source_store.rs::upsert_book_source_draft` 更新规则/名称/备注，保留 `is_enabled`/`is_explore_enabled`/既有分组；两项测试均再次导入断言 `updated_count` 与用户状态 | A（轻量测试通过） | 重导入不产生重复行；用户本地状态不被覆盖 |
| 3. 列表、基础编辑、分组、启停/探索、重启持久化 | 书源列表/详情表单/行内开关 → `bindings/source.rs` → `UpdateBookSource` 校验名称/URL → `DefaultSourceRepository::update_source` → SQLite；新增磁盘 DB 重开测试断言名称/URL/分组/启停/探索/规则保留，空名称被拒不破坏快照 | A（轻量 + host-b 真实 UI 通过；修复后复核通过） | 初检 `a_source_ready` 2 passed；修复后 3 passed（含重排稳定 id 测试）；SQLite schema v11 未改；分组读取顺序按数据库排序（测试按集合断言） |
| 4. 双栏/窄屏、筛选/搜索/计数、导入模态、脏态确认与错误反馈 | `SourcePage.slint`/`SourcePanels.slint`/`SourceRoute.slint`/`bindings/source.rs`；`SearchUi` 30/30 回调已绑定；host-b 初检 49 张截图发现缺口，修复后 `XY-IMPL-059` 25 张截图复核通过 | **A（GAP-005/006/007 已修复关闭）** | 修复后保存/再导入/行内启停按稳定 `source_id` 定位，toast 与详情不串源；错误文案安全且清错；窄屏 toast 避让并支持一次点击保存；详见 `05_vs03_audit.md §8` 与 `03_gap_register.md` |
| 5. 规则校验胶囊/重新校验/更多 | 仅按已保存字段推导配置完整性，不联网；重新校验清错误重投影并 toast；更多按钮提示无可用操作 | C（已登记边界） | `XY-IMPL-049 §5` 明确规则校验不等于真实抓取、更多不伪造菜单；界面有说明 |
| 6. 文件/网络导入 | 未接入；导入弹窗底部明确「当前支持 Legado JSON 数组或单对象；文件/网络导入暂未接入」 | C（已登记边界） | 占位文案提及文件/网络见 OBS-003，不判 D |
| 7. 页面不直接联网/解析，UI 不接触 DB | `bindings/source.rs` 只经 Feature/Host；`ui/**` 纯 Slint；无 `rusqlite`/`reqwest`/解析器直连 | A（静态通过） | 符合 `XY-ARCH-005 §7.A` 与 `XY-ARCH-008` |
| 8. 只读诊断 `xy-doctor sources` | `apps/xy-doctor/src/sources.rs`；`cargo test -p xy-doctor` 7 passed（含不输出 URL、只读不改库） | A | 主机 A 实测 7/0 |

**VS-03 证据运行**：
- 主机 A：`a_source_ready` **2 passed**（原 1 + 新增磁盘重启 1）；`xy-reader-app --lib` **25 passed**；`xy-doctor` **7 passed**；fmt、`ui_gate`（741/0/0）、`engine_gate v1.6`（0/0）通过；日志 `host-a/vs03_*.txt`。
- 主机 B：`a_source_ready` 2/0、app lib 25/0、`xy-doctor` 7/0、桌面壳 **27 passed / 2 ignored**、根 workspace **407 passed / 1 failed**（既有 root 权限项；`nobody` 复验 7/7，有效 408/0）、fmt/两门禁 0/0、桌面 build exit 0；真实 UI 49 张截图主链路与重启通过，但触发 GAP-005/006/007；报告 `remote-vs03-b.md`。
- 初检结论（历史）：VS-03 主链路/持久化通过，发现 GAP-005/006/007（P2），初检阶段暂不关闭为 A。
- **修复后结论（2026-12-27，`XY-IMPL-059`）**：`XY-PLAN-018` 已执行完成；主机 B 复核（`remote-b.md`，25 张截图）：应用 2/0、3/0、25/0，`xy-doctor` 7/0，桌面壳 **28 passed / 2 ignored**、根 **410 passed / 1 failed**（既有 root 权限项，`nobody` 7/7，有效 411/0）、桌面 build exit 0、真实 UI GAP-005/006/007 与重启/回归全部通过；初检桌面壳 fmt 失败由主机 A `9f9ad46` 修正，集成工作树复跑根/桌面壳 fmt 与两门禁 0/0；合并入 `main`，**VS-03 最终判定 A**。

## 3.2 VS-04 找书加书架（阶段 2 第二片，主机 A 初检）

- 基线 `main 797b3e8`，工作分支 `task/vs04-audit-a`，详表 `06_vs04_audit.md`。
- 验收点：搜索派生不落库、详情只读、加入书架单一 `AddBookToShelf` 写 `books`+`chapters` 且可选分组、更新目录保留进度、书架搜索/分组筛选、宽/窄屏返回；发现页找书入口边界（真实发现源未接为 C，选源错误投影见 GAP-012）。
- 主机 A 结果：`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、`o_explore` 6/0、`xy-reader-app --lib` 25/0、fmt 两处 exit 0、`ui_gate` 741 0/0、`engine_gate` v1.6 0/0；临时探测测试输出见 `host-a/vs04_probe.txt`（源码已删除，不入库）。
- 初检结论：主链路/持久化/真实源端到端大体闭环，不判 A；新增缺口：
  - **GAP-008（D，P1）**：分组保留名/超长校验发生在书籍+目录落库之后，返回失败但书架已新增（半写入，UI 与库不一致）；
  - **GAP-009（D/UI，P2）**：详情加载成功后 `detail_message` 未清空，残留「正在加载详情…」；
  - **GAP-010（D/E，P2）**：搜索页空关键词未校验（夹具返回全部 3 本示例书、真实源报「搜索词为空」、发现页空搜索静默）；
  - **GAP-011（D/E，P2）**：搜索/详情/发现错误文案直出 `invalid input:`/`book not found:`/`chapter content unavailable:`/`storage error:` 等英文前缀；
  - **GAP-012（D，P2，2026-12-27 用户确认移交 VS-16）**：发现页坏源→好源切换后旧错误横幅残留。
- 观察项：OBS-005（`XY-IMPL-004` 旧路径，随 GAP-004 暂停）、OBS-006（`search-back-label` 未消费）、OBS-007（窄屏 `close_detail` 未递增详情/目录代次）。
- 主机 B 复核（已完成，`task/vs04-audit-b` @ `844fdca`，仅新增 `remote-vs04-b*` 证据）：桌面壳 28 passed/0 failed/2 ignored；根 410 passed/1 failed 既有 root 权限项经 `nobody` 复验 7/7 有效 411/0；`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0；fmt/`ui_gate` 741 0/0/`engine_gate` v1.6 0/0；37 张真实 UI 截图确认 GAP-008/009/010/011/012（主链路与重启保持通过；新增 OBS-008 真实源全失败与空结果占位并存）；受限未执行 Android NDK/fixture 200 源/托管 CI/真实外网源。
- 集成：主机 A 在 `/home/user/Doubao/chats/38461405970773506-integrate-vs04-20261227` 复核差异仅文档/证据并快进合入 `main`；VS-04 暂不判 A。2026-12-27 用户确认 GAP-012 移交 VS-16、GAP-008/009/010/011 + OBS-008 方案落库 `XY-PLAN-019`（仅规划，未改业务代码）。

## 3.3 VS-05 订阅阅读（阶段 2 第三片，主机 A 初检）

- 基线 `main 2091113`，工作分支 `task/vs05-audit-a`，详表 `07_vs05_audit.md`。
- 验收点：源 URL 幂等添加/分组去重/空名默认；刷新拉取（fixture + 真实 RSS/Atom 路径）事务 upsert 保留已读/进度、失败保留旧条目并记录状态；双栏/窄屏源列表、动态分类、资源列表/网格、加载更多；资源详情按类型主按钮；五类舞台（文章分页/媒体占位与进度/保存/标记已读）；重启恢复与逐级返回；添加弹窗交互与错误文案；10 个回调均绑定；已知 C 边界。
- 主机 A 结果：`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0、`xy-reader-net feed_fetch` 4/0、根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；临时只读探针 1/0（源码已删），输出见 `host-a/vs05_probe.txt`。
- 初检结论：主链路/幂等/持久化/真实抓取回环测试通过，不判 A；新增缺口：
  - **GAP-013（D，P1，探针确认）**：文章舞台「标记已读」无效且显示成功（`save_ok=true / is_read_after=false / progress_after=0`）；单页文章 `next_ok=false` 无法自动已读且手动同样无效；
  - **GAP-014（D/E，P2，探针+既有截图确认）**：空 URL/失败刷新/资源/文章错误直出 `invalid input:`/`chapter content unavailable:`/fixture URL，且失败串写入 `last_update_error`；
  - **GAP-015（D/UI，P2，静态发现，待 host-b 确认）**：添加成功不关闭弹窗、不选中新源、筛选停在「失败」时新源不可见，偏离整合原型。
- 观察项：OBS-009（添加弹窗文案「站点标题」「媒体页」与实现不符）、OBS-010（Alt+Right 前进恢复 16/17 丢失 article_id）、OBS-011（源行 state 仅 `accessible-label`，失败原因重进不可见）；C 边界：跨源未读数、媒体占位、源编辑/删除/搜索/OPML/收藏/阅读记录、真实外网/Android/私有语料受限。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs05-audit-a` 建 `task/vs05-audit-b`，仅新增 `remote-vs05-b*` 证据；真实 UI 宽/窄屏、添加弹窗、刷新失败、文章/媒体舞台、重启恢复与边界核对；完整提示词见 `07_vs05_audit.md §7`）。

## 3.4 VS-06 基础维护（阶段 2 第四片，主机 A 初检 + 主机 B 复核）

- 基线 `task/vs05-audit-a @ 5fa9943`，工作分支 `task/vs06-audit-a`，详表 `08_vs06_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-007` + 后续维护页增量 `XY-IMPL-016`（诊断导出）、`XY-IMPL-023`（缓存概览/分类清理）、`XY-IMPL-024`（应用外观基础设置）及最新整合原型账户菜单对应入口。
- 主机 A 结果：`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs06_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`；`bindings/maintenance.rs=436`、`MaintenancePage.slint=527`、`bindings/appearance.rs=159`。
- 五层链路：`MaintenancePage.slint`/`MaintenanceUi`（18 属性/15 回调）→ `bindings/{maintenance,appearance,confirm,restore}.rs` → `MaintenanceFeature`/`AppearanceFeature` + 用例 → `DefaultBackupRepository`/`FileBackupArchive`/`SqliteReaderStore`（18 数据集）、`DefaultCacheRepository`、`DiagnosticService`、`DefaultSettingsRepository` → schema v11 `app_settings`/`content_cache_entries`/`backups/`。
- 初检结论（主机 A）：缓存清理/概览、备份导出/恢复/拒绝/事务、诊断报告内容、外观持久化/隔离、功能入口真实跳转主链路静态/轻量通过，暂不判 A；新增缺口：
  - **GAP-016（D/E，P2，探针+既有截图确认）**：维护页错误文案直出 `invalid input:`/`chapter content unavailable:`/`storage error:`、OS 错误、缓存 key 与本地绝对路径；Binder 导出备份/诊断失败后还以 `error.to_string()` 覆盖安全投影；`MaintenanceFeature`/`AppearanceFeature` 未统一走 `safe_error_text`。
  - **GAP-017（D/UI，P2，探针确认）**：关闭维护页无条件 `cancel_restore()`，无待确认恢复也写「已取消恢复」，`load()` 不清瞬态消息，重进备份区显示虚假取消提示。
  - 观察：OBS-012（诊断成功消息暴露绝对路径、单行省略易截断）、OBS-013（诊断卡 104px 高度与内容 preferred 高度偏紧，历史截图按钮贴底，待 host-b 真实 UI 确认）、OBS-014（备份无清理入口、每次进页同步解析全部备份文件）。
- C 边界：完整书架导出/WebDAV/日志中心、多备份管理/文件选择/删除 UI、`cache_entries` 不统计清理、无配额/LRU/TTL、生产仅写章节缓存；`XY-IMPL-007/016/023/024` 旧路径/12 数据集清单/入口描述漂移归 GAP-004 暂停类。
- 主机 B 复核（2026-12-28，已完成）：`task/vs06-audit-b @ c16ddf8`（36 张截图/15 份日志/DB 快照；桌面壳 34/0/2 ignored、根 418/1 既有 root 项 `nobody` 7/0 有效 419/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、`xy-doctor` 7/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11）；**GAP-016/017 与 OBS-012/013/014 全部确认**，新增 **GAP-080/081**，原 OBS-013 升级 **GAP-082**；**VS-06 暂不判 A**，详 §3.4.1 与 `08_vs06_audit.md §8`。

### 3.4.1 VS-06 主机 B 复核补充（2026-12-28，`task/vs06-audit-b @ c16ddf8`）

- **确认通过**：账户菜单 6 项跳转维护页对应分区、空缓存禁用态、6 类固定行序与 Other「仅展示」、分类清理二次确认、全量清理失败保留行且用户表不变、备份 18 数据集无缓存/正文、恢复取消/确认/回滚外观与脏 key、外观四组即时生效与隔离、损坏配置保留旧值自动 +30px 无裁切、书签返回/Alt+Right、重启恢复、阅读翻页进度写库均真实通过。
- **GAP-016 确认**：截图 10（清缓存失败 `storage error: ... key=audio:track1 ... remove /tmp/...`）、17（诊断目录冲突 `File exists (os error 17)`）、18（版本不兼容 `invalid input: ...`）、19（损坏 JSON `invalid data: ... line ...`）、20（未知列 `evil_unknown_column`）、32（外观损坏 `key must be a string at line 1 column 2`）；拒绝后原数据保留（DB 快照）。
- **GAP-017 确认**：截图 15（取消恢复后关闭重进）、25（成功恢复后关闭重进）均虚假显示「已取消恢复」；33 进程重启干净。
- **OBS-012 确认**：截图 16/23 成功消息暴露绝对路径且跨关闭重进残留。
- **OBS-013 确认并升级 GAP-082**：截图 04/11/23/29 按钮约 30px（preferred 38px）、下缘 8–12px；功能入口卡 264px 未见明显压缩；外观错误态 +30px 无裁切。
- **OBS-014 确认**：截图 34 两次追加导出累积 3 份 `.json`，进页同步解析全部取最新摘要；属 P2 边界。
- **新增**：**GAP-080（D+UI-P2，原 N1）** 错误条位于 `ScrollView` 首行不吸顶，底部失败不可见，成功外观操作后旧错残留；**GAP-081（D+UI-P3，原 N2）** 0 条缓存分类行「清理」按钮未禁用；**GAP-082（D+UI-P3，原 OBS-013 升级）** 诊断卡固定 104px 按钮压缩贴底。
- **结论**：VS-06 **暂不判 A**，待用户确认修复批次；修复后主机 B 三视口 + 底部失败/空行按钮/诊断卡复验；Android/私有语料/托管 CI/读屏器未执行。


## 3.5 VS-07 统计与首页续读（阶段 2 第五片，主机 A 初检；合并核对 VS-14/VS-20/Phase 1 首页）

- 基线 `task/vs06-audit-a @ daed518`，工作分支 `task/vs07-audit-a`，详表 `09_vs07_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-008` 统计与首页续读 + `XY-IMPL-015` VS-14 首页补全 + `XY-IMPL-025` VS-20 首页补缺 + `XY-IMPL-042/045` 与 `XY-PLAN-016` Phase 1 首页校准增量 + 最新整合原型首页；不碰暂停项 OBS-003/OBS-004②/GAP-004 与移交项 GAP-012。
- 主机 A 结果：`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs07_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`；`app.slint=742`、`HomePage.slint=596`、`bindings/home.rs=413`、`features/home/feature.rs=338`。
- 五层链路：`HomePage.slint`/`HomeUi`（13 属性/12 回调）→ `bindings/home.rs` → `HomeFeature`（`prepare_refresh`/`apply_refresh_result`/`cycle_source`/目标编辑/推荐任务）+ `LoadReadingHome`/`SaveReadingGoal` + `ReaderFeature` 会话记录 → `ReadingSessionStore`（`reading_sessions` 权威 + `reading_book_totals`/`reading_daily_stats` 事务重建）/`SettingsRepository`（`reading.goal`/`stats.local_date_offset_min`）/备份重建 → schema v11/本地日期端口/发现端口。
- 初检结论：会话记录/后台结束、汇总/删除书保留历史/最近 3 本、目标校验/持久化/进度/清除、本地日期与偏移重算、备份恢复重建、推荐源/刷新失败保旧/详情返回等主链路静态/轻量通过；暂不判 A；新增缺口：
  - **GAP-018（D/UI，P2，探针+静态确认）**：首页阅读记录行按 record 下标查仅由 recent 构建的 `home_book_ids` → 错书/越界无响应（探针 recent=[A,B,C]、records=[A,A,B,C]：记录 1 A→B、记录 3 C→无响应）；「全部记录 ›」映射 `open-home-book-detail(0)` 实际打开 recent[0] 而非 records[0]（文档 `XY-IMPL-042 §4.5` 已登记暂映射但实现错位）；从维护页「阅读记录」入口进首页后「查看书架」共用 `close_home` back 返回维护页而非书架（路线 `[Shelf,Maintenance,Home]`）。
  - **GAP-019（D/E，P2，探针确认）**：首页错误文案直出 `storage error: network down`、`invalid input: 阅读目标 JSON 无效：expected ident...`、`测试源（search）：搜索词为空 token=secret`（含 stage/令牌细节）、`chapter content unavailable: content source error: simulated failure for chapter <uuid>`；`HomeFeature` 未走 `safe_error_text`，推荐失败直接拼 `SourceFailure::Display`，Binder 拼 `打开书籍失败：{error}`。
  - **GAP-020（D/E，P2，既有截图+静态确认）**：首页「今日一句」在 `HomePage.slint:557-558` 写死原型引文与《山河入卷》第二章；空数据目录截图 `phase1-shell/home-1280x800.png` 已读/最近 0 本仍展示该书；与 `XY-PLAN-016 §1.2/§3` 不写死演示数据、`XY-IMPL-052 §5` 宣称冲突。
  - **GAP-021（D/UI，P2，探针+静态确认）**：单条损坏 `reading.goal` 使 `LoadReadingHome` 整体失败（首次 `total_books=0/today=0/recent=0/records=0`，推荐 3 条仍载入）；已有旧状态时保留旧统计但清除目标后不自动重载；`apply_refresh_result` 推荐成功无条件 `stale=false`/`any_ok=true`，本地聚合失败而推荐成功时错误条不标「显示的是上次成功内容」。
  - 观察：OBS-015（目标非法输入后取消编辑，校验错误残留首页错误条）、OBS-016（本地日期汇总重建失败/标记读错仅 stderr，`Host::ensure_local_date_summaries` `.ok().flatten()` 吞标记读错，与 `XY-IMPL-025 §4` 口径偏差）、OBS-017（推荐 `SearchBooks("")` 夹具口径与真实源空词/部分源失败边界）、OBS-018（记录时长秒数未格式化/缺章显示「第 0 章」/`home-today` 默认值重复标题小口径）。
- C 边界：首页 P1 可隐藏/默认书架首屏、不含订阅文章会话、`word_count` 偏移/跨章估算、按 `start_at` 归日、不监听运行中时区/午夜事件；首页书签区块/本周阅读/累计读完/连续天数/进度百分比不在 `XY-PLAN-016` Phase 1 范围（`XY-IMPL-042 §4.3` 列后续数据切片）；独立记录页、真实推荐/发现源后续接入；Android/Windows 实机等受限。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs07-audit-a` 建 `task/vs07-audit-b`，仅新增 `remote-vs07-b*`；提示词见 `09_vs07_audit.md §7`；VS-05/06 host-b 复核仍待做）。

## 3.6 VS-08 书签（阶段 2 第六片，主机 A 初检）

- 基线 `task/vs07-audit-a @ 6d344e9`，工作分支 `task/vs08-audit-a`，详表 `10_vs08_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-009` VS-08 书签（`bookmarks` 表、模型/用例、SQLite 仓储、Feature/UI、独立列表页/阅读抽屉/三点菜单、备份/删书/清缓存/换源/重导入闭环）+ UI 改造增量（`XY-IMPL-020 §7.1/§7.2`、`XY-DESIGN-006 §2.1/§2.2`、最新整合原型书签段落、`XY-IMPL-053` 滚动锚点口径）；不碰暂停项 OBS-003/OBS-004②/GAP-004 与移交项 GAP-012。
- 主机 A 结果：`g_bookmarks` 3/0；`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs08_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`；`app.slint=742`、`BookmarksPage.slint=202`、`ReaderPage.slint=1489`、`bindings/bookmark.rs=259`、`features/bookmark/feature.rs=134`、`state.rs=10`、`bookmark_store.rs=117`。
- 五层链路：`BookmarksPage.slint`/`ReaderPage.slint`（三点菜单+抽屉）/`BookmarkUi`/`app.slint` 路由 9 → `bindings/bookmark.rs`（`open_bookmarks_view`/`close_bookmarks`/`open_bookmark`/`remove_bookmark` 确认/`toggle_bookmark`）+ `bindings/reader.rs` 书签投影与失败处理 + `bindings/confirm.rs` → `BookmarkFeature::{load_for_book,load_all,refresh_current,toggle,remove}` → `BookmarkRepository`/`SqliteReaderStore::BookmarkStore`（`0007_create_bookmarks.sql`，按书章/偏移、全局最近更新）→ `ReaderFeature::open_at(Anchor)` + 备份/删书级联/清缓存/换源与重导入重定位。
- 初检结论：新增/移除幂等、同锚点唯一、章节+偏移跳转与当前位置标记、按书排序、独立页确认删除/抽屉直删、重启持久化、删书级联、清缓存保留、备份往返、换源/重导入重定位等主链路静态/轻量通过；暂不判 A；新增缺口：
  - **GAP-022（D/UI，P2，源码+旧构建辅助 UI 确认）**：独立书签页 `BookmarksPage.slint:44` 固定「← 书架」→ `close-bookmarks()` → `routes.back()`；唯一业务入口为维护页功能入口，栈 `[Shelf,Maintenance,Bookmarks]` 实际返回设置与维护页，与按钮文案及 `open_bookmarks_view` 注释“返回回到维护页”矛盾；仅启动恢复 `[Shelf,Bookmarks]` 时文案成立（与 GAP-018(c) 同类）。
  - **GAP-023（D/UI，P2，探针+源码确认）**：独立页 `BookmarksPage.slint:58` 说明“全部书签按书籍与阅读位置排序”，实际全局 `list_bookmarks(None)` 为 `updated_at DESC, created_at DESC` 最近更新排序、可跨书交错；探针 `global_order=[书A ch1, 书B ch0, 书A ch0]`、`global_matches_recent_update_order=true`；`XY-IMPL-009` 与端口注释均写“按最近更新排序”；仅按书抽屉为 `chapter_index ASC, chapter_offset ASC`。
  - **GAP-024（D/E，P2，探针+静态确认）**：`BookmarkFeature` 5 处 `error.user_message()`（`feature.rs:50/63/83/101/119`）+ Binder `bookmark.rs:83/156/255` + 阅读抽屉 `reader.rs:1882/1918` 直出错误；探针 `storage error: SQLITE_BUSY: database is locked`、`删除书签失败：storage error: ...`、`跳转书签失败：chapter content unavailable: content source error: simulated failure for chapter <uuid>`。
  - 观察：OBS-019（`XY-SPEC-001 §3` excerpt 模糊恢复未实现，Anchor 仅 clamp 偏移无失效提示）、OBS-020（独立页仅清界面成功条未清 `BookmarkFeature.message`，删除失败时可能残留上次「已加入书签」）。
- C 边界：`book_marks` 高亮/笔记、`note` 编辑入口、书签搜索、云同步属 `XY-IMPL-009` 范围外；抽屉右侧删除无二次确认符合 `XY-DESIGN-006 §2.1`；独立页说明/抽屉“偏移 N/按章节与偏移排序”而非原型“第 N 屏/按章节与屏排序”已在 `XY-IMPL-020 §7.2` 登记为“未做跨章节页号映射，不伪造第 N 屏”的阶段性口径（滚动/重排仍按原文偏移，见 `XY-DESIGN-006` 补充 7/`XY-IMPL-053`）；首页书签区块归 VS-07 已登记后续数据切片（`XY-PLAN-016 Phase 1`/`XY-IMPL-042 §4.3`）；锚点唯一性仅用例层保证；Android/Windows 实机等受限。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs08-audit-a` 建 `task/vs08-audit-b`，仅新增 `remote-vs08-b*`；提示词见 `10_vs08_audit.md §7`；VS-05/06/07 host-b 复核仍待做）；旧构建辅助截图 `host-a/vs08_prescreen_*` 已注明非正式复核，当前基线正式 UI 截图交 host-b。

## 3.8 VS-09 规则管理（阶段 2 第八片，主机 A 初检）

- 基线 `task/vs08-audit-a @ 10a7d4f`，工作分支 `task/vs09-audit-a`，详表 `11_vs09_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-010` 三张用户表与规则中心管理闭环 + `XY-IMPL-020` 规则页实现记录 + `XY-DESIGN-004/005/006` + `XY-PLAN-016` + 最新整合原型规则段落；规则执行器（VS-10/13/21）只核对接线，不重复判归属。
- 主机 A 结果：`h_rules` 3/0；`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0（合计 8/0）；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs09_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`；`RulePage.slint=539`、`bindings/rule.rs=541`、`features/rule/feature.rs=203`、`state.rs=12`、`rule_store.rs=335`、`rule.rs=191`。
- 五层链路：`RulePage.slint`（`RuleListPanel`/`RuleEditorPanel`/`RulePage`）+ `RuleUi` + `app.slint` 路由 10/账户菜单 718-719 → `bindings/rule.rs`（`apply_rule_snapshot`/`open_rules_view`/`install_rule_callbacks`/dirty baseline/确认删除）+ `bindings/maintenance.rs` 三入口 → `RuleFeature`（三分类 CRUD/启停/排序/message·error 快照）→ `SaveRule`/`ListRules`/`DeleteRule`/`SetRuleEnabled` 用例校验 → `DefaultRuleRepository`/`SqliteReaderStore::RuleStore`（`0008_create_rules.sql` `replace_rules`/`txt_toc_rules`/`dict_rules`）→ 备份三表/清缓存保留/替换净化与 TXT 导入、词典查词下游接线。
- 初检结论：三分类 CRUD/排序/启停/删除、空名称/模式/作用域/超时/TXT 章节卷名/词典 URL 校验、词典名称唯一（新增路径）、更新不存在错误、清缓存保留、备份往返、不影响阅读主链路静态/轻量通过；暂不判 A；新增缺口：
  - **GAP-025（B/D，P2，探针+静态确认）**：词典规则编辑重命名撞已存在名称时，`rule_store.rs` UPDATE 分支未捕获 `UNIQUE`，直出 `storage error: UNIQUE constraint failed: dict_rules.name`（探针 `dict_dup_update_display`）；违反 `XY-IMPL-010 §1`「词典名称唯一、重复保存返回明确错误」；新增重名路径已有中文映射。
  - **GAP-026（D/E，P2，探针+静态确认）**：规则错误文案系统性直出英文前缀/正则多行英文解析/内部 ID/SQLite 细节，`RuleFeature` 用 `error.user_message()` 未接 `safe_error_text`，Binder `on_delete_rule_confirmed`/`on_toggle_rule` 又用 `error.to_string()` 覆盖；探针 `invalid input: 规则名称不能为空`、`invalid input: 正则表达式无法编译: regex parse error: …`、`invalid input: replace rule not found: missing-rule-id`。
  - **GAP-027（D/UI，P2，源码+旧构建辅助截图确认）**：宽屏编辑器点「取消」/Esc/Alt+Left（编辑态）走 `RuleNavAction::Close` 关闭整个规则页回设置与维护/书架；窄屏直接离开规则页未回列表；与 `XY-IMPL-020 §10`「Esc 在规则/书源编辑右栏取消编辑」相反；`vs09_prescreen_after_cancel.png` 确认取消落回设置与维护页。
  - **GAP-028（D/UI，P2，源码+旧构建辅助截图+原型对照）**：规则页与最新整合原型结构/文案偏离——原型「规则」+ `N 条规则 · 已启用 M`、单列表三分组+右侧开关、右栏规则类型/作用范围/匹配模式下拉+查找/替换多行文本+重置/保存；现状「规则中心」三分类页签+卡片三按钮、无分组合览/规则类型选择/重置、词典/字典术语混用、说明称立即保存而实际需显式保存且 TXT 规则仅新导入生效；`XY-IMPL-020` 仅记录三页签既有实现，`XY-PLAN-016 Phase 7` 未登记规则页对齐验收。
  - **GAP-029（D/UI，P2，源码+旧构建辅助截图确认）**：编辑器字段主要靠 placeholder 作标签，超时 `3000`、排序 `0` 预填值无可见标签（截图仅裸数字）、`匹配模式`占位词歧义、切换按钮无字段级标签，用户难以识别字段语义。
  - 观察：OBS-021（`RuleFeature` 失败不清旧 `message`，同页成功后再失败同时显示绿成功条+红错误条，探针 `save_empty_both_present=true`）、OBS-022（`timeout_ms` 校验存储但 `ReplaceRuleTextFilter` 未消费，字段当前不生效）、OBS-023（TXT 章节/卷名正则保存不静态校验，探针 `txt_bad_regex_saved=true`，导入时坏规则跳过）。
- C 边界：规则导入导出/调试器/高亮标签/规则订阅不在范围；`XY-DESIGN-004` 215 行 P0 不实现 UI 为历史阶段口径；规则执行/下游切片按实现记录与关联测试核对，不将下游完整度计入本片；规则中心三页签为既有实现，不豁免与最新原型差异。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs09-audit-a` 建 `task/vs09-audit-b`，仅新增 `remote-vs09-b*`；提示词见 `11_vs09_audit.md §7`；VS-05/06/07/08 host-b 复核仍待做）；旧构建辅助截图 `host-a/vs09_prescreen_*` 已注明非正式复核，当前基线正式 UI 截图交 host-b。

## 3.9 VS-10 替换净化应用（阶段 2 第九片，主机 A 初检）

- 基线 `task/vs09-audit-a @ c73b24c`，工作分支 `task/vs10-audit-a`，详表 `12_vs10_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-011` 替换净化执行链路（`ChapterTextFilterPort`/`LoadChapter`/`ReplaceRuleTextFilter`/装配）+ `XY-ENG-001 §7.3` + `XY-SPEC-006 replace_rules` + 最新整合原型阅读选项「替换净化」段落；TXT 目录规则归 VS-13、词典规则归 VS-21，不重复判归属。
- 主机 A 结果：`i_rule_application` 4/0；`h_rules` 3/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs10_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`。关键文件行数：`chapter_text_filter_port.rs=19`、`load_chapter.rs=197`、`replace_filter.rs=108`、`rule_repository.rs=86`、`rule_store.rs=335`、`features/reader/feature.rs=708`、`ReaderPage.slint=1489`、`bindings/reader.rs=2170`、`assemble.rs=257`。
- 五层链路：`ReaderPage.slint` 阅读菜单 + `bindings/reader.rs` `on_refresh_current_chapter` → `ReaderFeature`/`begin_retry_current` → `LoadChapter::execute`（`assemble.rs:115` `with_text_filter`，`bootstrap.rs:246-247/293` 生产注入、`test_support/bootstrap.rs:386-387/433` 同路）→ `ChapterTextFilterPort` → `ReplaceRuleTextFilter`（`RuleStore::list_rules(Replace)` 排序与执行）→ `DefaultRuleRepository::save_replace_rule` 保存校验（`validate_replace_patterns`）→ 原始 `ChapterContentPort` 缓存与 `ChapterLayoutPort` 排版；过滤只改变内存展示副本，不写回缓存。
- 初检结论：字面量/正则/`$1` 捕获/空替换删除、标题与正文范围、包含/排除作用域（首次打开）、坏正则运行期跳过、缓存原文、清缓存/备份与规则变更后重开重算主链路静态/轻量通过；**暂不判 A**；新增缺口：
  - **GAP-030（D+B，P2，探针确认）**：首次打开成功后将过滤后标题写回 `ReaderFeature.chapter`；点「刷新」或 `retry_current` 时 `begin_retry_current` 复用已过滤章节对象，`ReplaceRuleTextFilter::scope_matches(rule, &chapter.title)` 按过滤后标题重判作用域，导致规则失效/漂移（探针 `first_open text="Z"` → `retry_current text="X"`，标题均 `第1章 保留`）；违背 `XY-IMPL-011 §3`「按章节标题判断」。
  - **GAP-031（D+B，P2，探针确认）**：替换规则 SQL 次级排序 `updated_at DESC`，默认/新建 `sort_order=0`，启停（`set_rule_enabled` 更新 `updated_at`）与编辑保存会改变生效次序；探针同 `sort_order=0` 两条链式规则初始 `乙丙`，仅停用再启用「甲变乙」后两条仍启用但变为 `丙丙`（`order_before names=["乙变丙","甲变乙"]` → `order_after names=["甲变乙","乙变丙"]`）。
  - **GAP-032（B+D，P2，探针确认）**：保存校验拦新写入空 pattern，但 schema 无 CHECK、历史/外部/备份数据可带空 pattern；运行期字面量 `str::replace("", repl)` 与空正则 `Regex::new("")` 在每个字符边界插入替换串（`"甲乙"`→`"X甲X乙X"` 5 chars；空正则/空字面量 `"YXYAYXYBYXY"`），正文膨胀无跳过/告警（旧审计 10-2 复核确认）。
  - **GAP-033（D+E，P2，静态确认）**：`ReplaceRuleTextFilter::filter_chapter` 对 `RuleStore::list_rules` 失败 `let Ok(...) else { return 未过滤 }` 静默降级，无日志/无状态/无错误通道（端口返回非 Result），违反 `XY-ENG-001 §7.3`「禁止吞异常」与异常翻译要求（旧审计 10-1 复核确认）。
  - **GAP-034（D/UI，P2，源码+最新整合原型确认）**：最新整合原型「阅读选项」含「替换净化」行（`ui-prototype-paper-ink-integrated-v1.html:6180`）及 `purifyReaderChapter()` toast（`:6211-6214`）；当前 `ReaderPage.slint:909-915` 阅读菜单 6 项无「替换净化」，无 `ReaderUi` 回调/后端手动重净用例；规则修改后已加载章节不自动重净，且「刷新」触发 GAP-030。
  - 观察：OBS-025（进度保存过滤后偏移，停用规则重开 `offset=4` 从 `B` 落到原文 `A`，记录已声明过滤后 clamp，仅产品确认）；OBS-026（每章每条规则重复编译正则无缓存，旧审计 10-3）；OBS-022（`timeout_ms` 未消费）沿用 VS-09 登记不重复编号。
- C 边界：仅阅读章节标题/正文，不含书源搜索/发现字段与订阅；TXT 目录规则→VS-13、词典规则→VS-21；Legado 导入导出/调试器/高亮/订阅不在本片；原型阅读选项的分享/全屏/书内搜索等其它项不归本片；`XY-IMPL-011` 旧路径 `apps/reader-slice` 属历史写法，不记缺陷。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs10-audit-a` 建 `task/vs10-audit-b`，仅新增 `remote-vs10-b*`；提示词见 `12_vs10_audit.md §7`；VS-05～VS-09 host-b 复核仍待做）；主机 A 未构建当前基线桌面真实 UI，当前真实 UI 截图交 host-b。

## 3.10 VS-11 换源（阶段 2 第十片，主机 A 初检）

- 基线 `task/vs10-audit-a @ 5009d83`，工作分支 `task/vs11-audit-a`，详表 `13_vs11_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-012` 换源事务/候选搜索/进度书签重定位 + `XY-IMPL-044` 阅读页换源完整弹层（顶部菜单、8 项换源选项、分组筛选、520ms 逐条校验、初始 3 条）+ `XY-DESIGN-006 §4.1–§4.9` + 最新整合原型换源段落；书源管理本身归 VS-03 不重复判。
- 主机 A 结果：`j_book_switch` 2/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs11_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`。关键文件行数：`switch_book_source.rs=132`、`find_book_source_candidates.rs=62`、`content_relocation.rs=57`、`features/book_switch/feature.rs=168`、`bindings/book_switch.rs=907`、`app_state.rs=172`、`book_store.rs=365`、`ReaderPage.slint=1489`、`j_book_switch.rs=152`。
- 五层链路：`ReaderPage.slint` 换源弹层 → `bindings/book_switch.rs`（选项/菜单位掩码、520ms 校验定时器、`prepare_switch` + `task.run()` 异步切换）→ `BookSwitchFeature` → `SwitchBookSource::execute(book_id, detail_key, now_ms)` / `FindBookSourceCandidates::execute` → `BookStore::replace_book_with_chapters`（事务写书/目录/进度/书签）→ `content_relocation`（标题精确匹配/旧 index clamp）；模型 `Book` 与 schema 无自定义封面/标签/备注/每书设置字段。
- 初检结论：主换源事务/进度保留/书签重定位/非法目标回滚静态与轻量测试通过；**暂不判 A**；新增缺口：
  - **GAP-035（D/UI，P2，源码+原型确认）**：换源选项 8 项（默认 95）仅存 `AppState.book_switch_options`，`on_confirm_switch_options` 只 `options & 0xFF` 写回并 toast「换源选项已保存 · 已启用 N 项」，无 Host/Core/日志；`SwitchBookSource` 不接收 options；实际固定覆盖源简介/封面/作者、无自定义封面/标签/备注/每书设置/删除已下载章节后端路径；文档 §4.9 已登记会话级边界。
  - **GAP-036（D/UI+E，P2，源码确认）**：顶部 `⋮` 菜单 `CHECK_AUTHOR`/`LOAD_DETAIL` 从未被读取（`on_toggle_switch_menu_option` 仅翻转掩码），候选始终全量 `load_book_detail`+`fetch_chapters`；`LOAD_CATALOG` 仅显示已取章数、`SHOW_MORE` 仅显隐附加行；菜单/选项切换均不写阅读日志（仅换源成功 `:846` 写日志），违背 `XY-DESIGN-006 §4.3`。
  - **GAP-037（D，P2，源码确认）**：逐条校验/进度/暂停为 `bindings/book_switch.rs` 520ms 本地定时器，按初次 `chapter_count>0/==0` 标可用/失败，不调用任何后端重新校验/作者校验，无真实失败原因；`XY-IMPL-044` 已登记轻量边界但 UI 呈现为真实校验。
  - **GAP-038（D+E，P2，探针确认）**：同源 `same_err_display="invalid input: 目标书源与当前书源相同"`、缺失 `missing_err_display="book not found: missing-source"`；Feature/Binder 用 `error.user_message()`/`{error}` 未走 `safe_error_text`，直出英文前缀与 detail_key；`ReadingError::user_message` 除 `SourceFailed` 外返回 Display 全文。
  - **GAP-039（B+D，P2，探针确认）**：`replace_book_with_chapters` 不清理 `content_cache_entries`，缓存表无外键；探针换源前缓存 1 条，换源成功 `old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true`；「删除已下载章节」选项无后端执行。
  - 观察：OBS-027（`FindBookSourceCandidates` 详情失败 `continue` 静默丢弃候选、目录失败 `unwrap_or(0)` 无原因）、OBS-028（切换失败 `snapshot_message="正在切换书源…"` 与 `snapshot_error` 并存，投影到 UI 状态条/错误条）。
- C 边界：`XY-IMPL-012` 旧路径 `apps/reader-slice` 属历史写法不记缺陷；单源 `⋮` 置顶/禁用/详情为占位、不显示最新章节/匹配章节/字数/失败原因、分组筛选会话级本地筛选均在 `XY-IMPL-044`/`XY-DESIGN-006 §4.9` 登记；暂停项与 GAP-012 未动。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs11-audit-a` 建 `task/vs11-audit-b`，仅新增 `remote-vs11-b*`；提示词见 `13_vs11_audit.md §7`；VS-05～VS-10 host-b 复核仍待做）；主机 A 未构建当前基线桌面真实 UI，当前真实 UI 截图交 host-b。

## 3.11 VS-12 书架管理（阶段 2 第十二片，主机 A 初检）

- 基线 `task/vs11-audit-a @ 34d93f0`，工作分支 `task/vs12-audit-a`，详表 `14_vs12_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-013` 书架管理（置顶/取消、删除两步确认/级联、统一排序、操作反馈）+ 当前书架页叠加的 `XY-IMPL-022` VS-17 分组/编辑态/拖拽/信息/书架换源增量 + `XY-IMPL-046` Phase 2 书架卡片视觉；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型。
- 主机 A 结果：`k_bookshelf_management` 2/0；`p_bookshelf_groups` 5/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs12_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`。关键文件行数：`BookshelfPage.slint=703`、`bindings/bookshelf.rs=1129`、`features/bookshelf/feature.rs=520`、`book_store.rs=365`、`book_group_store.rs=444`、`k_bookshelf_management.rs=137`、`p_bookshelf_groups.rs=471`。
- 五层链路：`BookshelfPage.slint`（`ShelfBookCard`/分组 Tabs/搜索/更多/选择/拖拽/遮罩/信息与换源）→ `ShelfUi`（35 属性/33 回调）→ `bindings/bookshelf.rs`（刷新 `shelf_items_with_query`/`shelf_ids/shelf_pinned`、二次确认、回调）→ `BookshelfFeature` → UseCase（`LoadBookshelf`/`SetBookPinned`/`DeleteShelfBook`/`ReorderShelfBooks`/`BatchDeleteBooks`/分组 CRUD/信息加载）→ `BookStore`/`BookGroupStore`（SQLite 单事务与 FK 级联；`content_cache_entries` 无外键）。
- 初检结论：书架排序/置顶/取消/删除级联/分组/选择/拖拽边界/信息/书架换源主链路静态与轻量测试通过；**暂不判 A**；新增缺口：
  - **GAP-040（D+UI+E，P2，探针确认）**：最新原型「移出书架不会删除本地文件或阅读进度缓存」，当前 `DELETE FROM books` 经 FK 清目录/进度/书签/分组成员/`local_book_files` 关系（实际文件未删），Binder 提示清理进度书签；探针删除前 `cache_count=2`、删除后仍 2 条挂旧 `book_id/chapter_id` 且 blob 存在（`content_cache_entries` 无 FK 孤儿），同时 `progress_exists=false bookmarks=0 chapters=0`；`XY-DESIGN-004 §1.2`/`XY-IMPL-013` 与最新原型口径冲突，修复前需产品确认“移出保留进度”还是“硬删+清缓存”。
  - **GAP-041（D+UI，P2，源码确认）**：搜索行 `visible: (root.search-open || root.query != "")`，点击「收起」只设 `search-open=false`，query 非空时行仍显示且过滤未解除，按钮无响应；无清空关键词按钮，导航返回后 `shelf-query` 持久化同样展开。
  - **GAP-042（D+UI，P2，探针+源码确认）**：整卡 `DragArea.can-drag`/`DropArea` 用全局 `root.can-drag` 未排除 `book.pinned`，只要有普通书置顶卡仍可拖拽、也可作落点；Feature 拒绝 `invalid input: 置顶书籍不可拖拽跨区排序`/`invalid input: 拖拽目标不可为置顶书籍`，Binder 原样拼 `排序未生效：{error}`；`p_bookshelf_groups` 5/0 未覆盖 UI 禁用。
  - **GAP-043（D+E，P2，探针确认）**：书架相关错误未走 `safe_error_text`，探针 `missing_pin` 原文 `book not found: missing-vs12`（`clean_error_text` 剥前缀后仍显示内部 ID）、空 ID `invalid input: 书籍 ID 不能为空`、拖拽 `invalid input:`；`on_open_book`/`on_back_to_shelf` 等直接 `{error}`；`safe_error_text` 仅探索页在用；与 GAP-019/024/026/038 同族。
  - **GAP-044（D+UI，P2，源码静态）**：删除二次确认 `Rectangle` 遮罩只有按钮自身可点，覆盖层文字/空白无 `TouchArea` 拦截，点击可能穿透到下层 `DragArea/TouchArea` 触发打开书籍或拖拽，确认态仍保留；需主机 B 真实 UI 复现，并顺带核对移动/信息/换源遮罩。
  - **GAP-045（D+UI，P2，源码+原型确认）**：空态仅按 `query == ""` 判，空自定义/默认分组也显示「书架还没有书/从发现添加书籍…/去发现」，最新原型分组空态应为「这个分组还没有书/切换分组…/添加分组」。
  - 观察：OBS-029（最新原型菜单为列表视图/排序/分组管理/书架管理/导入导出/添加本地书籍 + 管理弹层，当前为分组管理/书架管理选择模式/导入-URL/书源管理/规则中心；布局排序归 `XY-IMPL-022 §7` P2，导入导出/本地书归 VS-15/VS-13，不判 D，需确认后续原型口径）、OBS-030（置顶卡作者行+subtitle+封面徽标重复“已置顶”；`XY-IMPL-022` 称卡片信息按钮已因 Phase 2 移除，文档滞后）。
- C 边界：`XY-IMPL-013` 旧路径/旧测试数为历史写法不记缺陷；`XY-IMPL-046` 明确卡片不新增阅读进度/状态/最新章字段不判 D；M2 布局/未读角标/私密书架/系列/下载/同步范围外；VS-17 分组/编辑态/拖拽/信息/书架换源归 VS-17（GAP-042/044 跨切片随 VS-17 批次收口）；VS-11 GAP-035～039 不在本片重复编号；暂停项与 GAP-012 未动。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs12-audit-a` 建 `task/vs12-audit-b`，仅新增 `remote-vs12-b*`；提示词见 `14_vs12_audit.md §7`；VS-05～VS-11 host-b 复核仍待做）；主机 A 未构建当前基线桌面真实 UI，当前真实 UI 截图交 host-b。

## 3.12 VS-13 本地导入与添加 URL（阶段 2 第十三片，主机 A 初检）

- 基线 `task/vs12-audit-a @ 8305bac`，工作分支 `task/vs13-audit-a`，详表 `15_vs13_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-014` 本地 TXT 导入（路径/编码/规则/回退/重导重定位/删书保文件/备份映射）与添加 URL（`scheme://` 校验、发现源解析目录、加书架幂等更新目录），叠加 TXT 卷规则 `is_volume` 消费与最新整合原型“添加本地书籍”模态/分组/反馈对照；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`。
- 主机 A 结果：`l_local_import` 6/0；`xy-reader-local --lib` 0/0（无单测目标）；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs13_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11` 0/0；schema `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`。
- 五层链路：`LocalTxtParserPort`/`LocalBookStore`/`BookDiscoveryPort`/`BookRepository::replace_book_with_chapters` → `ImportLocalTxtBook`/`AddBookByUrl`/`AddBookToShelf` → `LocalTxtParser`/`LocalTxtFileSource` + `book_store` 事务 → `ReaderSliceHost.import()`/`CompositeDiscovery` → `bindings/import_book.rs` → `ImportPage.slint`/`BookshelfPage.slint` 菜单；主链路静态与轻量测试通过，详见 `15_vs13_audit.md §2`。
- 初检结论：**暂不判 A**；新增缺口：
  - **GAP-046（D+E，P1，源码确认）**：`bindings/import_book.rs:43-79` 在 UI 回调直接同步执行 `import_txt`/`add_by_url`，未走 `AsyncTasks`；真实书源 URL 解析含网络抓取，本导入按规则多次 `std::fs::read`+整本解码，逐章读取又整本解码，违反 `XY-ARCH-008 §5.2`，无 loading/按钮禁用/取消；修复方向为后台任务+回 UI 线程+防重/过期取消。
  - **GAP-047（D+E，P2，探针确认）**：Feature 用 `error.user_message()`，探针 `invalid input: TXT 文件路径不能为空`/`invalid input: 仅支持导入 .txt 文件`/`invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)`/`invalid input: URL 格式无效，应包含 scheme://`/`chapter content unavailable: 当前内置示例源未收录该 URL：fixture://nope…`，`ImportPage` 直显；与 GAP-019/024/026/038/043 同族，建议统一 `safe_error_text`。
  - **GAP-048（D+UI，P2，探针确认）**：成功分支写 `message`，失败分支只写 `last_error` 不清旧 `message`；探针成功导入后空路径失败，snapshot 同时 `message=Some("已导入《残留提示》…")` 与 `error=Some(...)`，页面成功/错误两条并存。
  - **GAP-049（D+B，P2，探针确认）**：`AddBookToShelf` 对已存在 URL 书 `replace_book_with_chapters(..., None, &[], None, now_ms)`；`insert_chapters_tx` 删旧章→新 UUID 重插，旧进度/书签 `chapter_id` 被 FK `ON DELETE SET NULL` 置空。探针重导 `created=false`、`old_ch1≠new_ch1`、`read_progress.chapter_id=None`、`bookmark.chapter_id=None`（URL/index/title 仍在）；本地 TXT 重导已有重定位逻辑，URL 路径缺；应按 URL/标题/序号重定位并补测试。
  - **GAP-050（D+B+UI，P2，探针确认）**：卷规则 `is_volume=true` 卷条计入 `chapters`/`total_chapter_count`/导入提示，但阅读目录/前后章未过滤；探针导入 1 卷 2 章得 `3 章·total=3`，`open_at(0)` 返回 `Ready title=第一卷 风起 text_len=0 can_next_chapter=true`（空白页）；`LoadShelfBookInfo` 过滤卷后算 2 章，计数/提示不一致；修复需定卷语义并统一计数/目录禁用/跳过与测试。
  - **GAP-051（D+B，P2，探针确认）**：幂等键 `local-txt://{raw path}` 未规范化；探针同文件以绝对路径与 `sub/../...txt` 各导一次 `first_created=true second_created=true same_book=false`、书架 3→5，生成两本重复书；建议 canonicalize 后去重并补路径变体测试。
  - **GAP-052（D+UI+E，P2，源码+原型确认）**：最新原型书架菜单「导入导出/添加本地书籍」→模态（TXT/EPUB 多选、不上传云端、关闭+toast），当前「导入 / URL」→独立 `ImportPage` 两固定卡片+页内反馈且无模态/选择器；`XY-ARCH-008` 旧“Import 临时独立页”与最新原型口径冲突；原生选择器/EPUB/多选为 C 边界，但命名/形态/反馈需先定口径并同步设计/架构文档。
  - **GAP-053（D+B+UI，P2，源码+原型确认）**：最新原型本地书归现有分组（优先「文学」否则第一组/未分组），当前 `ImportLocalTxtBook` 不写 `book_group_members` 落默认组且无关闭+toast 反馈；需产品确认归组规则后单事务归组、重导不覆盖手动分组并补测试。
  - 观察：OBS-031（大文件整本解码/逐规则重复读盘/逐章重读，坏正则 `Err(_) => continue` 无日志诊断，部分已登记增强边界）、OBS-032（`XY-IMPL-014` 旧路径与“resolve_book_url 仅内置示例”描述滞后于当前 `xy-reader-app`/`xy-reader-local` 与 native 真源能力）。
- C 边界：`XY-IMPL-014` 旧路径/旧测试数为历史写法不记缺陷；系统原生文件选择器/EPUB/多选/拖放/流式大文件索引为平台/范围/后续增强边界不判 D；删除本地书保留源文件满足记录，移出/硬删进度缓存冲突归 VS-12 GAP-040；TXT 规则管理页归 VS-09、替换净化归 VS-10；外网真源/Android/桌面真实 UI 未执行。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs13-audit-a` 建 `task/vs13-audit-b`，仅新增 `remote-vs13-b*`；提示词见 `15_vs13_audit.md §7`；VS-05～VS-12 host-b 复核仍待做）；主机 A 未构建当前桌面真实 UI。

## 3.13 VS-15 导出与诊断（阶段 2 第十四片/跳过 VS-14，主机 A 初检）

- 基线 `task/vs13-audit-a @ 91ad38d`，工作分支 `task/vs15-audit-a`，详表 `16_vs15_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。VS-14 首页补全已随 VS-07 综合初检完成，顺序跳过。
- 范围：`XY-IMPL-016` 应用诊断报告导出（应用版本/schema/各域计数/最近备份摘要；写入 `<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`；不含正文/规则/书签备注/凭证；完整书架导出/导入、WebDAV、日志中心按 P2 边界不扩）；遵守 `XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-007/008 §5.2/009/011 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/007`、`XY-ENG-001 §7.3` 与最新整合原型「我的/账户菜单→诊断模态」（约 2488/3391/3442-3449）。
- 主机 A 结果：`n_export_diagnostics` 3/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs15_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11` 0/0；schema `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`，`CREATE TABLE` 共 22 张表。
- 五层链路：`DiagnosticsPort`/`DiagnosticSnapshot` → `ExportDiagnosticReport`（组合 `BackupPort::latest_backup`，失败注明不阻断）→ `DiagnosticService`（DB 11 项 `COUNT(*)`+schema max，校验文件名后写独立目录）→ `MaintenanceFeature::export_diagnostics`（成功消息/失败 last_error）→ `bindings/maintenance.rs on_export_diagnostics` 同步调用 → `MaintenancePage.slint` 诊断卡（说明/消息行/导出诊断按钮）+顶部错误横幅；主链路静态与轻量测试通过，详见 `16_vs15_audit.md §2`。
- 初检结论：**暂不判 A**；新增缺口：
  - **GAP-054（D+E，P2，源码+探针确认）**：`XY-ARCH-011 §5.2` 要求报告含应用版本、schema、各业务表计数、最近备份摘要、平台能力矩阵摘要、最近错误摘要；当前 `DiagnosticSnapshot` 仅 11 个计数字段、无平台能力/最近错误段，schema v11 的 22 张表漏统计 11 张（`app_settings`、`book_groups`、`book_group_members`、`book_series`、`read_progress`、`reading_daily_stats`、`reading_book_totals`、`book_source_groups`、`book_source_group_members`、`content_cache_entries`、`cache_entries`）；探针建分组「诊断分组」后报告无分组/书系/统计/进度行；`XY-IMPL-016 §3`“新增表须同步更新统计”已漂移。
  - **GAP-055（D+E，P2，源码+探针确认）**：`bindings/maintenance.rs:328-346` 在 Slint 回调同步执行 `export_diagnostics`：DB 锁内 `MAX(version)`+11 次 `COUNT(*)`、`latest_backup()` 扫描并逐份解析全部 `backup-*.json`、`create_dir_all`+`fs::write`；无 `AsyncTasks`/busy/禁用/请求代号，违反 `XY-ARCH-008 §5.2`，与 GAP-046 同族；探针同毫秒两次导出返回同一路径（`same_ms_paths_equal=true`）可能静默覆盖。
  - **GAP-056（D+UI，P2，探针确认）**：`MaintenanceFeature::export_diagnostics` 失败分支只设 `last_error` 不清 `diagnostics_message`；探针先成功导出 `20002` 再目录占用失败 `20003`：`snapshot.error=storage error: 创建诊断目录失败：File exists (os error 17)` 与旧 `diagnostics_message=诊断报告已导出：/tmp/…/xingyue-diagnostic-20002.txt` 并存，UI 顶部错误横幅+诊断卡旧成功同屏。
  - 观察 **OBS-033（P3/E+隐私/健壮性）**：损坏备份时报告行直出 `读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`（内部 backup id/英文前缀/JSON 细节）；`write_report` 直接 `fs::write` 非临时+原子 rename；`XY-IMPL-016` 仍写 schema 9、旧路径 `crates/xy-reader-host/tests/n_export_diagnostics.rs`、旧壳 `apps/reader-slice` 与旧 61 项数字。
- C 边界：完整书架导出/导入、WebDAV、日志中心/日志级别为 P2 不扩；最新原型诊断模态 vs 当前维护页诊断卡的承载差异已由 VS-06 §1.4 登记，相关 GAP-016/017、OBS-012/013/014 不重复编号；真实桌面 UI 宽窄屏/点击/OBS-013 高度待 host-b；Android/真实外网/托管 CI 未执行；`OBS-003/OBS-004②/GAP-004` 暂停未动，`GAP-012` 仍移交 VS-16。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs15-audit-a` 建 `task/vs15-audit-b`，仅新增 `remote-vs15-b*`；提示词见 `16_vs15_audit.md §7`；VS-05～VS-13 host-b 复核仍待做）。

## 4. 本轮不覆盖 / 待后续阶段

- VS-09：主机 A 初检完成，GAP-025～029 + OBS-021～023 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.8、`11_vs09_audit.md`）。
- VS-10：主机 A 初检完成，GAP-030～034 + OBS-025～026 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.9、`12_vs10_audit.md`）。
- VS-11：主机 A 初检完成，GAP-035～039 + OBS-027～028 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.10、`13_vs11_audit.md`）。
- VS-12：主机 A 初检完成，GAP-040～045 + OBS-029～030 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.11、`14_vs12_audit.md`）。
- VS-13：主机 A 初检完成，GAP-046（P1）～053 + OBS-031～032 待主机 B 复核与用户确认修复口径，暂不判 A（见 §3.12、`15_vs13_audit.md`）。
- VS-15：主机 A 初检完成，GAP-054～056 + OBS-033 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.13、`16_vs15_audit.md`）。

- VS-05：主机 A 初检完成，GAP-013/014/015 + OBS-009～011 待主机 B 复核与用户确认优先级，暂不判 A（见 §3.3、`07_vs05_audit.md`）。
- VS-06：主机 A 初检完成（另一台主机暂不可用），GAP-016/017 + OBS-012～014 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.4、`08_vs06_audit.md`）。
- VS-07：主机 A 初检完成（VS-14/VS-20/Phase 1 首页随此综合核对），接替 `task/vs07-audit-b @ a60c237` 轻量自动化全绿（4/0、3/0、7/0、app lib 30/0、xy-doctor 7/0、fmt/两门禁 0/0、schema v11）；桌面壳编译（RSS 3.35 GiB/19 分钟）与真实 UI 0 张截图内存受限待大内存集中补证；GAP-018/019/020/021 + OBS-015～018 仍存在，暂不判 A（见 §3.5、`09_vs07_audit.md §8`、`remote-vs07-b.md`）。
- VS-08：主机 A 初检完成，GAP-022/023/024 + OBS-019/020 待主机 B 复核与用户确认修复批次，暂不判 A（见 §3.6、`10_vs08_audit.md`）。
- VS-14～VS-21：阶段 2 按同口径逐片排查（每片先核对实现记录验收点，再叠加 UI 改造增量：新页面/新浮层/新回调是否落到既有或新增后端）。
- VS-04：已完成并判 A（`XY-IMPL-060`），GAP-012 移交 VS-16，OBS-005/006/007 不纳入。
- VS-03：初检与修复复核均已完成（见 §3.1）；GAP-005/006/007 已由 `XY-IMPL-059` 修复关闭，VS-03 最终判 A；GAP-004/OBS-003/004② 经用户确认三项一起暂停（保留登记）；下一片 VS-04 找书加书架待排查。
- UI 其它页面/浮层（发现、订阅、书源管理、换源、目录/书签、三点菜单、搜索/缓存/日志、词典、设置/外观/备份/诊断等）：阶段 3 专项矩阵。
- Android / 真实外网源 / fixture 200 源 / 私有语料：另一台主机按条件执行或如实登记受限。

## 5. 状态同步补充（2026-12-27 GAP-005～007 修复）

- 实施/复核证据：`docs/test/evidence/vs03-gap-fix-20261227/`（`host-a/`、`remote-b.md`、25 张截图）；实施记录 `docs/engineering/XY-IMPL-059_VS03书源缺口GAP-005至007修复实施记录_v1.0.md`。
- 分支合并：主机 A `task/vs03-gap-fix-a` @ `9f9ad46`（含 `f08b3bd`、`a7c481e`）；主机 B `task/vs03-gap-fix-b` @ `d35cab4`；独立干净集成工作树合并 `5278e42`，推送 `main`。
- VS-03 当前状态：**A（GAP-005/006/007 修复关闭）**；VS-04 初检+主机 B 复核完成，GAP-012 已按用户决定移交 VS-16，GAP-008/009/010/011 + OBS-008 方案 `XY-PLAN-019` 已整理待确认启动（暂不判 A）；其余 VS-05～VS-21 与 UI 其余模块状态不变（待排查）。

## 6. 状态同步补充（2026-12-27 VS-04 修复方案落库）

- 方案：`docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md`（仅规划，状态：待确认启动；未改业务代码/UI/schema/依赖）。
- 用户决定：GAP-012 移交 VS-16；GAP-008（P1）、GAP-009/010/011（P2）与 OBS-008 纳入 `XY-PLAN-019`，含修复设计、规范/原型约束、主机 A/B 分工、资源估算、真实 UI 验收最小集与可直接转发提示词。
- VS-04 当前状态：**初检 + 主机 B 复核完成；修复方案已整理待确认启动；暂不判 A**。GAP-012 标记移交 VS-16；OBS-005 随 GAP-004 暂停；OBS-006/OBS-007 默认不纳入；未修改现有业务代码/UI/测试。

## 7. 状态同步补充（2026-12-27 VS-04 实施/复核与 N1～N3）

- VS-04 当前状态：**GAP-008～011 + OBS-008 已实现并经主机 B 复核生效；N1（P2 搜索错误态布局回归）、N3（P3 空白关键词输入框未清空）、N2（P3 宽屏发现空源态提示后 chips 下坠）由主机 B 复核新增，用户确认一起修，方案 `XY-PLAN-020`（已确认启动·主机 A 实施中，主机 B 复核待执行）；GAP-012 移交 VS-16；VS-04 暂不判 A**。
- 主机 A `task/vs04-gap-fix-a @ b269e10` 轻量验证：`vs04_gap_fixes` 3/0、app lib 30/0、回归 1/0、6/0、2/0、fmt/两门禁 0/0、桌面 `cargo check --tests` exit 0；主机 B `task/vs04-gap-fix-b @ bf26521` 复核：桌面壳 34 passed/2 ignored、根 412 passed/1 failed 既有 root 权限项 `nobody` 同二进制 7/7 有效 413/0、app lib 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0、真实 UI 37 张截图，GAP-008～011/OBS-008 行为修复真实生效，新增 N1/N3/N2；详见 `06_vs04_audit.md §9`、`remote-b.md`、`XY-PLAN-019`/`XY-PLAN-020`。
- VS-03 状态不变（A，GAP-005～007 关闭）；OBS-003/OBS-004②/GAP-004 保持暂停；其余 VS-05～VS-21 待排查。

## 8. 状态同步补充（2026-12-27 VS-04 修复关闭并判 A）

- **VS-04 当前状态：A（GAP-008/009/010/011 + OBS-008 + 主机 B 复核新增 N1/N2/N3 全部修复关闭，`XY-IMPL-060`）**；`GAP-012` 按用户决定移交 VS-16；OBS-005/006/007 未纳入；OBS-003/OBS-004②/GAP-004 保持暂停；下一片按 `XY-PLAN-017` 推进 **VS-05**（待排查）。
- 主机 A `task/vs04-gap-fix-a @ 94c810f`（GAP 修复 `b269e10`、N1～N3 方案 `f72a336`、N1～N3 修复 `94c810f`）轻量验证通过；主机 B 首轮 `task/vs04-gap-fix-b @ bf26521`（37 张截图，GAP 行为修复生效并发现 N1～N3）、二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图，N1～N3 通过、GAP 快速回归通过）自动化全绿：桌面壳 34 passed/0 failed/2 ignored、根 418 passed/1 failed（既有 root 权限项 `nobody` 同二进制 7/0 有效 419/0，不宣称 root 全绿）、`vs04_gap_fixes` 3/0、app lib 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0；独立干净集成工作树合并并推送 `main`（`b4d840a`、`f6de6f0` + 文档收口提交）；证据 `docs/test/evidence/vs04-gap-fix-20261227/` 与 `XY-IMPL-060`。
- VS-03 保持 A（GAP-005～007 关闭）；阶段 0/1/2 其余记录不变。

## 9. 状态同步补充（2026-12-27 VS-05 主机 A 初检 + VS-06 主机 A 初检）

- **VS-05 订阅阅读**：主机 A `task/vs05-audit-a @ 5fa9943`（基于 `main 2091113`）完成初检并推送，新增 GAP-013（P1，文章标记已读无效/单页不可达且虚假成功）、GAP-014（D/E-P2，订阅错误文案直出英文/URL 并持久化）、GAP-015（D/UI-P2，添加成功弹窗/选中/筛选偏离原型，待 host-b 确认）与 OBS-009～011；主机 B 复核提示词见 `07_vs05_audit.md §7`，另一台主机暂不可用，待恢复后执行 `task/vs05-audit-b`。VS-05 暂不判 A。
- **VS-06 基础维护**：主机 A `task/vs06-audit-a`（基于 `5fa9943`，因主机 B 暂不可用继续下一片）完成静态/轻量初检；证据 `host-a/vs06_{probe,e_basic_maintenance,q_cache_maintenance,r_appearance,n_export_diagnostics,app_lib,format_and_gates}.txt`，详表 `08_vs06_audit.md`。
  - 核心链路：缓存只清 `content_cache_entries`+Blob 不碰用户数据/二次确认；备份 manifest/版本/schema/18 数据集排除缓存与正文、单事务恢复、拒绝未知/排除列与 FK 失败、重建汇总、恢复后清章节缓存失败降级；诊断只含计数/版本/最近备份无正文；外观持久化与阅读设置隔离；功能入口转真实页；`MaintenanceUi` 18 属性/15 回调均绑定；均静态/轻量通过。
  - 新增 **GAP-016（D/E-P2）**：维护页错误文案直出 `invalid input:`/`chapter content unavailable:`/`storage error:`、OS 错误、缓存 `key=` 与本地绝对路径，Binder 导出回调还用 `error.to_string()` 覆盖安全投影；**GAP-017（D/UI-P2）**：关闭维护页无条件 `cancel_restore()` 使重进备份区显示虚假「已取消恢复」，且瞬态提示跨进页残留。
  - 观察：OBS-012（诊断成功消息显示绝对路径易截断）、OBS-013（诊断卡 104px 与内容 preferred 高度偏紧，按钮贴底待 host-b 确认）、OBS-014（备份无清理、每次进页同步解析全部备份文件）。
  - 边界：P1/P2 完整书架导出/WebDAV/日志中心/多备份管理/备份文件选择、`cache_entries` 不统计清理、无配额/LRU/TTL、生产仅写章节缓存；`XY-IMPL-007/016/023/024` 旧路径/数据集清单/入口描述漂移归 GAP-004 暂停类，不新建缺口。
- **VS-04**：保持 A（GAP-008～011 + OBS-008 + N1～N3 关闭，GAP-012 移交 VS-16）。**VS-03** 保持 A。OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入。下一片待 VS-06 host-b 复核及用户确认后推进。

## 10. 状态同步补充（2026-12-27 VS-07 主机 A 初检）

- **VS-07 统计与首页续读**（含 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准）：主机 A `task/vs07-audit-a`（基于 `task/vs06-audit-a @ daed518`，因主机 B 暂不可用继续下一片）完成静态/轻量初检；证据 `host-a/vs07_{probe,f_home_statistics,m_home_completion,s_vs20_home_goal,app_lib,format_and_gates}.txt`，详表 `09_vs07_audit.md`。
  - 核心链路静态/测试通过：会话开始/结束与后台结束、同事务汇总、删除书保留历史不进最近、最近 3 本/记录 20 条、目标校验/持久化/清除/进度、本地日期与偏移重算、备份恢复重建、推荐源/刷新保旧/详情返回；`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0。
  - 新增 **GAP-018（D/UI-P2）**：阅读记录行按 record 下标误用 recent `home_book_ids`（错书/越界无响应），「全部记录」实际绑 recent[0] 而非 records[0]，维护页阅读记录入口进首页后「查看书架」回维护页；**GAP-019（D/E-P2）**：首页错误文案直出英文前缀/源失败内部 stage·message/令牌细节/书源失败 UUID；**GAP-020（D/E-P2）**：今日一句写死原型引文与《山河入卷》第二章，空白库仍展示，与 `XY-PLAN-016`/`XY-IMPL-052 §5` 冲突；**GAP-021（D/UI-P2）**：损坏 `reading.goal` 阻断本地聚合、部分失败 stale 被推荐成功清 false。
  - 观察：OBS-015（取消目标编辑残留校验错误）、OBS-016（本地日期汇总失败仅 stderr/标记读错被吞）、OBS-017（推荐空词/真实源/部分源失败边界）、OBS-018（记录时长/第 0 章/默认文案小口径）。
  - 边界：首页 P1 可隐藏、不含订阅会话、`word_count` 估算、按起始日归日、无运行中午夜/时区监听、书签区块/本周等指标不在 Phase 1 首页范围、独立记录页与真实推荐源后续接入。
- **VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；其余 VS-08～VS-21 待排查。
## 11. 状态同步补充（2026-12-27 VS-08 主机 A 初检）

- **VS-08 书签**：主机 A `task/vs08-audit-a`（基于 `task/vs07-audit-a @ 6d344e9`，因主机 B 暂不可用继续下一片）完成静态/轻量初检；证据 `host-a/vs08_{probe,g_bookmarks,related_integrations,app_lib,format_and_gates,summary,prescreen_notes}.txt` + 4 张旧构建辅助截图，详表 `10_vs08_audit.md`。
  - 核心链路静态/测试通过：三点菜单添加/移除幂等（`g_bookmarks` 3/0）、同锚点唯一、章节+字符偏移跳转、当前屏 `当前位置`/「移除书签」联动、按书按章/偏移排序、抽屉直删与独立页二次确认删除、重启持久化、删书 FK 级联、清缓存保留、备份往返、换源/重导入书签重定位（相关集成 `j2/k2/l6/p5/q3/t2` 全 0 failed）、`app lib` 30/0、探针 1/0。
  - 新增 **GAP-022（D/UI-P2）**：独立书签页固定「← 书架」实际 `routes.back()` 回设置与维护（维护页唯一入口/注释“返回回到维护页”与文案矛盾；启动恢复路径才回书架）；**GAP-023（D/UI-P2）**：独立页说明写“按书籍与阅读位置排序”，实际全局 `updated_at DESC` 最近更新排序（探针确认跨书交错，与 `XY-IMPL-009` 口径相反）；**GAP-024（D/E-P2）**：书签 Feature/Binder/阅读抽屉错误文案直出 `storage error:`/`chapter content unavailable:`/`content source error:`/UUID。
  - 观察：OBS-019（excerpt 模糊恢复未实现、Anchor 仅 clamp，与 `XY-SPEC-001 §3` 偏差）、OBS-020（独立页旧成功条在删除失败时可能残留）。
  - 边界：`偏移 N/按章节与偏移排序` 而非原型“第 N 屏/按章节与屏排序”已由 `XY-IMPL-020 §7.2` 登记为不伪造屏号的阶段性口径（C）；`book_marks`/笔记/备注编辑/搜索/同步范围外；首页书签区块属 VS-07 已登记后续数据切片；抽屉直删无确认符合设计规范。
- **VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-09～VS-21 待排查。

## 12. 状态同步补充（2026-12-27 VS-09 主机 A 初检）

- **VS-09 规则管理**：主机 A `task/vs09-audit-a`（基于 `task/vs08-audit-a @ 10a7d4f`，主机 B 仍不可用）完成静态/轻量初检；证据 `host-a/vs09_{probe,h_rules,related_integrations,app_lib,format_and_gates}.txt` + 4 张旧构建辅助截图，详表 `11_vs09_audit.md`。
  - 核心链路静态/测试通过：三分类 CRUD/排序/启停/删除、名称/模式/作用域/超时/TXT 章节或卷名/词典 URL 校验、词典名称唯一（新增路径）、清缓存保留、备份往返、规则不影响阅读（`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11）。
  - 新增 **GAP-025（B/D-P2）**：词典规则编辑重名时 UPDATE 未映射 SQLite UNIQUE，直出 `storage error: UNIQUE constraint failed: dict_rules.name`；**GAP-026（D/E-P2）**：规则错误文案直出英文前缀/正则多行解析/内部 ID/SQLite 细节，Binder 删除/启停覆盖安全投影；**GAP-027（D/UI-P2）**：规则编辑「取消」/Esc/Alt+Left 误关闭整个规则页而非退出编辑；**GAP-028（D/UI-P2）**：规则页结构/文案偏离最新整合原型（三页签+卡片按钮 vs 分组单列表+开关+右栏精简表单+规则类型/匹配模式下拉、缺重置、词典/字典术语混用）；**GAP-029（D/UI-P2）**：编辑字段仅 placeholder、超时/排序预填值无可见标签。
  - 观察：OBS-021（旧成功条与错误并存）、OBS-022（`timeout_ms` 存而不用）、OBS-023（TXT 章节/卷名坏正则可保存不校验）。
  - 边界：规则导入导出/调试器/高亮/订阅范围外；`XY-DESIGN-004` 215 行 P0 不实现 UI 为历史口径；规则执行下游归属 VS-10/13/21；三页签既有实现不豁免原型差异。
- **VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-10～VS-21 待排查。

## 13. 状态同步补充（2026-12-27 VS-10 主机 A 初检）

- **VS-10 替换净化应用**：主机 A `task/vs10-audit-a`（基于 `task/vs09-audit-a @ c73b24c`，主机 B 仍不可用）完成静态/轻量初检；证据 `host-a/vs10_{probe,i_rule_application,h_rules,app_lib,format_and_gates}.txt`，详表 `12_vs10_audit.md`。
  - 核心链路静态/测试通过：`ChapterTextFilterPort`+`LoadChapter` 过滤/排版链路、生产与测试装配同路、字面量/正则/`$1` 捕获/空替换删除/标题正文范围、包含排除作用域首次打开、坏正则跳过、缓存原文、规则变更重开重算、清缓存/备份（`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11）。
  - 新增 **GAP-030（D+B-P2）**：刷新/重试当前章复用已过滤章节对象，作用域按过滤后标题重判导致正文由 `Z` 退回 `X`；**GAP-031（D+B-P2）**：同 `sort_order` 启停/编辑改变 `updated_at`，同一启用集合输出从 `乙丙` 变 `丙丙`；**GAP-032（B+D-P2）**：历史/外部空 pattern 运行期无防护，字面量/空正则逐字符插入膨胀；**GAP-033（D+E-P2）**：`list_rules` 失败静默返回未净化正文，无日志/状态，违背 `XY-ENG-001 §7.3`；**GAP-034（D/UI-P2）**：最新整合原型阅读选项「替换净化」手动重净入口缺失，当前菜单 6 项无净化、规则修改已加载章节不自动重净。
  - 观察：OBS-025（过滤坐标续读漂移，记录已声明 clamp 待产品确认）、OBS-026（每章重复编译正则，旧审计 10-3）；OBS-022 沿用 VS-09。
  - 边界：仅作用阅读标题/正文，不含搜索发现/订阅；TXT→VS-13、词典→VS-21；原型其它阅读动作不归本片；历史 `apps/reader-slice` 路径不记缺陷。
- **VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-11～VS-21 待排查。


## 14. 状态同步补充（2026-12-27 VS-11 主机 A 初检）

- **VS-11 换源**：主机 A `task/vs11-audit-a`（基于 `task/vs10-audit-a @ 5009d83`，主机 B 仍不可用）完成静态/轻量初检；证据 `host-a/vs11_{probe,j_book_switch,app_lib,format_and_gates}.txt`，详表 `13_vs11_audit.md`。
  - 核心链路静态/测试通过：换源候选排除当前源、切换保 `book_id`/进度/书签、非法同源/缺失目标回滚、`j_book_switch` 2/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11。
  - 新增 **GAP-035（D/UI-P2）**：8 项换源选项仅 `AppState` 本地位掩码不传后端，确认只 toast 不落库不写日志，实际切换固定覆盖且缺自定义封面/标签/备注/每书设置/删除已下载章节；**GAP-036（D/UI+E-P2）**：顶部菜单校验作者/加载详情无实际行为、菜单与选项切换不写阅读日志；**GAP-037（D-P2）**：520ms 逐条校验仅本地按初始 `chapter_count` 枚举，无后端校验/原因；**GAP-038（D/E-P2）**：错误文案直出 `invalid input:`/`book not found:`/detail_key 未走 `safe_error_text`；**GAP-039（B/D-P2）**：换源后旧章节缓存成孤儿且「删除已下载章节」无后端。
  - 观察：OBS-027（详情失败候选静默丢弃、目录失败记 0 无原因）、OBS-028（切换失败旧「正在切换书源…」与错误并存）。
  - 边界：旧 `apps/reader-slice` 路径不记缺陷；单源 `⋮` 占位/候选无最新章节与失败原因/分组筛选会话级在记录中已登记；暂停项与 GAP-012 未动。
- **VS-10/VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-13～VS-21 待排查。

## 15. 状态同步补充（2026-12-27 VS-12 主机 A 初检）

- **VS-12 书架管理**：主机 A `task/vs12-audit-a`（基于 `task/vs11-audit-a @ 34d93f0`，主机 B 仍不可用）完成静态/轻量初检；证据 `host-a/vs12_{probe,tests,format_and_gates}.txt`，详表 `14_vs12_audit.md`。
  - 核心链路静态/测试通过：`k_bookshelf_management` 2/0（置顶/取消/持久化/缺失报错；删除级联/重复删除 false/空 ID 拒绝）、`p_bookshelf_groups` 5/0（分组校验排序重命名/批量移动删除/拖拽边界重启/书籍信息与书架换源）、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11。
  - 新增 **GAP-040（D+UI+E-P2）**：最新原型“移出书架不删除本地文件/进度缓存”与当前硬删级联进度书签冲突，且删除后 `content_cache_entries` 孤儿（探针 `cache_count=2` 删除后仍 2 条 + blob 存在）；**GAP-041（D+UI-P2）**：搜索关键词非空时「收起」仅设 `search-open=false` 无效果；**GAP-042（D+UI-P2）**：置顶卡仍可拖拽/作落点，触发 `invalid input:` 报错；**GAP-043（D+E-P2）**：缺失置顶/空 ID/拖拽/打开书籍/返回书架等错误直出英文前缀或内部 ID（探针 `book not found: missing-vs12`、`clean_error_text` 仍显示 `missing-vs12`）；**GAP-044（D+UI-P2）**：删除确认遮罩无指针拦截点击穿透；**GAP-045（D+UI-P2）**：空自定义分组仍显示书架全局空态文案。
  - 观察：OBS-029（原型菜单/管理弹层与当前选择模式差异，部分已在 `XY-IMPL-022 §7` 登记 P2/跨切片边界）、OBS-030（置顶标记重复 + 卡面按钮描述滞后）。
  - 边界：旧路径/旧测试数不记缺陷；`XY-IMPL-046` 卡片进度字段不伪造；M2 布局/导入导出/本地书等归 P2/VS-13/VS-15；暂停项与 GAP-012 未动。
- **VS-11/VS-10/VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-13～VS-21 待排查。


## 16. 状态同步补充（2026-12-27 VS-13 主机 A 初检）

- **VS-13 本地导入与添加 URL**：主机 A `task/vs13-audit-a`（基于 `task/vs12-audit-a @ 8305bac`，主机 B 仍不可用）完成静态/轻量初检；证据 `host-a/vs13_{probe,tests,format_and_gates}.txt`，详表 `15_vs13_audit.md`（含主机 B 提示词 §7）。
  - 核心链路：`l_local_import` 6/0（规则导入/回退/重导重定位/URL 幂等/备份往返/删书保源文件）、`xy-reader-local --lib` 0/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11；TXT/URL 导入主链路真实、经 Binder 回填并刷新书架。
  - 新增 **GAP-046（D+E-P1）**：UI 回调同步执行网络/文件导入（`bindings/import_book.rs:43-79` 未走 AsyncTasks，`add_by_url` 同步真实发现源，TXT 多次整本读解码），违反 `XY-ARCH-008 §5.2`；**GAP-047（D+E-P2）**：错误直出 `invalid input:`/`chapter content unavailable:`/英文 OS 错误/示例 URL；**GAP-048（D+UI-P2）**：失败不清旧成功 message，两条并存；**GAP-049（D+B-P2）**：URL 重复添加更新目录后旧进度/书签 chapter_id 被 FK 置空未重定位（探针 `None`）；**GAP-050（D+B+UI-P2）**：卷规则卷条计入章数/提示且当正文打开为空白页（探针 `text_len=0`）；**GAP-051（D+B-P2）**：同文件相对/绝对变体路径重复建书；**GAP-052（D+UI+E-P2）**：入口「导入 / URL」独立页/两卡片 vs 最新原型「添加本地书籍」模态（选择器/EPUB/多选属边界）；**GAP-053（D+B+UI-P2）**：未按原型归入「文学」优先分组。
  - 观察：OBS-031（整本解码/逐规则重读/坏规则静默）、OBS-032（XY-IMPL-014 旧路径与 fixture 描述滞后）。
  - 边界：旧路径不记缺陷；系统选择器/EPUB/多选/拖放/流式索引/外网真源/Android/真实桌面 UI 未执行；删除本地书保留源文件满足；移出/删除进度语义归 VS-12 GAP-040；暂停项与 GAP-012 未动。
- **VS-12/VS-11/VS-10/VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-14～VS-21 待续。


## 17. 状态同步补充（2026-12-28 VS-15 主机 A 初检）

- **VS-15 导出与诊断**：主机 A `task/vs15-audit-a`（基于 `task/vs13-audit-a @ 91ad38d`，主机 B 仍不可用；VS-14 已随 VS-07 综合初检完成故跳过）完成只读初检；证据 `host-a/vs15_{probe,tests,format_and_gates}.txt`，详表 `16_vs15_audit.md`（含主机 B 提示词 §7）。
  - 核心链路：`n_export_diagnostics` 3/0（空库报告 schema v11/版本/零计数/最近备份无；用户数据+备份计数且不含正文；`with_app_version` 注入影响备份与诊断）、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11（`0001`～`0011` 无 `0012+`，22 张表）；诊断只读、写独立目录、失败明确报错不写空文件、最近备份失败不阻断且报告注明；主链路真实。
  - 新增 **GAP-054（D+E-P2）**：报告缺 11/22 张业务/派生/缓存表计数且无平台能力矩阵摘要、最近错误摘要（`XY-ARCH-011 §5.2`/`XY-IMPL-016 §3`）；**GAP-055（D+E-P2）**：诊断导出在 UI 回调同步执行 DB 计数+全量备份解析+写文件（未走 AsyncTasks，同 GAP-046 族）；**GAP-056（D+UI-P2）**：导出失败后旧成功提示（含绝对路径）残留并与错误横幅同屏。
  - 观察：OBS-033（报告最近备份失败行直出原始英文/JSON 错误与内部 backup id；同毫秒覆盖同名文件、直接 `fs::write` 非原子；`XY-IMPL-016` 旧 schema/路径/旧验收数字滞后）。
  - 边界：完整书架导出/导入、WebDAV、日志中心属 P2；最新原型诊断模态 vs 维护页诊断卡由 VS-06 §1.4 登记，GAP-016/017、OBS-012～014 不重复编号；真实桌面 UI 待 host-b；暂停项与 GAP-012 未动。
- **VS-13/VS-12/VS-11/VS-10/VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 移交 VS-16；其余 VS-16～VS-21 待排查。

## 3.14 VS-16 发现页（阶段 2，主机 A 初检）

- 基线 `task/vs15-audit-a @ bbd1ded`，工作分支 `task/vs16-audit-a`，详表 `17_vs16_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-021` VS-16 发现页（发现入口/来源过滤排序置顶/分组 chips/宽屏双栏与窄屏手风琴与 `ExploreBooksPage`/懒加载分类/分类书单夹具分页与加载更多/空错重试/详情来源与返回恢复/编辑四字段/刷新源/发现搜索进 Search 并返回/示例源默认关闭）+ 最新整合原型发现页段落 + `XY-PLAN-006` VS-16 P0；遵守 `XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`。真实网络/JS 发现源、源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题按 C 边界。
- 主机 A 结果：`o_explore` 6/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs16_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（`0001`～`0011`）。
- 初检结论：主链路（入口过滤/排序/置顶/分组筛选/懒加载分类/书单分页/刷新/编辑/搜索返回/详情返回恢复/错误安全中文）静态/轻量通过；**暂不判 A**；缺口：
  - **GAP-012（既有，D+UI-P2，本片确认仍未修复）**：`select_source` 坏源失败后切正常源（分类 Ready）旧 `error="该源未配置发现入口"` 与 `stale=true` 仍在；错误/stale 为全局单值跨源覆盖。
  - **GAP-057（D+UI-P2，新增，探针确认）**：`refresh_source` 在分类刷新成功后忽略 `load_books_page` 结果，书单刷新失败仍写「已刷新发现源」并清 `error/stale`（探针 `error=None/stale=false/message=已刷新发现源/旧书 1 本仍 Ready`）；分类被移除同样被吞。
  - **GAP-058（D+UI-P2，新增，探针确认）**：分组筛选 `玄幻` 后编辑来源改组为 `都市`，`group_filter` 仍 `玄幻`、选项仅 `全部/都市`、可见源 0、`entries_status=Ready`，列表空白且“全部”未选中。
  - **GAP-059（D+UI-P2，新增，待 host-b 确认穿透/裁切）**：`DiscoverPage.slint` 编辑来源弹层仅背景 `Rectangle`，无全屏/面板 `TouchArea` 拦截（同 GAP-044 族），可穿透下层操作；固定 `height:396px`、错误提示态 720×520 可能拥挤/裁切；无遮罩点击取消。
  - **GAP-060（D+UI-P2，新增，待 host-b 复核）**：`on_open_sources` 只要弹层开且 `baseline.is_some()` 即弹放弃确认（未判 dirty）；确认 `DiscardExploreSource` 仅关弹层，不继续打开书源管理/关闭发现页，需点二次；`on_close_discover`/返回同。
  - **GAP-061（D+UI-P2，新增）**：`ExploreUi.entries_message`/`entries_stale` 已投影但 `DiscoverRoute/DiscoverPage/DiscoverPanels` 未绑定未显示——置顶/取消/保存/刷新成功无反馈、stale 无提示；Feature 旧 `message` 在 `load()` 成功与后续失败后不清理（探针 `msg_after_load`/`refresh_books_msg_still` 旧成功与错误并存）。
  - **GAP-062（D+B+E-P2，新增，探针确认）**：发现缓存 key 仅 source_id；书源管理/导入改 `explore_url` 后 `load()` 仍保留 3 分类/2 书单且缓存条目仍在、无错误（探针 `rows_explore_url=""`）；缺 `updated_at`/规则版本与失效清理。
  - 观察：OBS-034（`XY-IMPL-021` 旧路径/schema 10/`app.slint=819`/78 passed 滞后；`close_search` 注释称重载 Explore 实际未调用 `load()`）、OBS-035（来源行增加分组/类型+置顶/编辑/刷新按钮 vs 最新原型仅名称+箭头；默认不选分类、`books-page-label` 未渲染、宽屏右栏无单独刷新书单）、OBS-036（`list_entries` N+1 分组查询、`write_cache` 失败拖垮读路径、追加分页无 `detail_key` 去重、写后 reload 失败报失败但已写库、刷新源仅强刷当前分类页）。
- 主机 B 复核：待执行（只读，基于 `origin/task/vs16-audit-a` 建 `task/vs16-audit-b`，仅新增 `remote-vs16-b*`；提示词见 `17_vs16_audit.md §7`；VS-05～VS-13/VS-15 host-b 复核队列仍待另一台主机恢复后执行）。

## 3.15 VS-17 书架分组与编辑态（阶段 2，主机 A 初检）

- 基线 `task/vs16-audit-a @ 14c1c3c`，分支 `task/vs17-audit-a`，详表 `18_vs17_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-022` VS-17（内置虚拟只读「全部」「默认」、自定义分组新建/重命名/排序/删除与校验、S17 选择模式批量移动/删除、拖拽与置顶边界、书籍信息只读、书架换源、`Route::BookGroups=15`/S10 与 `window-state.conf`、迁移 `0011`）+ 最新整合原型书架/分组/选择/拖拽/信息/换源/订阅源段落；遵守 `XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`。
- 主机 A 结果：`p_bookshelf_groups` 5/0（1.43s）；`k_bookshelf_management` 2/0（1.01s）；`app lib` 30/0；迁移探针 1/0（临时源码已删）；根/桌面 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11。
- 初检结论：主链路（分组 CRUD/校验/删除保留书/摘要回退、选择与批量移动删除、拖拽事务/置顶、信息字段与时间、换源事务保进度书签、路由保存恢复、0011 非法名）静态/轻量通过；**暂不判 A**；缺口：
  - **GAP-063（D+UI+E-P2，待产品确认）**：最新整合原型分组管理为书架模态、仅名称/计数/删除、删除书移入「未分组」并 toast 本数、输入 `maxlength=12`；当前按 `XY-PLAN-007` 为独立页 S10、含重命名/上下移、删除去向内置「默认」且无本数、输入无前端限长；720×520 5 个操作按钮被挤压。
  - **GAP-064（D+UI-P2，待 host-b 确认）**：`BookshelfPage.slint:609-641/643-700` 移动分组与书籍信息弹层外层仅背景 `Rectangle`，无全屏/面板 `TouchArea` 拦截（同 GAP-044/059 族），可穿透下层且点遮罩不关闭。
  - **GAP-065（D+UI-P2，源码确认）**：`shell/window.rs:429-438` 路由 0 Esc/返回先判 `shelf_selection_mode` 再判 `shelf_move_menu_open`，移动弹层打开时先退选择且弹层不关（`exit_selection`/`refresh_shelf_view` 不清 `shelf_move_menu_open`），空选择移动错误又被遮罩挡住。
  - **GAP-066（D+UI-P2，源码确认）**：`bindings/bookshelf.rs:1097-1117` 换源成功后仅 `set_shelf_info_source`，`info-title/author/chapters/progress/added` 仍显示旧值；关闭重开才刷新。
  - **GAP-067（D+E-P2，探针确认）**：`0011` 仅改遗留真实内置行（`is_builtin=1`/`group_code=all/default`）名称，未归一标志/编码；`list_group_summaries` 追加虚拟内置后仍列出只读“旧分组-…”影子组（探针 `legacy-all`/`legacy-default`），移动选项选中报 `invalid data: 不能移动到内置分组`。
  - 观察：OBS-037（`XY-IMPL-022`/`XY-PLAN-006`/`XY-DESIGN-006 §7` 订阅源网格记录已被 `XY-IMPL-040`～`052` 后续 UI 系列按最新原型改回行式源列表覆盖，非缺功能）、OBS-038（BookGroupsPage 固定 `parent.height - 210px` 滚动区/输入无 `maxlength`/720 按钮挤压）、OBS-039（筛选切换旧 shelf 消息残留、取消重命名旧消息、Feature 刷新摘要失败成功/错误并存）。
- 主机 B 复核：待执行（基于 `origin/task/vs17-audit-a` 建 `task/vs17-audit-b`，仅新增 `remote-vs17-b*`；提示词见 `18_vs17_audit.md §7`）。

## 3.16 VS-18 缓存查看与维护补全（阶段 2，主机 A 初检）

- 基线 `task/vs17-audit-a @ e9e8a70`，分支 `task/vs18-audit-a`，详表 `19_vs18_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖。
- 范围：`XY-IMPL-023` VS-18 缓存查看与维护补全 + `XY-IMPL-051` 阅读页离线缓存浮层（六分类概览/Other 兜底、按 kind 与全部清理、失败保留行报阶段+key、二次确认、维护页缓存卡/分项行、账户菜单缓存入口、阅读页浮层汇总/当前章/清理成功日志与 toast）+ 最新整合原型账户菜单缓存入口/维护页/阅读页离线缓存段落；遵守 `XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`。
- 主机 A 结果：`q_cache_maintenance` 3/0（1.34s）；`e_basic_maintenance` 7/0（2.32s）；`app lib` 30/0；临时只读探针 1/0（源码已删）；根/桌面 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11。
- 初检结论：主链路（六分类统计/Other 兜底、按类/全部清理与失败保留行报阶段+key、二次确认、维护页缓存卡/空态/分项行、阅读页浮层诚实边界、成功日志/toast）静态/轻量通过；**暂不判 A**；缺口：
  - **GAP-068（D+B+UI-P2，探针确认）**：`bindings/reader.rs:898-910` 以 `content.cached && chapter_cache_entries > 0` 推断当前章；探针首次从源加载写入缓存后 `cached=Some(false), chapter_entries=1` 显示未缓存；清理当前章后写入他章缓存残留 `cached=Some(true), chapter_entries=1` 显示已缓存；需当前章存在性只读查询并同步 `XY-DESIGN-006 §1.4/§7`、`XY-IMPL-051`。
  - **GAP-069（D+E-P2，源码确认）**：`bindings/maintenance.rs:120-131,238-247`、`on_open_maintenance → load`、`project_reader_cache` 在 UI 回调同步执行概览 SQL 与逐条 blob 删除+DB 删行，未走 AsyncTasks，无 busy/防重/进度/取消，违反 `XY-ARCH-011 §1.2/§6.1`；同 GAP-046/055 族。
  - **GAP-070（D+UI-P2，源码确认）**：`MaintenanceFeature::refresh_cache_overview` Ok/Err 均不清旧 `cache_message`，`reload_overview_after_clear` 失败也保留旧成功消息；`MaintenancePage.slint:294-307` 同屏渲染错误+成功；与 GAP-017/048/056/061/OBS-039 同族，需统一反馈槽。
  - **GAP-071（D+UI-P2，源码确认，待 host-b）**：阅读页浮层清理失败分支仅 `set_error_text` 写全局错误条，不投影 `reader-cache-error` 和最新概览；全局错误条 `y=height-220` 后绘制，按布局覆盖 1280×800 面板底部按钮区/720×520 面板中部；需投影浮层错误槽并防止 `project_reader_cache` 刷新清掉失败错误。
  - 观察：OBS-040（缓存错误/成功单行 elide 截断、卡片高度每条 +30px，待 host-b 实测）、OBS-041（最新整合原型缓存模态仍写“缓存查看将在 VS-18 补齐”/仅章节封面，阅读页原型逐章/缓存全部为已登记边界；当前六分类维护页超出原型旧占位，建议原型/设计文档同步；`XY-IMPL-023` 旧路径归 GAP-004 暂停族）、OBS-042（部分清理失败未提示已清理 N 条，`XY-IMPL-023 §7.3` 语义已登记，建议返回部分计数/明确文案）。
- 主机 B 复核：待执行（基于 `origin/task/vs18-audit-a` 建 `task/vs18-audit-b`，仅新增 `remote-vs18-b*`；提示词见 `19_vs18_audit.md §7`；VS-05～VS-13/VS-15/VS-16/VS-17 队列仍待另一台主机恢复后执行）。

## 3.17 VS-19 应用外观基础设置（阶段 2，主机 A 初检）

- 基线 `task/vs18-audit-a @ 68520ef`，分支 `task/vs19-audit-a`，详表 `20_vs19_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖；编号避让 `main` 已占用的 GAP-072/073（VS-05 主机 B），本片自 GAP-074/OBS-043 起。
- 范围：`XY-IMPL-024` VS-19 应用外观基础设置（主题三档 + 跟随系统降级、字体缩放 90/100/115 仅壳层、书架显示封面本地路径/`file://`、书架密度两档、`appearance.settings` 与 `reader.settings` 隔离、保存失败保留旧值、损坏加载不覆盖、备份恢复重载、侧栏/底栏主题切换、维护页应用外观区块）+ 最新整合原型「我的→外观」模态对照；遵守 `XY-PLAN-016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-19 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`。
- 主机 A 结果：`r_appearance` 5/0（1.61s）；`s_vs20_home_goal` 7/0（1.89s）；`xy-reader-app --lib` 30/0；`xy-reader-model settings` 14/0；`xy-reader-platform --lib system_theme` 2/0；`xy-reader-store --lib` 20/0（0.35s）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`。
- 五层链路：`AppearanceSettings`/`ThemeMode`/`FontScale`/`ShelfDensity`/端口 → `DefaultSettingsRepository`（`app_settings["appearance.settings"]` 与 `reader.settings` 隔离）+ `SystemThemeSource`（Windows 注册表映射，非 Windows Unknown）→ `AppearanceFeature`（load/四 setter/effective_dark/restore 重载）→ `bindings/appearance.rs` 与 `main.rs` 启动/恢复/进维护页重投影 → `ui/theme.slint` + `app.slint` + `MaintenancePage` 外观区 + `BookshelfPage` 封面/密度 + `AppNavigation` 主题切换；主链路静态/轻量通过，详见 `20_vs19_audit.md §2`。
- 初检结论：**暂不判 A**；新增缺口：
  - **GAP-074（D+UI-P2，源码确认）**：`ShelfBookCard` 的 `compact`（`BookshelfPage.slint:104`，由 `root.density == 1` 传入 `:553`）在卡片高度/封面/信息行/网格列数间距中从未引用（高度只由 `show-covers`/`cover-height`/`font-scale`，列数仅由宽度决定）；点「紧凑 ✓」只改勾选与 DB `shelf_density`，书架布局视觉完全不变；`XY-IMPL-024 §1` 仍声称紧凑高度 `108/92`/大字号 `+14px`，与实现不符。
  - **GAP-075（D+E-P2，源码确认，同 GAP-069 族）**：`bindings/bookshelf.rs:38-47 load_cover_image` 对每个非空 `cover_url` 同步 `Path::is_file`+`slint::Image::load_from_path`，`shelf_items_with_query:126` 无条件调用（不检查 `show_covers`），`refresh_shelf_view:266-290` 被 25+ UI 回调同步调用；无后台/代次/缓存，大书架/大本地封面阻塞 UI 线程，违反 `XY-ARCH-011 §1.2`。
  - **GAP-076（D+UI-P2，源码确认）**：`app.slint:156 toggle-theme` 经 `MaintenanceUi` 回调走 `AppearanceFeature::set_theme_mode`（非单改 UI，接线真实），但保存失败时 `run_appearance_action:71-86` 仅 stderr + 重投影，错误只投 `maintenance_appearance_error`（仅 `MaintenancePage.slint:154-156` 可见）；在书架/发现/订阅/首页点侧栏/底栏主题切换失败时无可见错误、主题不变，用户误以为按钮失灵。
  - 观察 **OBS-043**（`MaintenancePage.slint:125-256` 外观区固定 256px、行高 34px、左标签宽 92px、`PaperButton` preferred 38px 压缩；115% 大字号 6 字「书架显示封面」估算 ~96.6px > 92px；`appearance-error` 单行 22px elide 截断长 JSON 错误；待 host-b 1280/960/720 × 100%/115% 实测）、**OBS-044**（最新整合原型 `:3413-3434` 外观模态含实时预览/主题色 4 色/显示首页开关/恢复默认，当前维护页内联仅主题模式/字体缩放/封面/密度；`XY-SPEC-004` 范围注记与 `XY-IMPL-024 §8` 已列后者为不做项/基础子集，按 C 边界不判 D；若以最新原型为验收唯一依据则属未实现项，需用户确认口径/补原型注记或另立切片）。
- 边界：Windows 注册表仅映射测试/非 Windows Unknown、不监听系统变化、远程封面不抓取、仅本地路径/`file://`、仅 S14/S21 基础子集、字体缩放只作用壳层、外观挂维护页无新 Route/迁移、schema v11；外观错误英文/JSON 细节归 GAP-016 同口径不重复，跨进页瞬态消息归 GAP-017，错误态高度归 OBS-013。
- 主机 B 复核：待执行（排在 VS-18 后；基于 `origin/task/vs19-audit-a` 建 `task/vs19-audit-b`，仅新增 `remote-vs19-b*`；完整可转发提示词见 `20_vs19_audit.md §7`；新编号自 GAP-077/OBS-045 起）。

## 18. 状态同步补充（2026-12-28 VS-16 主机 A 初检）

- **VS-16 发现页**：主机 A `task/vs16-audit-a`（基于 `task/vs15-audit-a @ bbd1ded`，主机 B 仍不可用）完成只读初检；证据 `host-a/vs16_{tests,probe,format_and_gates}.txt`，详表 `17_vs16_audit.md`（含主机 B 提示词 §7）。
- 主链路静态/轻量通过：`o_explore` 6/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11；发现入口过滤/排序/置顶/分组/懒加载分类/夹具分页加载更多/刷新/编辑四字段/搜索进 Search 返回/详情来源栈与恢复均真实接线；`safe_error_text` 保持安全中文。
- 新增 **GAP-057～062**（均 P2，详见 §3.14 与 `17_vs16_audit.md §4`）与 **OBS-034～036**；**GAP-012** 确认仍存在（未关闭）；与 GAP-044/048/056 同族项已归并，不重复编号。
- 边界：真实网络/JS 发现源、源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题、`cache_entries` 备份/缓存仓储不进均按 C 边界；真实桌面 UI 待 host-b。
- **VS-15/VS-13/VS-12/VS-11/VS-10/VS-09/VS-08/VS-07/VS-06/VS-05** 状态不变（主机 A 初检完成，待 host-b 复核）。**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；OBS-005/006/007 未纳入；GAP-012 由 VS-16 初检确认仍存在待修复；VS-17 已初检（见 §19），其余 VS-18～VS-21 待排查。

## 19. 状态同步补充（2026-12-28 VS-17 主机 A 初检）

- **VS-17 书架分组与编辑态**：主机 A `task/vs17-audit-a`（基于 `task/vs16-audit-a @ 14c1c3c`，主机 B 仍不可用）完成只读初检；证据 `host-a/vs17_{tests,probe,format_and_gates}.txt`，详表 `18_vs17_audit.md`（含主机 B 提示词 §7）。
- 主链路静态/轻量通过：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0（临时源码已删）、fmt/两门禁 0/0、schema v11；分组内置虚拟/自定义 CRUD/校验/排序/删除保留书、选择模式批量移动删除、拖拽事务与置顶边界、信息字段与时间、书架换源事务、路由保存恢复均真实接线。
- 新增 **GAP-063～067**（均 P2，详见 §3.15 与 `18_vs17_audit.md §4`）与 **OBS-037～039**；与 VS-12 GAP-040～045 同族项（拖拽置顶/错误文案/遮罩族/空态/删除口径）沿用原编号，不重复。
- 边界：M2 布局设置、私密书架/书系/下载/WebDAV/导入导出/本地书入口不在 VS-17；最新原型订阅源行式列表与 VS-17 记录网格漂移见 OBS-037，非缺功能；真实桌面 UI/Windows/Android/多源换源待 host-b。
- **VS-05～VS-13/VS-15/VS-16** 状态不变（主机 A 初检完成，待 host-b 复核）；**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；VS-18～VS-21 待排查。

## 20. 状态同步补充（2026-12-28 VS-18 主机 A 初检）

- **VS-18 缓存查看与维护补全**：主机 A `task/vs18-audit-a`（基于 `task/vs17-audit-a @ e9e8a70`，主机 B 仍不可用）完成只读初检；证据 `host-a/vs18_{tests,probe,format_and_gates}.txt`，详表 `19_vs18_audit.md`（含主机 B 提示词 §7）。
- 主链路静态/轻量通过：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0（临时源码已删）、fmt/两门禁 0/0、schema v11；六分类概览/Other 兜底、按类与全部清理、失败保留行报阶段+key、二次确认、维护页缓存卡/分项行、阅读页浮层诚实边界与清理成功日志/toast 真实接线。
- 新增 **GAP-068～071**（均 P2，详见 §3.16 与 `19_vs18_audit.md §4`）与 **OBS-040～042**；VS-06 GAP-016/017、OBS-012～014 及 VS-12 GAP-040/VS-11 GAP-039 沿原编号不重复。
- 边界：无逐章明细/单章清理/缓存全部章节/TTL/LRU/配额/命中率；Other 仅全部清理可删；失败不回滚已删条目；备份/恢复不含 `cache_entries`；真实桌面 UI/大量缓存性能/损坏路径行待 host-b。
- **VS-05～VS-13/VS-15/VS-16/VS-17** 状态不变（主机 A 初检完成，待 host-b 复核）；**VS-04/VS-03** 保持 A；OBS-003/OBS-004②/GAP-004 暂停未动；VS-19～VS-21 待排查。

## 21. 状态同步补充（2026-12-28 VS-19 主机 A 初检）

- **VS-19 应用外观基础设置**：主机 A `task/vs19-audit-a`（基于 `task/vs18-audit-a @ 68520ef`）完成只读初检，详见 §3.17 与 `20_vs19_audit.md`；证据 `host-a/vs19_{tests,model_store_platform,store_tests,static_checks,format_and_gates}.txt`；编号避让 `main` VS-05 主机 B 的 GAP-072/073。
- 通过：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、根/桌面 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；主题三档/跟随系统降级、字体缩放三档仅壳层、保存失败保留旧值与错误、损坏 JSON 不覆盖、`appearance.settings`/`reader.settings` 隔离、备份恢复重载、侧栏/底栏主题切换真实走 Feature 均静态/测试通过。
- 缺口：**GAP-074（D+UI-P2）** 书架密度舒适/紧凑无效（`compact` 已投影但 `ShelfBookCard` 布局无引用，只改勾选与 DB，`XY-IMPL-024 §1` 高度描述漂移）；**GAP-075（D+E-P2，同 GAP-069 族）** 书架本地封面在 UI 回调逐本同步 `Image::load_from_path`、无后台/代次/缓存且 `show_covers=false` 仍加载，违反 `XY-ARCH-011 §1.2`；**GAP-076（D+UI-P2）** 侧栏/底栏主题切换保存失败仅写维护页错误槽、当前页无可见反馈。观察 OBS-043（维护页外观区固定 256px/行 34px/标签 92px/38px 按钮压缩、115% 裁切与错误 elide，待 host-b 实测）、OBS-044（最新整合原型外观模态预览/主题色/显示首页/恢复默认 vs 当前维护页基础子集，范围注记已排除，待用户确认口径）。
- 边界：Windows 注册表映射仅单测/非 Windows Unknown；不监听系统主题变化；远程封面不抓取；仅 S14/S21 基础子集；字体缩放只作用应用壳层；外观区挂维护页无新 Route/迁移，schema v11；GAP-016/017、OBS-013 沿原编号不重复。
- VS-19 暂不判 A，待主机 B 真实 UI 复核（提示词 `20_vs19_audit.md §7`，排在 VS-18 后）与用户确认修复批次/原型口径；VS-05～VS-13/VS-15/VS-16/VS-17/VS-18 初检保持暂不判 A 待 host-b；VS-21 待排查。


## 3.18 VS-21 词典查词（阶段 2，主机 A 初检）

- 基线 `task/vs19-audit-a @ 8e679fd`，分支 `task/vs21-audit-a`，详表 `21_vs21_audit.md`；仅改审计文档/证据，未改业务代码/UI/schema/依赖；编号避让 `main` GAP-072/073、VS-19 GAP-074～076/OBS-043～044，本片自 GAP-077/OBS-045 起。
- 范围：`XY-IMPL-026` VS-21 词典查词（`DictionaryQuery`/`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult`/端口、`DefaultDictionaryRepository`、`xy-reader-rule::RealDictionaryExecutor`、桌面 `CompositeDictionaryExecutor` 真实装配、`DictionaryFeature`/`DictionaryLookupTask` 异步六态、`Overlay::ReaderDictionary` priority 7、`ReaderPageGeometry`、`ReaderText` 长按/拖动选区与「复制｜查词」操作条、`ReaderDictionarySheet` 响应式六态、Esc/返回语义、规则管理词典 tab）+ 最新整合原型词典浮层/JS 对照；遵守 `XY-PLAN-016/017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §4.7/§4.8`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-21 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`。
- 主机 A 结果：`t_vs21_dictionary` 2/0（0.86s）；`u_p4_dictionary_feed_host` 2/0（1.06s）；`xy-reader-app --lib` 30/0；`xy-reader-rule dictionary` 2/0（0.08s）；`xy-reader-store --lib` 20/0（0.35s）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11 无 `0012+`。
- 五层链路：Model 词典模型/端口（空白 `InvalidInput("请选择要查询的文字")`）→ Store `DefaultDictionaryRepository`（启用 `RuleKind::Dict`，`sort_order ASC, name ASC`，首条命中短路，无规则 `attempted_rules=0`，全无命中且有失败 `RuleFailed`）+ `dict_rules`（0008，schema v11）→ Rule `RealDictionaryExecutor`（http(s)、`{{key}}`/`{{q}}`/`{q}` URL 编码、空 show_rule 原文/HTML 转文本、非空规则/JS、中文安全错误映射、2 单测）+ 桌面 `CompositeDictionaryExecutor`（fixture/真实）→ Feature `DictionaryFeature` + `DictionaryLookupTask`（loading/成功/失败、`format_lookup_error`、retry/clear）→ Desktop Binder 异步/代次/overlay/16ms drain/`project_dictionary_state` + `ReaderPageGeometry`/`ReaderText`/`ReaderDictionarySheet`/Esc→`navigate_back`→`reader_back`（先关浮层再清选区）；主链路静态/轻量通过，详见 `21_vs21_audit.md §2`。
- 初检结论：**暂不判 A**；新增缺口：
  - **GAP-077（D+UI-P2，源码确认，待 host-b 真实 UI）**：`ReaderDictionarySheet.slint` 的 `panel` 普通 `Rectangle` 无拦截 `TouchArea`，全屏 `backdrop` TouchArea 在下方；点击查询词/释义/来源/底部说明等面板空白区穿透到遮罩关闭浮层；同仓 `ReaderFontSettings`/`ReaderSourceOptionSheet`/`ReaderSourceGroupSheet` 均显式放面板 `TouchArea` 拦截；违反 `XY-DESIGN-006 §4.8` 仅点遮罩关闭语义。
  - **GAP-078（D+E-P2，源码确认）**：`dispatch_dictionary_task` 后台任务无取消令牌；`DictionaryLookupTask` 不受取消控制；`RealDictionaryExecutor` 每条规则 `SourceCancel::new()`（不可取消）、默认 15s、顺序执行多条规则；关闭/重试/换词/离开阅读仅递增 `generations.dictionary` 丢弃 UI 结果，旧 HTTP 仍在默认 4 worker `AsyncTasks` 中运行，快速操作/慢规则可占满池并最坏 `N×15s`；违反 `XY-ARCH-011 §1.2/§6.1` 后台可取消要求（§10 已列连接级取消未完成）。
  - **GAP-079（D+E-P2，源码确认）**：`DictionaryFeature::format_lookup_error` 非 `RuleFailed` 走 `format!("查词失败：{other}")` 直出 `ReadingError` Display；规则读取/DB 失败会显示 `查词失败：storage error: ...` 等英文前缀/SQLite 细节；与 Feature「不泄露内部」注释及 GAP-016/019/026 同口径不一致。
  - 观察 **OBS-045**（最新整合原型词典浮层词头+拼音+「现代汉语词典·本地词库·不联网」+「加入生词本（原型演示）」「收起」+×、鼠标选中 mouseup 直接弹 vs 当前 `XY-DESIGN-006 §4.8` 候选 A 长按 450ms+操作条+规则六态、无拼音/生词本/收起、真实 http(s) 规则；`XY-SPEC-004` 未明确排除生词本，待口径确认）、**OBS-046**（滚动模式选区完全滚出视口后高亮 rect=0 但 `selection-active` 保持、操作条固定左上 `(8,10)`，待 host-b 实测）、**OBS-047**（`XY-SPEC-003 v1.5 §2.12` 主表仍写 `FixtureDictionaryExecutor`/不联网 vs M5-3 注记/当前真实执行器；`XY-IMPL-026` 旧 `apps/reader-slice`/同步夹具/旧行数滞后；「不做在线词典」术语与用户 http(s) 规则真实请求歧义）、**OBS-048**（`dispatch_dictionary_task` 忽略 `tasks.spawn` 返回 bool，队列满 256/关闭时永远 loading 无错误；跨任务系统性）。
- 边界：`XY-IMPL-026 §8` 结果区无内部滚动（panel 无 clip/ScrollView）；失败规则很多/窄屏 720×520/115% 可能溢出（C 边界，待 host-b 实测）；不内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本/拼音生成；`FixtureDictionaryExecutor` 仅保留 `fixture://dict` 夹具路由；schema v11；不改页码/进度/书签/缓存/阅读会话。
- 主机 B 复核：待执行（排在 VS-19 后；基于 `origin/task/vs21-audit-a` 建 `task/vs21-audit-b`，仅新增 `remote-vs21-b*`；完整可转发提示词见 `21_vs21_audit.md §7`；新编号自 GAP-080/OBS-049 起）。

## 22. 状态同步补充（2026-12-28 VS-21 主机 A 初检）

- **VS-21 词典查词**：主机 A `task/vs21-audit-a`（基于 `task/vs19-audit-a @ 8e679fd`）完成只读初检，详见 §3.18 与 `21_vs21_audit.md`；证据 `host-a/vs21_{tests,static_checks,format_and_gates}.txt`；编号避让 `main` GAP-072/073 与 VS-19 GAP-074～076/OBS-043～044。
- 通过：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、根/桌面壳 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；Model/Store `DefaultDictionaryRepository` 排序/启停/首条命中/无规则/全失败、`RealDictionaryExecutor` 真实 http(s)/show_rule/JS/中文错误映射、桌面 `CompositeDictionaryExecutor` 装配、`DictionaryFeature`/`DictionaryLookupTask` 异步六态、桌面 Binder 代次/overlay、`ReaderPageGeometry` 分页/滚动选区、`ReaderText` 长按 450ms/拖动扩选/操作条/复制、`ReaderDictionarySheet` 六态响应式、`Overlay::ReaderDictionary` priority 7 与 Esc 先关浮层再清选区均静态/测试通过。
- 缺口：**GAP-077（D+UI-P2）** 词典浮层 `panel` 缺拦截 `TouchArea`，点击面板空白/文本区域穿透遮罩关闭浮层；**GAP-078（D+E-P2）** 查词后台任务不可取消（每条规则 `SourceCancel::new()`/15s/顺序执行），关闭/重试/换词仅丢弃 UI 结果仍占用默认 4 worker `AsyncTasks`；**GAP-079（D+E-P2）** `format_lookup_error` 非 `RuleFailed` 直拼 `查词失败：{other}` 泄漏 `storage error:` 等英文/SQLite 细节。观察 OBS-045（原型词典浮层拼音/生词本/收起/本地词库/鼠标触发 vs 当前候选 A 长按+操作条+规则六态，待口径确认）、OBS-046（滚动选区完全滚出后操作条固定左上，待 host-b 实测）、OBS-047（XY-SPEC-003/XY-IMPL-026 文档滞后与「不做在线词典」术语歧义）、OBS-048（忽略 `tasks.spawn` 返回 bool，队列满永久 loading 跨任务问题）。
- 边界：结果区无内部滚动（panel 无 clip/ScrollView，`XY-IMPL-026 §8` 已知）；不内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本/拼音生成；`FixtureDictionaryExecutor` 仅用于 `fixture://dict` 夹具；schema v11；不改页码/进度/书签/缓存/阅读会话；GAP-016/019/026 同口径不重复编号。
- VS-21 暂不判 A，待主机 B 真实 UI/自动化复核（提示词 `21_vs21_audit.md §7`，排在 VS-19 后）与用户确认修复批次/OBS-045 口径；VS-05～VS-13/VS-15/VS-16/VS-17/VS-18/VS-19 初检保持暂不判 A 待 host-b；VS-01～VS-04 保持已关闭结论。

## 29. 阶段 3 UI 改造增量专项追溯（2026-12-28，主机 A 只读初检）

- 基线/分支：`task/vs21-audit-a @ 01472e3` 新建 `task/stage3-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；详表 `22_stage3_audit.md`。
- 范围：`XY-PLAN-016` Phase 0–7 增量专项（重点此前切片未覆盖的 Phase 6A 阅读设置子页、Phase 6B 搜索/缓存/日志浮层、Phase 7 滚动模式），并核对 `XY-IMPL-041` 页面数据边界、`XY-IMPL-050/051/052/053`、`XY-ARCH-008/011`、`XY-DESIGN-006 §1.3/§1.4/§4.7/§4.8`、`XY-SPEC-003 v1.5 §2.13.4`、`XY-SPEC-007`、`XY-ENG-001/002` 与最新整合原型。
- 门禁/静态：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011 无 `0012+`）；页面目录直读 `*Ui` global 计数 0；三浮层 `Overlay` 登记与 `XY-ARCH-008`/`XY-SPEC-003` 一致；无生产演示数据；证据 `host-a/stage3_{format_and_gates,static_checks}.txt`。
- 新增缺口/观察：**GAP-083（D+E-P2）** 阅读搜索跳转/刷新当前章/保存进度/日志失败路径直出原始 `ReadingError`/`last_error` 英文前缀与内部细节（与 GAP-016/019/024/079 同族）；**GAP-084（D+UI-P2）** 搜索浮层纯空白输入/正文未加载误显示「没有找到匹配内容」并与规范文案不一致；**OBS-049** 搜索逐键同步全章扫描性能观察；**OBS-050** 原型旧模态日志 80 条 vs 浮层 20 条 vs 规范/实现 30 条、`XY-IMPL-050` 上下滚动弱化记录未加 Phase 7 后续注记；**OBS-051** 更正 VS-21 OBS-048：`AsyncTasks` 队列满溢出一次性线程而非直接 false，仅溢出线程失败/池关闭/结果回传失败丢回调。
- 结论：阶段 3 核心增量主链路静态成立，**暂不判定整体 A**；主机 B 阶段 3 复核排在 VS-21 复核之后（`task/stage3-audit-b`，基于 `origin/task/stage3-audit-a`，提示词见 `22_stage3_audit.md §7`）；后续新编号自 **GAP-085 / OBS-052** 起（VS-07/VS-21 提示词同步避让）。OBS-003/OBS-004②/GAP-004 保持暂停，GAP-012 仍移交 VS-16，GAP-016/017/080～082 等修复批次待用户确认。

## 30. 阶段 3 补充：UI 改造增量全量逐项链路矩阵（2026-12-28，主机 A 只读静态）

- 依据 `XY-PLAN-017` 阶段 3、`XY-PLAN-016` Phase 0–7 与 §12 原型区块对照清单，新增 `23_ui_increment_trace_matrix.md` 与 `host-a/stage3_ui_increment_checks.txt`；未改业务代码/UI/schema/依赖、未新增切片。
- Phase 0–7 全部映射：Phase 0 基线/对照清单；Phase 1 根壳/账户菜单/共享控件/首页；Phase 2 书架；Phase 3 发现；Phase 4 订阅（含 Route16/17）；Phase 5 书源管理；Phase 6A/6B/7 回归项；18 Route（0～17）与 14 Overlay/priority 静态核对通过；页面直读 `*Ui` global 0；`app.slint=742`、`ui_gate` 0/0、`engine_gate` v1.6 0/0、schema v11。
- 登记 4 个 UI 专项项（不占 GAP/OBS 编号）：**UI-P1-01** 根壳 4/5 导航 + 账户菜单 9 项 + 共享控件（VS-06 B 只验维护相关 6 项；前3项分别落 VS-03/09/21，需阶段 3 B 统一逐项点击核验）；**UI-P4-01** 订阅资源详情/舞台 Route16/17（VS-05 已归档，补三尺寸/115%/返回栈）；**UI-P6-01** 阅读回归浮层（目录书签/三点菜单/换源/字体详情/词典）；**UI-P7-01** Phase 7 未逐项重放清单补证。
- 本补充未新增 GAP/OBS，后续新问题自 **GAP-085 / OBS-052** 起；阶段 3 暂不判定整体 A，待 host-b 复核（提示词见 `22_stage3_audit.md §7`，已含矩阵 §4 清单）。

## 31. 阶段 3 单轨轻量复核（2026-12-28，`task/stage3-audit-a @ 3ee8ac9`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/stage3-audit-b`；当前 4 GiB 主机在最新审计链复核阶段 3（Phase 6A/6B/7 增量与 `23_ui_increment_trace_matrix.md` 静态矩阵），只读不改业务代码/UI/schema/依赖。
- 自动化：`xy-reader-app --lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0；根/桌面壳 fmt exit 0、`ui_gate` `app.slint=742` 0/0、`engine_gate` v1.6 0/0、schema v11（0001～0011，无 0012+）。
- 源码复核仍存在：**GAP-083**（阅读页保存进度/结束会话/搜索跳转/刷新失败直拼 `{error}`，`reader_open_error` 取原 `last_error`，`user_message` 仅 `SourceFailed` 映射）、**GAP-084**（`has-query = query != ""`，空白输入与正文未加载仍渲染「没有找到匹配内容」且文案非规范「没有找到相关内容」）、**OBS-049**（`TextInput.edited` 逐键同步 `find_text_hits` 整章 `Vec<char>`+逐字符 `to_lowercase`，无防抖/后台/上限）、**OBS-050**（原型日志上限 80/20 vs 规范/实现 30；`XY-IMPL-050` 滚动弱化注记滞后）、**OBS-051**（`AsyncTasks::spawn` 队列满溢出一次性线程，池关闭/创建失败返回 false 被忽略；结果 send 失败忽略）；Phase 6 三浮层面板拦截/Overlay 优先级 1、词典 7/页面直读 global 0 等静态接线未受破坏。
- UI 专项项 `UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01` 结论维持；无新增 GAP/OBS（后续仍自 **GAP-085 / OBS-052** 起）；**阶段 3 整体暂不判 A**，真实 UI/异常路径/长章压测与 UI 专项项点击补证列入待大内存集中补证；详 `22_stage3_audit.md §10`、`23_ui_increment_trace_matrix.md §7`、`04_evidence_index.md §44`。

