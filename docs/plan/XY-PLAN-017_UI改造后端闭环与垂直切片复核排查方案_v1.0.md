# XY-PLAN-017：UI 改造后端闭环与垂直切片复核排查方案 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-017 |
| 版本 | v1.0 |
| 日期 | 2026-12-27 |
| 最终状态 | **已完成（2026-12-29 收口）：21 切片与 UI 增量审计完成；`XY-PLAN-021` 十批修复已落地；最终报告 `XY-AUDIT-003`；真实 UI/Windows 大内存复核登记于 `XY-AUDIT-003 §5`，不宣称真机通过** |
| 状态（历史过程） | **进行中**（2026-12-27：阶段 0 与 VS-01/VS-02 校准试点完成，host-b 全量测试与真实 UI 复核已回传；VS-01 实测通过，VS-02 主链路实测通过；GAP-001（P2）已由用户确认修复，主机 A 实施、主机 B 复核通过并合入 `main 6c6eac7`，见 `XY-IMPL-058`；阶段 2 首片 VS-03 书源就绪初检发现 GAP-005/006/007（均 P2），已由用户确认启动修复：`XY-IMPL-059` 完成代码、主机 B 复核（桌面壳 28 passed/2 ignored，根 410 passed/1 failed 既有 root 权限项、`nobody` 7/7 有效 411/0，真实 UI 25 张截图）与文档收口，格式门禁阻塞项由主机 A 修正，已合入 `main`，**GAP-005/006/007 关闭、VS-03 审升级为 A**；另 GAP-004、OBS-003、OBS-004② 经用户确认三项一起暂停（保留登记、不纳入当前范围）；下一片 **VS-04 找书加书架**完成主机 A 初检（`task/vs04-audit-a` @ `7dc118d`）与主机 B 真实 UI/自动化复核（`task/vs04-audit-b` @ `844fdca`，37 张截图）：桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项经 `nobody` 7/7 有效 411/0、`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、fmt/两门禁 0/0，主链路/重启保持通过；**GAP-008（D-P1，非法分组半写入）与 GAP-009～012（P2：详情成功残留加载文案、空关键词、错误文案前缀、发现页旧错残留）均经真实 UI 确认**，无新增 D 级缺口、补充 OBS-008；**VS-04 暂不判 A**；2026-12-27 用户决定 **GAP-012 移交 VS-16**，其余 **GAP-008/009/010/011 + OBS-008** 修复方案已整理为 `XY-PLAN-019`（状态：已整理·待确认启动；仅规划未改业务代码/UI/schema/依赖；详 `06_vs04_audit.md`、`remote-vs04-b.md`）；B3/B4 环境受限；证据 `docs/test/evidence/ui-backend-audit-20261227/`、`docs/test/evidence/vs03-gap-fix-20261227/`、`docs/test/evidence/gap001-rollback-20261227/`；其余切片/阶段待续；2026-12-27 主机 A 完成 GAP-008～011 + OBS-008 实现（`task/vs04-gap-fix-a @ b269e10`），主机 B 复核修复生效（`task/vs04-gap-fix-b @ bf26521`，桌面壳 34 passed/2 ignored、根 412 passed/1 failed 既有 root 权限项、`nobody` 同二进制 7/7 有效 413/0、真实 UI 37 张截图）并新增 N1（P2 搜索错误态布局回归）/N3（P3 空白关键词未清空输入框）/N2（P3 宽屏发现空源态提示后 chips 下坠）；用户确认 N1/N3/N2 一起修，方案 `XY-PLAN-020` 已完成（主机 A `94c810f` 修复、主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd` 22 张截图复核 N1/N2/N3 与 GAP 回归全部通过，根 418 passed/1 failed 既有 root 权限项 `nobody` 7/0 有效 419/0、桌面壳 34 passed/2 ignored、`vs04_gap_fixes` 3/0、app lib 30/0、fmt/两门禁 0/0）；独立干净集成工作树合并 `b4d840a`、`f6de6f0`，`XY-IMPL-060` 已落库并推送 `main`；**GAP-008～011 + OBS-008 与 N1～N3 全部关闭，VS-04 判定为 A**；GAP-012 移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 不纳入；下一片 **VS-05** 主机 A 初检完成，新增 GAP-013（P1）/GAP-014（P2）/GAP-015（D/UI-P2，待 host-b 确认）与 OBS-009～011，详见 §8.1 与 `07_vs05_audit.md`；因另一台主机暂不可用，主机 A 继续下一片 **VS-06 基础维护**静态/轻量初检（基于 `task/vs05-audit-a @ 5fa9943` 建 `task/vs06-audit-a`）：`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 **GAP-016（D/E-P2 维护页错误文案直出英文/OS 错误/key/绝对路径）**、**GAP-017（D/UI-P2 关闭重进备份区虚假「已取消恢复」）** 与 OBS-012～014，详见 §8.2 与 `08_vs06_audit.md`；VS-05/VS-06 均待主机 B 复核、暂不判 A；因另一台主机仍不可用，主机 A 继续下一片 **VS-07 统计与首页续读**并综合核对 **VS-14 首页补全 / VS-20 首页补缺 / `XY-IMPL-042/045` 与 `XY-PLAN-016` Phase 1 首页校准**静态/轻量初检（基于 `task/vs06-audit-a @ daed518` 建 `task/vs07-audit-a`）：`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0；新增 **GAP-018（D/UI-P2 首页阅读记录行/全部记录错绑 recent 索引、维护页入口查看书架回维护页）**、**GAP-019（D/E-P2 首页错误文案直出英文/源失败内部细节）**、**GAP-020（D/E-P2 今日一句写死原型引文与《山河入卷》第二章）**、**GAP-021（D/UI-P2 损坏 reading.goal 阻断本地聚合且 stale 误清）** 与 OBS-015～018，详见 §8.3 与 `09_vs07_audit.md`；VS-05/VS-06/VS-07（含 VS-14/VS-20）均待主机 B 复核、暂不判 A；因另一台主机仍不可用，主机 A 继续下一片 **VS-08 书签**静态/轻量初检（基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a`）：`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 **GAP-022（D/UI-P2 独立书签页「← 书架」实际回设置与维护）**、**GAP-023（D/UI-P2 独立页说明排序与实际最近更新排序相反）**、**GAP-024（D/E-P2 书签错误文案直出英文/UUID）** 与 OBS-019/020，详见 §8.4 与 `10_vs08_audit.md`；VS-05/06/07/08 均待主机 B 复核、暂不判 A；因另一台主机仍不可用，主机 A 继续下一片 **VS-09 规则管理**静态/轻量初检（基于 `task/vs08-audit-a @ 10a7d4f` 建 `task/vs09-audit-a`）：`h_rules` 3/0、关联集成 `i_rule_application` 4/0 + `t_vs21_dictionary` 2/0 + `u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 **GAP-025（B/D-P2 词典规则编辑重名直出 SQLite UNIQUE）**、**GAP-026（D/E-P2 规则错误文案直出英文前缀/正则解析/内部 ID）**、**GAP-027（D/UI-P2 取消编辑/Esc/Alt+Left 误关整页）**、**GAP-028（D/UI-P2 规则页结构/文案偏离最新整合原型）**、**GAP-029（D/UI-P2 编辑器字段无可见标签）** 与 OBS-021～023，详见 §8.5 与 `11_vs09_audit.md`；VS-05/06/07/08/09 均待主机 B 复核、暂不判 A；因另一台主机仍不可用，主机 A 继续下一片 **VS-10 替换净化应用**静态/轻量初检（基于 `task/vs09-audit-a @ c73b24c` 建 `task/vs10-audit-a`）：`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0；新增 **GAP-030（D+B-P2 刷新/重试当前章作用域按过滤后标题重判 Z→X）**、**GAP-031（D+B-P2 同 sort_order 启停/编辑顺序漂移 乙丙→丙丙）**、**GAP-032（B+D-P2 历史/外部空 pattern 正文膨胀）**、**GAP-033（D+E-P2 规则读取失败静默降级）**、**GAP-034（D/UI-P2 最新原型阅读选项「替换净化」入口缺失）** 与 OBS-025～026，详见 §8.6 与 `12_vs10_audit.md`；因另一台主机仍不可用，主机 A 继续下一片 **VS-11 换源**静态/轻量初检（基于 `task/vs10-audit-a @ 5009d83` 建 `task/vs11-audit-a`）：`j_book_switch` 2/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0（源码已删）；新增 **GAP-035（D/UI-P2 换源选项 8 项仅会话位掩码不传后端、toast 假生效）**、**GAP-036（D/UI+E-P2 顶部菜单校验作者/加载详情 no-op、菜单/选项切换不写阅读日志）**、**GAP-037（D-P2 逐条校验纯本地 520ms 计时按初始 chapter_count 枚举）**、**GAP-038（D/E-P2 换源错误文案直出 `invalid input:`/`book not found:`/detail_key）**、**GAP-039（B/D-P2 换源后旧章节缓存孤儿且「删除已下载章节」无后端）** 与 OBS-027～028，详见 §8.7 与 `13_vs11_audit.md`；VS-05/06/07/08/09/10/11 均待主机 B 复核、暂不判 A；因另一台主机仍不可用，主机 A 继续下一片 **VS-12 书架管理**静态/轻量初检（基于 `task/vs11-audit-a @ 34d93f0` 建 `task/vs12-audit-a`，叠加核对当前书架页 VS-17 分组/编辑态/拖拽/信息/书架换源与 `XY-IMPL-046` Phase 2 视觉）：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、fmt/两门禁 0/0、临时探针 1/0（源码已删）、schema v11；新增 **GAP-040（D+UI+E-P2 最新原型“移出保留本地文件/进度缓存”与硬删级联进度书签冲突 + 删除后章节缓存孤儿）**、**GAP-041（D+UI-P2 搜索 query 非空时「收起」无效）**、**GAP-042（D+UI-P2 置顶卡仍可拖拽/落点并报 `invalid input:`）**、**GAP-043（D+E-P2 书架错误文案直出英文前缀/内部 ID）**、**GAP-044（D+UI-P2 删除二次确认遮罩缺指针拦截可穿透）**、**GAP-045（D+UI-P2 空自定义分组误套书架全局空态文案）** 与 OBS-029～030，详见 §8.8 与 `14_vs12_audit.md`；VS-13 本地导入与添加 URL 主机 A 初检完成（基于 `task/vs12-audit-a @ 8305bac`，`task/vs13-audit-a`；`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 **GAP-046（D+E-P1 UI 线程同步执行导入/URL 网络发现）**、**GAP-047（D+E-P2 导入错误直出英文前缀/OS 错误/示例 URL）**、**GAP-048（D+UI-P2 成功提示残留与错误条并存）**、**GAP-049（D+B-P2 URL 重导更新目录后进度/书签 chapter_id 被置空）**、**GAP-050（D+B+UI-P2 卷规则 is_volume 卷条打开空白页/章数不一致）**、**GAP-051（D+B-P2 同文件路径变体重复建书）**、**GAP-052（D+UI+E-P2 独立页「导入 / URL」与最新原型「添加本地书籍」模态不一致）**、**GAP-053（D+B+UI-P2 未按原型归入文学优先分组）**、OBS-031～032，详见 §8.9 与 `15_vs13_audit.md`；VS-05～VS-13 均待主机 B 复核、暂不判 A）；2026-12-28 VS-15 导出与诊断主机 A 初检完成（基于 `task/vs13-audit-a @ 91ad38d` 建 `task/vs15-audit-a`；`n_export_diagnostics` 3/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11；新增 GAP-054～056/OBS-033，VS-15 暂不判 A，详见 §8.10）；2026-12-28 主机 A 继续 VS-16 发现页静态/轻量初检（基于 `task/vs15-audit-a @ bbd1ded` 建 `task/vs16-audit-a`；`o_explore` 6/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；**GAP-012** 移交项确认仍存在；新增 **GAP-057～062** 均 P2 与 OBS-034～036，VS-16 暂不判 A，详见 §8.11）；2026-12-28 主机 A 继续 VS-17 书架分组与编辑态只读初检（基于 `task/vs16-audit-a @ 14c1c3c` 建 `task/vs17-audit-a`；`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 **GAP-063～067** 均 P2 与 OBS-037～039，VS-17 暂不判 A，详见 §8.12）；2026-12-28 主机 A 继续 VS-18 缓存查看与维护补全只读初检（基于 `task/vs17-audit-a @ e9e8a70` 建 `task/vs18-audit-a`；`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 **GAP-068～071** 均 P2 与 OBS-040～042，VS-18 暂不判 A，详见 §8.13）；2026-12-28 主机 A 继续 VS-19 应用外观基础设置只读初检（基于 `task/vs18-audit-a @ 68520ef` 建 `task/vs19-audit-a`；`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；新增 **GAP-074～076** 均 P2 与 OBS-043～044，编号避让 `main` 已占 GAP-072/073，VS-19 暂不判 A，详见 §8.14）；2026-12-28 主机 A 继续 VS-21 词典查词只读初检（基于 `task/vs19-audit-a @ 8e679fd` 建 `task/vs21-audit-a`；`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；新增 **GAP-077（D+UI-P2 词典浮层面板空白区点击穿透关闭）**、**GAP-078（D+E-P2 查词后台任务不可取消，关闭/重试/换词遗留任务占用 4 worker AsyncTasks）**、**GAP-079（D+E-P2 非 RuleFailed 错误直拼 `查词失败：{other}` 泄漏英文/SQLite 细节）** 与 OBS-045～048（最新原型词典浮层拼音/生词本/收起/本地词库/鼠标选中 vs 候选 A 长按+操作条+规则六态；滚动选区滚出后操作条固定左上；XY-SPEC-003/XY-IMPL-026 文档滞后与「不做在线词典」术语歧义；忽略 tasks.spawn 返回值队列满永久 loading）；VS-21 暂不判 A，详见 §8.15；2026-12-28 VS-06 主机 B 复核完成（`task/vs06-audit-b @ c16ddf8`，36 张截图）：GAP-016/017 与 OBS-012/013/014 全部确认，新增 GAP-080/081，原 OBS-013 升级 GAP-082，VS-06 暂不判 A，详见 §8.16。 |
| 适用基线 | 排查阶段 0 与 VS-01/VS-02 证据基于 `main 2274661`（代码等价 `61f9e3a`：`apps/reader-desktop`、`apps/xy-doctor`、11 个 `xy-reader-*` crate；schema v11）；GAP-001 修复后 `main` 为 `6c6eac7`；阶段 2 VS-03 初检基于 `main bb9ba88`，GAP-005/006/007 修复基于 `main 540aea0` 并已合入（`XY-IMPL-059`）；2026-12-27 `main 797b3e8`（VS-03 三项暂停与文档一致性同步）；VS-04 初检基于 `797b3e8`（`task/vs04-audit-a` @ `7dc118d`），主机 B 复核基于 `7dc118d`（`task/vs04-audit-b` @ `844fdca`）；两分支已在独立干净集成工作树快进合入 `main` 并回填双主机结论；VS-04 修复方案基于 `main 2c75a84`（`XY-PLAN-019`）；VS-04 已由 `XY-IMPL-060` 修复关闭并判 A，最终基线 `main 2091113`；VS-05 初检基于 `main 2091113`（`task/vs05-audit-a`，仅文档/证据，待 host-b 复核）；VS-06 初检基于 `task/vs05-audit-a @ 5fa9943`（`task/vs06-audit-a`，仅文档/证据，待 host-b 复核）；VS-07 初检基于 `task/vs06-audit-a @ daed518`（`task/vs07-audit-a`，仅文档/证据，合并核对 VS-14/VS-20/Phase 1 首页，待 host-b 复核）；VS-08 初检基于 `task/vs07-audit-a @ 6d344e9`（`task/vs08-audit-a`，仅文档/证据，待 host-b 复核）；VS-09 初检基于 `task/vs08-audit-a @ 10a7d4f`（`task/vs09-audit-a`，仅文档/证据，待 host-b 复核）；VS-10 初检基于 `task/vs09-audit-a @ c73b24c`（`task/vs10-audit-a`，仅文档/证据，待 host-b 复核）；VS-11 初检基于 `task/vs10-audit-a @ 5009d83`（`task/vs11-audit-a`，仅文档/证据，待 host-b 复核）；VS-12 初检基于 `task/vs11-audit-a @ 34d93f0`（`task/vs12-audit-a`，仅文档/证据，待 host-b 复核）；VS-13 初检基于 `task/vs12-audit-a @ 8305bac`（`task/vs13-audit-a`，仅文档/证据，待 host-b 复核）；VS-15 导出与诊断初检基于 `task/vs13-audit-a @ 91ad38d`（`task/vs15-audit-a` 独立工作树，只改审计文档/证据）；VS-16 发现页初检基于 `task/vs15-audit-a @ bbd1ded`（`task/vs16-audit-a` 独立工作树，只改审计文档/证据，待 host-b 复核）；VS-17 书架分组与编辑态初检基于 `task/vs16-audit-a @ 14c1c3c`（`task/vs17-audit-a` 独立工作树，只改审计文档/证据，待 host-b 复核）；VS-18 缓存查看与维护补全初检基于 `task/vs17-audit-a @ e9e8a70`（`task/vs18-audit-a` 独立工作树，只改审计文档/证据，待 host-b 复核）；VS-19 应用外观基础设置初检基于 `task/vs18-audit-a @ 68520ef`（`task/vs19-audit-a` 独立工作树，只改审计文档/证据，待 host-b 复核）；VS-21 词典查词初检基于 `task/vs19-audit-a @ 8e679fd`（`task/vs21-audit-a` 独立工作树，只改审计文档/证据，待 host-b 复核）；VS-06 主机 B 复核基于 `task/vs06-audit-a @ daed518` 建 `task/vs06-audit-b @ c16ddf8`（仅新增 `remote-vs06-b*` 证据，已合入审计链）。 |
| 直接依据 | `XY-ARCH-006`、`XY-OVERVIEW-001`、`XY-SPEC-003/004`、`XY-DESIGN-004/005/006`、`XY-IMPL-001`～`026`、`XY-IMPL-040`～`057`、`XY-PLAN-016`、`XY-PLAN-015` |
| 关联计划 | `XY-PLAN-014`（M5 收口现状）、`XY-PLAN-015`（排版/滚动/字体）、`XY-PLAN-016`（UI 按整合原型改造） |
| 排查起点 | **VS-01 阅读续读**（`XY-ARCH-006`、`XY-IMPL-001 v1.2`） |

---

## 1. 目标与原则

### 1.1 目标

从第一个垂直切片 **VS-01 阅读续读** 开始，按 VS-01～VS-21 顺序逐条复核各切片在**当前 `main 61f9e3a` 基线**上是否仍真实闭环；再逐项核对 UI 改造新增或改动的页面、浮层、控件、回调和 Binder 是否有真实后端链路支撑，最终形成可追溯的 A–E 状态矩阵、缺口清单、证据索引与整改批次。

本次排查解决的是一件事：**区分“原切片已完成但当前基线证据/路径已变化”“UI 改造新增但后端未接通”“本来只是合法本地状态/已知能力边界”三类情况，避免只按页面或旧实现记录误判。**

### 1.2 基本原则

1. **只读排查**：先不改业务代码、不改 UI 视觉、不改数据库 schema、不修改已冻结的规范文档；只新增排查方案、矩阵、证据与最终报告。整改在用户确认优先级后另起任务。
2. **当前基线唯一**：以远端 `main 61f9e3a` 为唯一代码与文档基线。旧工作区本地 P015 提交不是本轮基线；当前壳路径为 `apps/reader-desktop`，旧文档中的 `apps/reader-slice` 只作历史记录，不因路径旧名判缺失。
3. **不从 UI 页面倒推代替切片复核**：先确认 VS-01～VS-21 的切片契约、用例、端口、存储与测试现状，再检查 UI 改造增量；不把原切片遗留问题误归为本次 UI 改造问题。
4. **不重做实现、不盲目全量重跑**：已存在的测试与证据先核对是否覆盖当前代码路径；只有证据失效、代码在证据提交后发生变化、或缺少失败/持久化证据时才补最小针对性验证。
5. **不伪造结论**：环境受限（无显示、无 Android NDK、无私有语料、无托管 CI）必须单独登记，不能用静态检查代替运行结论。
6. **合法边界不判缺陷**：文档已登记的“仅会话内、只读汇总、暂不可用、基础子集、测试夹具、环境受限”等，需核对 UI 是否诚实提示、是否伪造，再按 B/C/E 判定，不直接归为 D。

---

## 2. 基线、输入与排查边界

### 2.1 基线

- 代码基线：远端 `main` = `61f9e3a`（M5-6 已完成并推送；`apps/reader-desktop`、`apps/xy-doctor`；11 个 `xy-reader-*` crate；schema v11 无 `0012+`）。
- UI 现状：`XY-PLAN-016` Phase 0–7 已完成并收口（`XY-IMPL-040`～`052`）；排版滚动/字体由 `XY-PLAN-015` Phase 0–8 与 `XY-IMPL-053/054` 记录，已随 M5-4 迁入新 crate。
- 事实口径：`XY-OVERVIEW-001 v1.7` 记录 VS-01～VS-21 全部完成；该记录作为**待复核声明**，不代表当前每个端到端链路的证据仍有效。

### 2.2 文档输入

- 架构/契约：`XY-ARCH-005/006/007/008/009/010/011`、`XY-SPEC-002 v0.3`、`XY-SPEC-003 v1.5`、`XY-SPEC-004`、`XY-SPEC-006/007`
- 设计/原型：`XY-DESIGN-004/005/006`、`docs/design/ui-prototype-paper-ink-integrated-v1.html`
- 垂直切片：`XY-OVERVIEW-001 v1.7`、`XY-IMPL-001`～`026`（VS-01～VS-21；VS-01 采用 v1.2）
- UI 改造：`XY-PLAN-016`、`XY-IMPL-040`～`052`（重点 `041` 页面数据边界、`044` 换源、`045`～`050` 各 Phase、`051` 三浮层、`052` 回归收口）
- 排版/滚动/字体：`XY-PLAN-015`、`XY-IMPL-053/054`、`XY-SPEC-002 v0.3`、`XY-DESIGN-006` 补充 7
- M5 结构与路径变化：`XY-IMPL-055/056/057`、`XY-PLAN-014`；旧路径/旧证据按迁移记录核对，不直接判缺失

### 2.3 本轮不做

- 不重新实现任何切片，不回滚代码或 UI 改造，不重写 M5 迁移。
- 不改 UI 视觉，不新增功能、页面、Route/Overlay 或数据库迁移。
- 不在本方案中执行整改；排查结果确认后另列修复批次，由用户决定优先级。
- 不把 M5-7、`XY-PLAN-009` R-1～R-7、Android 新壳、Windows 实机验收并入本排查；仅在发现与 UI 后端闭环直接相关的证据缺口时登记并建议归属。

---

## 3. 排查对象

### 3.1 垂直切片清单（主登记顺序）

按 VS 编号逐条登记；实际执行可按依赖分批，但矩阵与证据编号以切片为主键，避免同一问题重复归属。

| 切片 | 名称 | 实现记录 | 复核状态 |
|---|---|---|---|
| VS-01 | 阅读续读 | `XY-IMPL-001 v1.2`（设计 `XY-ARCH-006`） | 已校准（host-b 实测通过） |
| VS-02 | 基础阅读设置 | `XY-IMPL-002` | 已校准（主链路 host-b 实测通过，GAP-001 已修复关闭） |
| VS-03 | 书源就绪 | `XY-IMPL-003` | A（GAP-005/006/007 已修复关闭） |
| VS-04 | 找书加书架 | `XY-IMPL-004` | A（GAP-008～011 + OBS-008 + N1～N3 已修复关闭，`XY-IMPL-060`） |
| VS-05 | 订阅阅读 | `XY-IMPL-005` | 主机 A 初检完成·待 host-b 复核（GAP-013 P1、GAP-014 P2、GAP-015 D/UI-P2 待确认；暂不判 A） |
| VS-06 | 基础维护 | `XY-IMPL-007` | 主机 A 初检完成·待 host-b 复核（GAP-016 D/E-P2、GAP-017 D/UI-P2；叠加 VS-15/18/19 维护页增量；暂不判 A） |
| VS-07 | 统计与首页续读 | `XY-IMPL-008` | 主机 A 初检完成·待 host-b 复核（GAP-018/019/020/021 + OBS-015～018；暂不判 A） |
| VS-08 | 书签 | `XY-IMPL-009` | 主机 A 初检完成·待 host-b 复核（GAP-022/023/024 + OBS-019/020；暂不判 A） |
| VS-09 | 规则管理 | `XY-IMPL-010` | 主机 A 初检完成·待 host-b 复核（GAP-025 B/D-P2、GAP-026 D/E-P2、GAP-027/028/029 D/UI-P2 + OBS-021～023；暂不判 A） |
| VS-10 | 替换净化应用 | `XY-IMPL-011` | 主机 A 初检完成·待主机 B 复核（GAP-030 D+B-P2、GAP-031 D+B-P2、GAP-032 B+D-P2、GAP-033 D+E-P2、GAP-034 D/UI-P2；暂不判 A） |
| VS-11 | 换源 | `XY-IMPL-012` + `XY-IMPL-044` | 主机 A 初检完成·待主机 B 复核（GAP-035 D/UI-P2、GAP-036 D/UI+E-P2、GAP-037 D-P2、GAP-038 D/E-P2、GAP-039 B/D-P2；暂不判 A） |
| VS-12 | 书架管理 | `XY-IMPL-013` | 主机 A 初检完成·待 host-b 复核（`task/vs12-audit-a`；GAP-040～045；暂不判 A） |
| VS-13 | 本地导入与添加URL | `XY-IMPL-014` | 主机 A 初检完成·待 host-b 复核（`task/vs13-audit-a`；GAP-046 P1、GAP-047～053 P2、OBS-031～032；暂不判 A） |
| VS-14 | 首页补全 | `XY-IMPL-015` | 随 VS-07 综合初检完成·待 host-b 复核（暂不判 A） |
| VS-15 | 导出与诊断 | `XY-IMPL-016` | 主机 A 初检完成·待 host-b 复核（`task/vs15-audit-a`；GAP-054/055/056 均 P2、OBS-033；暂不判 A） |
| VS-16 | 发现页 | `XY-IMPL-021` | 主机 A 初检完成·待 host-b 复核（`task/vs16-audit-a`；GAP-012 确认仍存在+新增 GAP-057～062 均 P2、OBS-034～036；暂不判 A） |
| VS-17 | 书架分组与编辑态 | `XY-IMPL-022` | 主机 A 初检完成·待 host-b 复核（`task/vs17-audit-a`；GAP-063～067 均 P2、OBS-037～039；暂不判 A） |
| VS-18 | 缓存查看与维护补全 | `XY-IMPL-023` + `XY-IMPL-051` | 主机 A 初检完成·待 host-b 复核（`task/vs18-audit-a`；GAP-068～071 均 P2、OBS-040～042；暂不判 A） |
| VS-19 | 应用外观基础设置 | `XY-IMPL-024` | 主机 A 初检完成·待 host-b 复核（`task/vs19-audit-a`；GAP-074～076 均 P2、OBS-043～044；暂不判 A） |
| VS-20 | 首页补缺 | `XY-IMPL-025` | 随 VS-07 综合初检完成·待 host-b 复核（暂不判 A） |
| VS-21 | 词典查词 | `XY-IMPL-026` | 主机 A 初检完成·待 host-b 复核（`task/vs21-audit-a`；GAP-077～079 均 P2、OBS-045～048；暂不判 A） |

辅助记录：`XY-IMPL-006`（已完成切片结构整理）、`XY-IMPL-017`～`020`、`XY-IMPL-031/032`（UI 在线接口异步化）、`XY-IMPL-027`～`030`（真实源接入 P1～P4）。

### 3.2 UI 改造增量（叠加层）

1. `XY-PLAN-016` Phase 0–7：壳与导航、书架、发现、订阅、书源管理、阅读设置拆分、阅读三浮层、全量回归。
2. `XY-IMPL-044` 换源弹层完整交互（含会话级菜单/选项/分组状态与逐条校验）。
3. `XY-IMPL-051` 三浮层：搜索本书、离线缓存、阅读日志。
4. `XY-IMPL-050` 阅读设置五子页、字体详情/下载/导入/删除、排版控件、繁简、主题、翻页模式。
5. `XY-IMPL-053/054` 滚动模式（`ReaderUi` 4 属性/4 回调）与字体/排版 Phase 8 收口。
6. 所有新增或变更的 Route、Overlay、`ReaderUi` 属性/回调及对应 Binder。

---

## 4. 判定标准、严重级与追溯链

### 4.1 状态判定

| 状态 | 定义 | 证据要求 |
|---|---|---|
| **A 已闭环** | 入口/UI 控件 → Binder → 用例/端口 → Store/平台 → 返回投影真实接通，行为正确 | 当前基线代码路径 + 针对性测试/运行证据 |
| **B 合法本地状态** | 纯 UI 临时状态（打开/关闭、悬停、预选、拖拽预览、当前子页等），或文档明确规定的会话内/本地状态 | 指向具体文档条款或 UI 状态语义说明 |
| **C 已知能力边界** | 文档已登记的只读汇总、当前章限制、暂不可用、基础子集、测试夹具、环境受限等；UI 如实提示且无伪造 | 文档登记位置 + UI 提示/降级行为证据；若属 1.0 范围缺口另标后续批次 |
| **D 后端缺口/假闭环** | 空回调、仅 toast、仅改本地字段、写死假数据、写入未落库、失败吞错、异步过期结果未丢弃、入口不可达等 | 代码位置、复现步骤、预期与实测差异 |
| **E 文档/证据偏差** | 文档路径/条款过期、实现与文档冲突、Route/Overlay/契约未登记、旧证据不能覆盖当前基线、完成口径不一致 | 文档位置、当前实现/提交号、差异说明 |

### 4.2 严重级

- **P0**：核心阅读/数据链路中断、数据丢失、崩溃、关键入口不可达、持久化损坏。
- **P1**：普通功能缺口、契约不一致、关键交互无真实后端、可复现的错误状态处理缺失。
- **P2**：文案/空态/布局非关键偏差、文档路径或证据过期、测试覆盖缺口。

### 4.3 单项五层追溯

每个检查项按以下顺序记录，不得跳层直接凭标签判断：

1. **文档要求**：切片/计划/规范/实施记录中的验收项与边界。
2. **UI 控件/回调**：页面/浮层/属性/callback/Route/Overlay。
3. **Binder/导航**：`ui.on_*`、投影映射、事件路由、错误提示、代次处理。
4. **用例/端口/存储**：Host/App 用例、端口调用、Store/文件写入、平台能力。
5. **运行证据**：测试命令与结果、DB/配置前后状态、日志或截图。

---

## 5. 执行阶段

### 阶段 0：基线冻结与矩阵准备

**任务**
- 固定 `main 61f9e3a`；核对 `apps/reader-desktop`、`apps/xy-doctor`、`crates/xy-reader-*` 当前结构。
- 收集 21 个切片记录、UI 实施记录、契约/设计文档与历史证据目录。
- 建立索引：列出每个切片的验收项、当前代码路径、测试目标、历史证据位置、关联 UI 页面/浮层。
- 脚本化提取（只读）：
  - `.slint` 的页面/组件、callback、属性、开关状态；
  - Rust 中 `ui.on_*`、Route/Overlay 枚举与导航归一化；
  - `xy-reader-app` 端口/用例边界、`xy-reader-store` 持久化入口；
  - 现有测试目标与证据文件清单。
- 建两张主表（建议落证据目录，Markdown 可附 CSV）：
  - **切片基线矩阵**：`切片 | 验收要求 | 原实现记录 | 当前代码路径 | Binder/用例/端口/存储 | 测试/证据 | 状态 | 差异/根因`
  - **UI 增量矩阵**：`UI 页面/浮层/控件 | 文档依据 | 回调 | Binder | 后端链路 | 证据 | 状态 | 差异`

**出口**
- 基线、路径、文档版本和矩阵模板固定；旧路径/迁移项有对照表。

### 阶段 1：VS-01 校准试点

**任务**
- 深查 **VS-01 阅读续读**（`XY-ARCH-006` + `XY-IMPL-001 v1.2`），至少覆盖：
  - 书籍/目录/章节加载与继续阅读入口；
  - 进度保存/恢复、锚点恢复；
  - 失败保留旧状态、清缓存/重新打开、缺失章节/失败场景；
  - Core/Platform/Data→App/Host→UI 的真实链路；
  - M5-4～M5-6 后代码路径变化是否导致旧证据失效；
  - UI 改造后对应控件/回调是否仍落到真实用例/存储。
- 用 **VS-02 基础阅读设置** 复核设置持久化、即时重排、失败处理和 UI 设置面板链路，校准判定口径。

**出口**
- 产出一份完整样例行（含文档→UI→Binder→用例/存储→证据）；
- 校准 A–E 状态、P0–P2 严重级、证据格式；确认无误后批量推进。

### 阶段 2：VS-02～VS-21 逐切片复核

每个切片按固定步骤进行：

1. 提取原实现记录的验收标准、范围边界与已知遗留。
2. 对照当前 `main` 定位真实代码与测试；旧路径改名只记迁移对照。
3. 逐条核对端到端链路与失败/空态/持久化行为。
4. 检查边界条款是否被 UI 诚实呈现、是否被误当缺陷或漏登记。
5. 判断历史测试证据是否仍覆盖当前代码；不覆盖时补最小测试或标为“证据缺口”。
6. 写入矩阵并标注 A–E + P0/P1/P2 + 建议归属（主责主机/整改批次）。

**重点边界（按文档核实，不凭印象）**
- VS-18 缓存范围（`content_cache_entries` + Blob、`Other` 未知类型仅展示不单清、无配额/淘汰）；
- VS-19 外观基础子集、系统主题降级、封面仅本地路径/`file://`；
- VS-20 本地日期偏移检查点、不监听运行中时区/午夜事件；
- VS-21 字符级选区、夹具/真实词典规则边界、结果区滚动与 `≤640px` 未实测；
- UI Phase 6B 搜索仅当前章原文、缓存只读汇总、日志会话内不落库、重新分段暂不可用。

### 阶段 3：UI 改造增量专项追溯

- 对 `XY-PLAN-016` Phase 0–7 与 `XY-IMPL-044/050/051/053` 新增/变更的每个 UI callback、属性、Route、Overlay 建立逐项链路。
- 对没有明确切片归属的 UI 增量，登记为“UI 专项项”，标明是否已有后端能力或属合法边界。
- 检查架构与 UI 硬约束：
  - 页面不直读 Feature/Host，Binder 薄且不吞错；
  - token 单一来源，`app.slint` 行数门禁（当前 741，上限 760）；
  - 新增 Route/Overlay 已在 `XY-ARCH-008`、`XY-SPEC-003` 登记；
  - 异步重任务不阻塞主线程，过期结果按代次丢弃；
  - 无 `let _ =` 类吞错、无生产写死演示数据、无伪造成功态。
- 核对 `XY-IMPL-041` 页面数据边界项与 `XY-IMPL-052 §5` 已知边界。

### 阶段 4：动态与持久化验证

只对静态检查无法确认、或证据缺失/失效的项补测：

**当前 4 GiB 主机**
- `xy-reader-app`、`xy-reader-store`、`xy-reader-model` 等轻量测试；
- 失败保留、写库失败/权限异常（必要时 `nobody` 复验）、重启恢复、异步代次相关单测；
- 必要时 `cargo check --tests`，避免完整桌面壳构建 OOM。

**另一台 8 GiB 主机**
- `apps/reader-desktop` 完整测试、根 workspace 测试（含 `xy-reader-local`、`xy-doctor`）、构建与 fmt；
- 真实桌面壳的 UI 交互联动验证：三浮层、滚动模式、字体下载/导入/删除、换源逐条校验、订阅动态分类/舞台、书源校验/导入、设置维护/备份恢复/清缓存/诊断、空态/错误态；
- 每个模块留存操作步骤、测试/日志、持久化前后数据或截图索引（不伪造）。

**门禁与结构**
- `python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、schema v11 无 `0012+`、旧 `xy-*` 边 0、平台外 `cfg(target_os)` 检查；
- 受限项（缺显示/NDK/私有语料/托管 CI）单独登记，不冒充通过。

### 阶段 5：汇总、分类与整改清单

- 汇总矩阵与差异，按根因分类：
  1. 真缺后端 / 假闭环（D）；
  2. 合法本地状态（B）；
  3. 已知能力边界（C）；
  4. 文档/证据过期或冲突（E）；
  5. 仅缺测试/运行证据；
  6. 范围外/后续计划。
- 输出最终报告和整改批次建议，按 P0/P1/P2 排序，列文件范围、验收标准、建议主机、依赖关系。
- **等待用户确认整改优先级后再修改代码；不在排查阶段顺手修复。**

---

## 6. 主机分工（2026-12-28 合并为单轨执行）

> 用户决定将两台主机任务合并、简化流程并降低往返成本：取消“每片必须 A 初检 + B 复核”的双轨串行；改为**单轨综合只读审计 + 大内存任务集中补证**。

| 工作包 | 内容 | 默认执行主机 | 说明 |
|---|---|---|---|
| M1 单轨只读审计 | 切片/UI 增量五层静态追溯、规范/原型核对、源码确认、`xy-reader-app/store/model/rule` 定向单测或单 test target、临时探针（用完删除）、缺口/观察登记与文档同步 | **当前 4 GiB 主机** | 一次审计直接形成完整结论；不再为同一片强制拆 A/B 两份重复报告 |
| M2 大内存集中补证 | 桌面壳 `cargo build/test`（Slint 大 crate）、根 workspace 全量测试、Xvfb+openbox 真实 UI 交互截图/DB 快照、Android/并发压测 | **≥8 GiB 主机或后续批量补证** | 不阻塞 M1 队列；按片累积为 `待大内存补证清单`，有资源时集中一次跑完并回传 `remote-*-heavy*` / `remote-stage3-b*` |
| M3 收口/合并/发布 | 证据核验、缺口分级、索引/README/总览同步、独立干净工作树集成、`task/*` 推送 | **当前 4 GiB 主机** | 仍是唯一集成方；主工作区不直接 merge/rebase，不推 `main`、不 force |

**大内存任务执行策略**
- 任务分级：静态/文档/门禁/单测/单 test target/小探针为轻量；桌面壳构建与测试、根 workspace 全量、真实 UI 为重型。重型任务在 4 GiB 主机默认跳过并登记“受限待补”，不反复重试。
- 运行预算：重型任务须在 ≥8 GiB 主机、至少 6 GiB 可用内存下执行；4 GiB 主机连续编译峰值 >2.5 GiB 或可用内存 <300 MiB 即停止并保留日志，不拖垮主机。
- 串行与复用：同一时刻只跑一个 cargo/rustc；全部 `--offline -j 1`、`--test-threads=1`；共享 `CARGO_TARGET_DIR`，优先单 test target/`--lib`，不并行构建；需要降内存时使用 `CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_CODEGEN_UNITS=1`、`CARGO_PROFILE_DEV_DEBUG=0`。
- 回传简化：M1 分支只新增审计报告/日志/证据（`remote-*-b*` 或 `host-a/*` 沿用），由 M3 直接合入当前审计链并同步文档；重型补证使用累计清单而非每片单独等待主机 B。
- 仍在排查阶段只读、不改业务代码/UI/schema/依赖/迁移；暂停项 OBS-003/OBS-004②/GAP-004 与移交项 GAP-012 不混入。

---

## 7. 交付物

### 7.1 证据目录

建议新建 `docs/test/evidence/ui-backend-audit-20261227/`：

| 文件/目录 | 内容 |
|---|---|
| `00_baseline_and_sources.md` | 基线、文档版本、路径迁移对照、环境与主机能力 |
| `01_slice_audit_matrix.md`（可附 CSV） | VS-01～VS-21 逐项矩阵、A–E/P0–P2、证据索引 |
| `02_ui_delta_matrix.md` | UI 改造增量页面/浮层/回调→Binder→后端矩阵 |
| `03_gap_register.md` | D/E/证据缺口清单、复现步骤、根因分类、建议批次 |
| `04_evidence_index.md` | 测试命令/结果、日志、DB/配置前后、截图/构建记录索引 |
| `host-a/`、`host-b/` | 两台主机原始命令输出与补充证据 |

### 7.2 最终报告

- 排查报告写入 `docs/engineering/`（建议归入现有 `XY-AUDIT-*` 体系；落库前核对总索引确认编号，不自行占用已存在编号）。
- 报告至少包含：执行摘要、基线、21 切片结果表、UI 增量结果表、D/E 问题清单、环境受限项、整改建议批次、总索引/README 更新记录。

### 7.3 退出标准

- VS-01～VS-21 均有明确 A–E 状态与证据索引，无“待查”悬空项；
- `XY-PLAN-016` Phase 0–7、`XY-IMPL-044/050/051/053` 的 UI 增量全部映射到切片或单列专项；
- 所有 D 项与 P0/P1 项有代码位置、复现步骤、预期/实测差异与建议；
- 所有 E 项有文档/提交号对照和修正建议；
- 门禁、测试、运行证据为真实结果，受限项如实登记；
- 用户确认整改优先级前，未修改业务代码与冻结文档。

---

## 8. 建议执行顺序

1. **当前主机**：阶段 0 建基线矩阵 → VS-01/VS-02 校准试点。
2. **另一台主机并行**：准备完整桌面壳/全量测试环境，按校准后的矩阵开始 B1，并可先行准备 B2 高风险模块验证脚本（三浮层、滚动、字体、订阅、书源、设置维护）。
3. **当前主机**：分依赖批次推进 VS-03～VS-21 静态与轻量测试；另一台同步回传运行证据。
4. **当前主机**：汇总分类、输出报告与整改批次，交用户确认优先级后再进入整改。

---

## 8.1 状态同步补充（2026-12-27 VS-05 主机 A 初检）

- 基线 `main 2091113`，工作树 `/home/user/Doubao/chats/38461405970773506-vs05-audit-a-20261227`，分支 `task/vs05-audit-a`（仅新增审计文档/证据，不改业务代码/UI/schema/依赖）。
- 新增 `07_vs05_audit.md` 并同步 `01_slice_audit_matrix.md §3.3`、`02_ui_delta_matrix.md §1.3`、`03_gap_register.md`、`04_evidence_index.md §14`。
- 初检结果：`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0、`xy-reader-net feed_fetch` 4/0、fmt/两门禁 0/0；临时只读探针 1/0（源码已删）输出 `host-a/vs05_probe.txt`。
- 新增：**GAP-013（D-P1，文章手动标记已读无效且虚假成功、单页文章不可达）**、**GAP-014（D/E-P2，订阅错误文案英文前缀/内部细节并写入 `last_update_error`）**、**GAP-015（D/UI-P2，添加成功不关闭弹窗/不选中新源/筛选可能隐藏新源，待 host-b 真实 UI 确认）**；观察 OBS-009（弹窗文案与真实能力不符）、OBS-010（Alt+Right 前进恢复 16/17 丢 article_id）、OBS-011（源行 state 仅可访问标签，失败原因重进不可见）；C 边界见 `07_vs05_audit.md §5`。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成初检与文档；主机 B（5 vCPU/8.2 GiB）只读复核，基于 `origin/task/vs05-audit-a` 建 `task/vs05-audit-b`，仅新增 `remote-vs05-b*` 证据；提示词见 `07_vs05_audit.md §7`。
- 当前判定：**VS-05 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；未修改业务代码/UI/schema/依赖。下一片仍为 VS-06（待 VS-05 收口后推进）。

---

## 8.2 状态同步补充（2026-12-27 VS-06 主机 A 初检，另一台主机暂不可用）

- 基线/分支：基于 `task/vs05-audit-a @ 5fa9943`（`main 2091113` + VS-05 初检文档）建 `task/vs06-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs06-audit-a-20261227`；仅新增审计文档/证据，不改业务代码/UI/schema/依赖。
- 新增 `08_vs06_audit.md` 并同步 `01_slice_audit_matrix.md §3.4`、`02_ui_delta_matrix.md §1.4`、`03_gap_register.md`、`04_evidence_index.md §15`。覆盖 `XY-IMPL-007` 基础维护并叠加 `XY-IMPL-016` 诊断导出、`XY-IMPL-023` 缓存概览/分类清理、`XY-IMPL-024` 应用外观基础设置与最新整合原型账户菜单对应入口。
- 初检结果：`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs06_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`。
- 新增缺口：**GAP-016（D/E-P2，维护页错误文案直出 `invalid input:`/`chapter content unavailable:`/`storage error:`、OS 错误、缓存 key 与本地绝对路径；Binder 导出回调覆盖安全投影）**、**GAP-017（D/UI-P2，关闭维护页无条件 `cancel_restore()` 致重进备份区显示虚假「已取消恢复」，瞬态消息跨进页残留）**；观察 OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡 104px 高度偏紧，按钮贴底待 host-b 真实 UI 确认）、OBS-014（备份无清理、每次进页同步解析全部备份文件）；C 边界见 `08_vs06_audit.md §5`。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成初检与文档；主机 B（5 vCPU/8.2 GiB，待恢复）先按 `07_vs05_audit.md §7` 完成 VS-05 只读复核（`task/vs05-audit-b`），再按 `08_vs06_audit.md §7` 完成 VS-06 只读复核（基于 `origin/task/vs06-audit-a` 建 `task/vs06-audit-b`，仅新增 `remote-vs06-b*` 证据）。
- 当前判定：**VS-05 / VS-06 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-04 保持 A，VS-03 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16。

---

## 8.3 状态同步补充（2026-12-27 VS-07 主机 A 初检，另一台主机仍不可用）

- 基线/分支：基于 `task/vs06-audit-a @ daed518`（含 VS-05/VS-06 初检文档）建 `task/vs07-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs07-audit-a-20261227`；仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`。
- 新增 `09_vs07_audit.md` 并同步 `01_slice_audit_matrix.md §3.5`（VS-07/VS-14/VS-20 行）、`02_ui_delta_matrix.md §1.5`、`03_gap_register.md`、`04_evidence_index.md §16`。范围覆盖 `XY-IMPL-008` VS-07 统计与首页续读，合并核对 `XY-IMPL-015` VS-14 首页补全、`XY-IMPL-025` VS-20 首页补缺、`XY-IMPL-042/045` 与 `XY-PLAN-016` Phase 1 首页校准及最新整合原型首页（六区块、书签区块/本周等为 Phase 1 范围外 C 边界）。
- 初检结果：`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs07_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`。会话权威表+同事务汇总重建、后台结束会话、删除书不进最近、最近 3 本/记录 20 条、目标校验/持久化/进度/清除、本地日期与偏移重算、备份恢复重建、推荐源切换/刷新保旧/推荐进详情、最近续读均静态/轻量通过。
- 新增缺口：**GAP-018（D/UI-P2，探针+静态）** 首页阅读记录行按 record 下标错查仅含 recent 的 `home_book_ids` 导致同书多会话/已删书错书或越界无响应；「全部记录」`open-home-book-detail(0)` 实际打开 recent[0] 而非 records[0]；从维护页「阅读记录」入口进首页后「查看书架」经 `close-home` 回维护页。**GAP-019（D/E-P2，探针）** 首页错误文案直出 `storage error:`/`invalid input:`/`chapter content unavailable:`/`content source error:` 与源失败 `（search）`/token 细节，未走 `safe_error_text`。**GAP-020（D/E-P2，既有截图+静态）** 首页「今日一句」`HomePage.slint:557-558` 写死原型引文与《山河入卷》第二章，空数据目录仍展示，背离 `XY-PLAN-016 §1.2/§3` 与 `XY-IMPL-052 §5`。**GAP-021（D/UI-P2，探针+静态）** 单条损坏 `reading.goal` 使 `LoadReadingHome` 整体失败并清空首页本地数据；已有旧状态时清除目标不自动重载；本地聚合失败但推荐成功时 `apply_refresh_result` 无条件 `stale=false`/`any_ok=true` 掩盖过期。观察 OBS-015（目标非法输入后取消编辑校验错误残留）、OBS-016（本地日期汇总重建失败/`Host::ensure_local_date_summaries` `.ok().flatten()` 吞标记读错，与 `XY-IMPL-025 §4` 偏差）、OBS-017（推荐 `SearchBooks("")` 真源空词/部分源失败静默边界）、OBS-018（记录时长按秒/无章节显示第 0 章/`home-today` 默认文案小口径）；C 边界见 `09_vs07_audit.md §5`。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成初检与文档；主机 B（5 vCPU/8.2 GiB，待恢复）先按 `07_vs05_audit.md §7` 完成 VS-05 只读复核（`task/vs05-audit-b`），再按 `08_vs06_audit.md §7` 完成 VS-06 只读复核（`task/vs06-audit-b`），再按 `09_vs07_audit.md §7` 完成 VS-07 综合只读复核（基于 `origin/task/vs07-audit-a` 建 `task/vs07-audit-b`，仅新增 `remote-vs07-b*` 证据）。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14、VS-20 综合初检）均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；当时下一片 VS-08 待排查，由主机 A 在主机 B 恢复前继续只读初检（后续 VS-08 已初检，见 §8.4，下一片 VS-09）。

---

## 8.4 状态同步补充（2026-12-27 VS-08 主机 A 初检，另一台主机仍不可用）

- 基线/分支：基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs08-audit-a-20261227`；仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`。
- 新增 `10_vs08_audit.md` 并同步 `01_slice_audit_matrix.md §3.6`、`02_ui_delta_matrix.md §1.6`、`03_gap_register.md`、`04_evidence_index.md §17`。范围覆盖 `XY-IMPL-009` VS-08 书签（`bookmarks` 表、模型/用例、SQLite 仓储、Feature/UI、独立页/阅读抽屉/三点菜单、备份/删书级联/清缓存/换源与重导入重定位），并核对 UI 增量 `XY-IMPL-020 §7.1/§7.2`、`XY-DESIGN-006 §2.1/§2.2` 与补充 7、最新整合原型书签段落、`XY-IMPL-053` 滚动锚点口径、`XY-SPEC-001 §3`、`XY-SPEC-004 M12`。
- 初检结果：`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs08_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`；`BookmarksPage.slint=202`、`ReaderPage.slint=1489`、`bindings/bookmark.rs=259`、`features/bookmark/feature.rs=134`、`state.rs=10`、`bookmark_store.rs=117`。三点菜单添加/移除幂等、同锚点唯一、章节+偏移跳转、当前位置联动、按书排序、独立页二次确认删除/抽屉直删、重启持久化、删书级联、清缓存保留、备份往返、换源/重导入重定位均静态/轻量通过。
- 新增缺口：**GAP-022（D/UI-P2，源码+旧构建辅助 UI）** 独立书签页 `BookmarksPage.slint:44` 固定「← 书架」→ `routes.back()`；唯一业务入口为维护页功能入口，栈 `[Shelf,Maintenance,Bookmarks]` 实际返回「设置与维护」，与文案及 `open_bookmarks_view` 注释“返回回到维护页”矛盾（仅启动恢复 `[Shelf,Bookmarks]` 时回书架；与 GAP-018(c) 同族）。**GAP-023（D/UI-P2，探针+源码）** 独立页说明“全部书签按书籍与阅读位置排序”，实际 `list_bookmarks(None)` 按 `updated_at DESC, created_at DESC` 最近更新排序且跨书交错（探针 `global_order=[书A ch1, 书B ch0, 书A ch0]`、`global_matches_recent_update_order=true`），与 `XY-IMPL-009`/端口注释“最近更新排序”相反。**GAP-024（D/E-P2，探针+静态）** 书签 Feature 5 处 `error.user_message()` + Binder `bookmark.rs:83/156/255` + 阅读抽屉 `reader.rs:1882/1918` 直出错误：探针实测 `storage error: SQLITE_BUSY: database is locked`、`删除书签失败：storage error: ...`、`跳转书签失败：chapter content unavailable: content source error: simulated failure for chapter <uuid>`。观察 OBS-019（`XY-SPEC-001 §3` excerpt 模糊恢复未实现，Anchor 仅 clamp 偏移无提示）、OBS-020（独立页只清界面成功条未清 Feature.message，删除失败可能残留旧「已加入书签」）；C 边界：`偏移 N/按章节与偏移排序` 已在 `XY-IMPL-020 §7.2` 登记为不伪造第 N 屏的阶段性口径、`book_marks`/笔记/备注编辑/搜索/云同步范围外、抽屉直删无确认符合设计规范、首页书签区块属 VS-07 已登记后续数据切片、锚点唯一性仅用例层保证；详见 `10_vs08_audit.md §5`。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成初检与文档、旧构建辅助 UI 预观察（`host-a/vs08_prescreen_*`，已注明非正式复核）；主机 B（5 vCPU/8.2 GiB，待恢复）先按 `07_vs05_audit.md §7` 完成 VS-05 只读复核（`task/vs05-audit-b`），再按 `08_vs06_audit.md §7` 完成 VS-06 只读复核（`task/vs06-audit-b`），再按 `09_vs07_audit.md §7` 完成 VS-07 综合只读复核（`task/vs07-audit-b`），再按 `10_vs08_audit.md §7` 完成 VS-08 只读复核（基于 `origin/task/vs08-audit-a` 建 `task/vs08-audit-b`，仅新增 `remote-vs08-b*` 证据、当前基线构建真实 UI 截图/测试，不修代码不改 main）。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14/VS-20 综合初检）/ VS-08 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；下一片 VS-09 待排查（若另一台主机仍不可用，主机 A 继续只读初检）。

---

## 8.5 状态同步补充（2026-12-27 VS-09 主机 A 初检，另一台主机仍不可用）

- 基线/分支：基于 `task/vs08-audit-a @ 10a7d4f` 建 `task/vs09-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs09-audit-a-20261227`；仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`。
- 新增 `11_vs09_audit.md` 并同步 `01_slice_audit_matrix.md §3.8`、`02_ui_delta_matrix.md §1.7`、`03_gap_register.md`、`04_evidence_index.md §18`。范围覆盖 `XY-IMPL-010` VS-09 规则管理（`replace_rules`/`txt_toc_rules`/`dict_rules` 三表、`0008_create_rules`、模型/用例/SQLite 仓储、Feature/UI、维护页三入口与账户菜单、备份/清缓存/下游规则应用接线），并核对 `XY-IMPL-020 §7.3/§10`、`XY-DESIGN-004/005/006`、`XY-PLAN-016` 与最新整合原型规则管理段落。
- 初检结果：`h_rules` 3/0；`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0（关联合计 8/0）；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，输出 `host-a/vs09_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`；`RulePage.slint=539`、`bindings/rule.rs=541`、`features/rule/feature.rs=203`、`state.rs=12`、`rule_store.rs=335`、`model/source/rule.rs=191`。三分类 CRUD/排序/启停/删除、空名称/模式/作用域/超时/TXT 章节或卷名/词典 URL 校验、词典唯一（新增路径）、清缓存保留、备份往返、不影响阅读均静态/轻量通过。
- 新增缺口：**GAP-025（B/D-P2，探针+静态）** 词典规则编辑重命名撞名时 `rule_store.rs` UPDATE 分支未捕获 `UNIQUE`，实测 `storage error: UNIQUE constraint failed: dict_rules.name`，违反 `XY-IMPL-010 §1`「词典名称唯一、重复保存返回明确错误」；**GAP-026（D/E-P2，探针+静态）** 规则错误文案直出英文前缀/正则多行解析/内部 ID/SQLite 细节，`RuleFeature` 用 `error.user_message()` 未接 `safe_error_text`，Binder 删除/启停又 `error.to_string()` 覆盖，探针 `invalid input: 规则名称不能为空`、`invalid input: 正则表达式无法编译: regex parse error: …`、`invalid input: replace rule not found: missing-rule-id`；**GAP-027（D/UI-P2，源码+旧构建辅助 UI）** 规则编辑「取消」/Esc/Alt+Left 走 `RuleNavAction::Close` 误关闭整个规则页回设置与维护/书架，而非退出编辑回列表，与 `XY-IMPL-020 §10` Esc 取消编辑口径相反；**GAP-028（D/UI-P2，源码+原型对照+旧构建辅助 UI）** 规则页结构与最新整合原型偏离（「规则中心」三页签+卡片三按钮 vs 原型「规则」计数副标题/分组单列表+右侧开关/右栏规则类型·作用范围·匹配模式下拉+重置/保存；缺规则类型/匹配模式选择与重置、词典/字典术语混用、说明称立即保存而实际显式保存且 TXT 规则仅新导入生效），`XY-IMPL-020 §7.3` 三页签记录不豁免原型差异、`XY-PLAN-016 Phase 7` 未登记规则页对齐验收；**GAP-029（D/UI-P2，源码+旧构建辅助 UI）** 编辑字段仅 placeholder 作标签，超时 `3000`/排序 `0` 预填值无可见标签、`匹配模式`占位歧义。
- 观察：OBS-021（`RuleFeature` 失败不清旧 `message`，探针 `save_empty_both_present=true`，同页绿成功条+红错误条并存）、OBS-022（`timeout_ms` 校验存储但替换执行器未消费，字段当前不生效）、OBS-023（TXT 章节/卷名坏正则 `(` 保存不校验，探针 `txt_bad_regex_saved=true`，导入跳过）；C 边界见 `11_vs09_audit.md §5`（规则导入导出/调试器/高亮/订阅范围外，`XY-DESIGN-004` 215 行 P0 UI 为历史口径，下游执行归 VS-10/13/21，旧构建辅助截图非正式复核）。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成初检与文档、旧构建辅助 UI 预观察（`host-a/vs09_prescreen_*`，已注明非正式复核）；主机 B（5 vCPU/8.2 GiB，仍不可用/待恢复）先按既有提示词依次完成 VS-05（`task/vs05-audit-b`）、VS-06（`task/vs06-audit-b`）、VS-07（`task/vs07-audit-b`）、VS-08（`task/vs08-audit-b`）只读复核，再按 `11_vs09_audit.md §7` 完成 VS-09 只读复核（基于 `origin/task/vs09-audit-a` 建 `task/vs09-audit-b`，仅新增 `remote-vs09-b*` 证据、当前基线构建真实 UI 截图/测试，不修代码不改 main）。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14/VS-20 综合初检）/ VS-08 / VS-09 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；下一片 VS-10 替换净化应用待排查（若另一台主机仍不可用，主机 A 继续只读初检）。

## 8.6 状态同步（2026-12-27 VS-10 替换净化应用主机 A 初检）

- 基线/分支：基于 `task/vs09-audit-a @ c73b24c` 建 `task/vs10-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs10-audit-a-20261227`；仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`。
- 新增 `12_vs10_audit.md` 并同步 `01_slice_audit_matrix.md §3.9`、`02_ui_delta_matrix.md §1.8`、`03_gap_register.md`、`04_evidence_index.md §19`。范围覆盖 `XY-IMPL-011` 替换净化执行链路：`ChapterTextFilterPort`/`LoadChapter`/`ReplaceRuleTextFilter`/`assemble.rs`/生产与测试 Host 装配/`ReaderFeature::begin_retry_current`/`bindings/reader.rs on_refresh_current_chapter`/`rule_store.rs` 排序；叠加 `XY-ENG-001 §7.3`、`XY-SPEC-006 replace_rules` 与最新整合原型阅读选项「替换净化」段落。TXT 目录规则归 VS-13、词典规则归 VS-21，不重复判。
- 初检结果：`i_rule_application` 4/0（字面量/正则/删除/标题正文范围、顺序与缓存即时生效、坏正则跳过、包含/排除范围与停用）；`h_rules` 3/0；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，`host-a/vs10_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`。关键文件行数：`chapter_text_filter_port.rs=19`、`load_chapter.rs=197`、`replace_filter.rs=108`、`rule_repository.rs=86`、`rule_store.rs=335`、`features/reader/feature.rs=708`、`ReaderPage.slint=1489`、`bindings/reader.rs=2170`、`assemble.rs=257`。
- 新增缺口：**GAP-030（D+B-P2，探针确认）** 首次打开成功后 `display_chapter.title`（过滤后）写回 `ReaderFeature.chapter`，`begin_retry_current`（UI「刷新」路径）复用它重走 `LoadChapter`，`scope_matches(rule, &chapter.title)` 按过滤后标题重判作用域；探针 `first_open title=Some("第1章 保留") text="Z"` → `retry_current ok=true title=Some("第1章 保留") text="X"`；**GAP-031（D+B-P2，探针确认）** `list_rules(Replace)` 用 `ORDER BY sort_order ASC, updated_at DESC, name ASC`，默认 `sort_order=0`，启停/编辑刷新 `updated_at` 导致顺序漂移：探针初始 `order_before names=["乙变丙","甲变乙"] text="乙丙"`，仅停用再启用「甲变乙」后两条仍启用 `order_after names=["甲变乙","乙变丙"] enabled=[("甲变乙", true), ("乙变丙", true)] text="丙丙"`；**GAP-032（B+D-P2，探针确认，旧审计 10-2）** 保存校验只拦新写入，DB 无 CHECK，历史/外部空 pattern 字面量/空正则逐字符插入膨胀 `empty_literal_text="X甲X乙X" chars=5`、`literal_and_empty_regex_text="YXYAYXYBYXY"`；**GAP-033（D+E-P2，静态确认，旧审计 10-1）** `filter_chapter` 对 `list_rules` 失败 `let Ok(...) else { return 未过滤 }` 静默降级，端口无 Result/日志/状态，违背 `XY-ENG-001 §7.3`；**GAP-034（D/UI-P2，源码+最新原型）** 最新整合原型阅读选项 `:6180`「替换净化」行 + `:6211-6214` `purifyReaderChapter()` toast「已应用 2 条替换净化规则，正文已重新净化」，当前 `ReaderPage.slint:909-915` 阅读菜单 6 项无净化、无 `ReaderUi` 回调/Feature 手动重净用例，规则修改后已加载章节不自动重净（原型数字 2 为演示写死，实现须动态真实启用数）。
- 观察：OBS-025（进度保存过滤后字符偏移，停用规则重开 `filtered offset=4 char_at_offset='B'` → `after_disable resume offset=4 char_at_offset='A'`；`XY-IMPL-011 §3` 已声明过滤后 clamp，待产品确认是否接受续读漂移）、OBS-026（每章每条规则重复编译正则无缓存，旧审计 10-3）；OBS-022 沿用 VS-09 不重复编号。C 边界见 `12_vs10_audit.md §5`（仅阅读标题/正文，不含搜索发现/订阅；TXT→VS-13、词典→VS-21；原型其它阅读动作不归本片；`XY-IMPL-011` 旧路径 `apps/reader-slice` 属历史写法）。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成只读审计/探针/门禁/文档/证据，未构建当前基线桌面真实 UI；主机 B（5 vCPU/8.2 GiB，仍不可用/待恢复）先按既有提示词依次完成 VS-05（`task/vs05-audit-b`）、VS-06、VS-07、VS-08、VS-09 只读复核，再按 `12_vs10_audit.md §7` 执行 VS-10（`task/vs10-audit-b`，只新增 `remote-vs10-b*`）；资源估算与停止线沿用前序：主机 B 只读真实 UI 复核约 8.2 GiB 内存足够、单任务桌面构建峰值约 3.0～3.8 GiB/20～40 分钟（视缓存）、不并行多桌面构建，主机 A 初检已完成、如需修复方案另立 `XY-PLAN` 供用户确认后再分配实施。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14/VS-20 综合初检）/ VS-08 / VS-09 / VS-10 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；下一片 VS-11 换源待排查（若另一台主机仍不可用，主机 A 继续只读初检）。


## 8.7 状态同步（2026-12-27 VS-11 换源主机 A 初检）

- 基线/分支：基于 `task/vs10-audit-a @ 5009d83` 建 `task/vs11-audit-a`，工作树 `/home/user/Doubao/chats/38461405970773506-vs11-audit-a-20261227`；仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`。
- 新增 `13_vs11_audit.md` 并同步 `01_slice_audit_matrix.md §3.10`、`02_ui_delta_matrix.md §1.9`、`03_gap_register.md`、`04_evidence_index.md §20`。范围覆盖 `XY-IMPL-012`（候选搜索/换源事务/进度书签重定位）、`XY-IMPL-044`（阅读页换源完整弹层：顶部菜单、8 项换源选项、分组筛选、520ms 逐条校验）、`XY-DESIGN-006 §4.1–§4.9` 与最新整合原型换源段落。
- 初检结果：`j_book_switch` 2/0（正常换源保 book_id/进度/书签/新目录可读；非法同源/缺失目标回滚）；`xy-reader-app --lib` 30/0；临时只读探针 1/0（源码已删，`host-a/vs11_probe.txt`）；根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']` 0/0；schema v11 无 `0012+`。关键文件行数：`switch_book_source.rs=132`、`find_book_source_candidates.rs=62`、`content_relocation.rs=57`、`features/book_switch/feature.rs=168`、`bindings/book_switch.rs=907`、`app_state.rs=172`、`book_store.rs=365`、`ReaderPage.slint=1489`、`j_book_switch.rs=152`。
- 新增缺口：**GAP-035（D/UI-P2，源码+最新原型）** 换源选项 8 项默认 95 仅存 `AppState.book_switch_options`，`on_confirm_switch_options` 只 `options & 0xFF` 写回并 toast「换源选项已保存 · 已启用 N 项」，无 Host/Core/日志；`SwitchBookSource::execute(book_id, detail_key, now_ms)` 无 options 参数、模型无自定义封面/标签/备注/每书阅读设置字段、`replace_book_with_chapters` 不删缓存；固定语义保留进度/分组排序、目标非空覆盖封面/简介、始终覆盖作者，自定义封面/分类标签/备注简介/作者/阅读设置/删除已下载章节无后端路径（`XY-DESIGN-006 §4.9` 已登记会话级边界，按本轮 UI 后端闭环口径记 D）；**GAP-036（D/UI+E-P2，源码）** 顶部 `⋮` 菜单 `CHECK_AUTHOR`/`LOAD_DETAIL` 从未被读取（`on_toggle_switch_menu_option` 仅翻转掩码），候选始终全量 `load_book_detail`+`fetch_chapters`，`LOAD_CATALOG` 只显示已预取章数、`SHOW_MORE` 仅附加行，菜单/选项切换均不 `record_reader_log`（仅成功 `:846` 写），违背 `XY-DESIGN-006 §4.3`；**GAP-037（D-P2，源码）** 逐条校验/暂停/进度为 `bindings/book_switch.rs` 约 `:657-744` 520ms 本地计时按初次 `chapter_count>0/==0` 枚举可用/失败，无后端校验/作者校验/失败原因；**GAP-038（D/E-P2，探针）** 同源 `same_err_display="invalid input: 目标书源与当前书源相同"`、缺失 `missing_err_display="book not found: missing-source"`，Feature/Binder `error.user_message()`/`{error}` 未走 `safe_error_text`，直出英文前缀/detail_key；**GAP-039（B/D-P2，探针）** 换源不清理 `content_cache_entries`（无外键），`cache_before count=1` → 换源成功 `old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true`，「删除已下载章节」无后端执行。
- 观察：**OBS-027**（`FindBookSourceCandidates` 详情失败 `continue` 静默丢弃候选、目录失败 `unwrap_or(0)` 记 0 无原因）、**OBS-028**（切换失败 `snapshot_message=Some("正在切换书源…")` 与 `snapshot_error` 并存投影到 UI）；C 边界见 `13_vs11_audit.md §5`（旧 `apps/reader-slice` 路径不记缺陷；单源 `⋮` 占位/候选无最新章节匹配章节字数失败原因/分组筛选会话级已登记）。
- 主机分工：主机 A（2 vCPU/3.9 GiB）完成只读审计/探针/门禁/文档/证据，未构建当前基线桌面真实 UI；主机 B（5 vCPU/8.2 GiB，仍不可用/待恢复）先按既有提示词依次完成 VS-05（`task/vs05-audit-b`）、VS-06、VS-07、VS-08、VS-09、VS-10 只读复核，再按 `13_vs11_audit.md §7` 执行 VS-11（`task/vs11-audit-b`，只新增 `remote-vs11-b*`）；资源估算与停止线沿用前序：主机 B 只读真实 UI 复核约 8.2 GiB 内存足够、单任务桌面构建峰值约 3.0～3.9 GiB/20～40 分钟（视缓存）、不并行多桌面构建，主机 A 初检已完成、如需修复方案另立 `XY-PLAN` 供用户确认后再分配实施。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14/VS-20 综合初检）/ VS-08 / VS-09 / VS-10 / VS-11 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；下一片 VS-12 书架管理待排查（若另一台主机仍不可用，主机 A 继续只读初检）。

---

## 8.8 状态同步（2026-12-27 VS-12 书架管理主机 A 初检）

- 分支/工作树：基于 `task/vs11-audit-a @ 34d93f0` 建 `task/vs12-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs12-audit-a-20261227`），仅新增/修改审计文档与证据，不改业务代码/UI/schema/依赖、不改 `main`；主机 B 仍不可用。
- 验证结果：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`xy-reader-app --lib` 30/0、临时只读探针 1/0（源码已删，日志 `host-a/vs12_probe.txt`）、根/桌面壳 `cargo fmt --check` exit 0、`ui_gate` `app.slint=742` 0/0、`engine_gate` v1.6 errors=0 warnings=0、schema v11 无 `0012+`；日志 `host-a/vs12_tests.txt`、`vs12_probe.txt`、`vs12_format_and_gates.txt`，详表 `14_vs12_audit.md`。
- 新增缺口：**GAP-040（D+UI+E-P2）** 最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:3615,3626`「移出书架不会删除本地文件或阅读进度缓存」与当前硬删级联进度书签 + Toast「相关进度与书签已清理」冲突，探针删除前 `cache_count=2` 删除后仍 2 条且 `blob_exists=true`（`content_cache_entries` 无 FK 孤儿），同时 `progress_exists=false bookmarks=0 chapters=0`；**GAP-041（D+UI-P2）** `BookshelfPage.slint:451-466` 搜索行可见性包含 `query != ""`，「收起」仅设 `search-open=false`，关键词非空时按钮无效且过滤不解除；**GAP-042（D+UI-P2）** `BookshelfPage.slint:558` 置顶卡 `can-drag`/`DropArea` 未排除 `book.pinned`，触发探针 `invalid input: 置顶书籍不可拖拽跨区排序` / `invalid input: 拖拽目标不可为置顶书籍` 且 Binder 拼「排序未生效：{error}」；**GAP-043（D+E-P2）** 缺失置顶/空 ID/拖拽/打开书籍/返回书架/换源失败未统一 `safe_error_text`，探针 `book not found: missing-vs12`，`clean_error_text` 剥前缀后仍显示内部 ID `missing-vs12`；**GAP-044（D+UI-P2）** 删除二次确认遮罩 `BookshelfPage.slint:299-315` 仅按钮有 `TouchArea`，遮罩文字/空白可能穿透触发下层打开书籍/拖拽（源码静态，待 host-b 真实 UI 复现，并顺带核对移动/信息/换源遮罩）；**GAP-045（D+UI-P2）** 空态只判 `query==""`，空自定义/默认分组仍显示「书架还没有书/从发现添加书籍…/去发现」而非原型「这个分组还没有书/切换分组…/添加分组」。
- 观察：**OBS-029** 最新原型菜单（列表视图/排序/分组管理/书架管理弹层/导入导出/添加本地书籍）与当前菜单（分组管理/书架管理选择模式/导入-URL/书源管理/规则中心）差异，`XY-IMPL-022 §7` 已登记 M2 布局排序 P2，导入导出/本地书归 VS-15/VS-13，不判 D，需产品确认后续 UI 补全；**OBS-030** 置顶卡作者行+subtitle+封面徽标重复置顶标记，`XY-IMPL-022` 卡片信息按钮描述滞后于 Phase 2。
- 修复方向（未实施，待用户确认优先级/批次）：先产品确认 GAP-040“移出保留进度”还是“硬删并清缓存”（若需新字段/表另立 schema 计划）；GAP-041 收起清关键词并重载；GAP-042 按卡禁用置顶拖拽/落点；GAP-043 书架 Feature/Binder 统一 `safe_error_text`（与 GAP-014/016/019/024/026/038 合并批次）；GAP-044 确认遮罩加满卡 `TouchArea` 拦截并核对移动/信息/换源遮罩；GAP-045 按搜索无结果/空分组/全空三分支投影文案；遵守 `XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-007/008/009`、`XY-ENG-001 §7.3` 与最新整合原型，保持纸墨 token、`app.slint=742≤760`、优先新增 ≤400 行模块/拆分大文件、schema v11 不改（除另立计划）。
- 主机 B 复核提示词：见 `14_vs12_audit.md §7`（只读，基于 `origin/task/vs12-audit-a` 建 `task/vs12-audit-b`，仅新增 `remote-vs12-b*`）；VS-05～VS-11 复核队列仍待主机 B 恢复后执行。
- 当前判定：**VS-05 / VS-06 / VS-07（含 VS-14/VS-20 综合初检）/ VS-08 / VS-09 / VS-10 / VS-11 / VS-12 均暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；VS-03/VS-04 保持 A；OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 未纳入，GAP-012 移交 VS-16；下一片 VS-13 本地导入与添加 URL 待排查（若另一台主机仍不可用，主机 A 继续只读初检）。

## 8.9 状态同步（2026-12-27 VS-13 本地导入与添加 URL 主机 A 初检）

- 基线：`task/vs12-audit-a @ 8305bac`（另一台主机仍不可用，主机 A 建 `task/vs13-audit-a` 独立工作树，只改审计文档/证据，未改业务代码/UI/schema/依赖，不推 `main`）。
- 范围：`XY-IMPL-014` 本地 TXT 导入（路径/编码/目录规则/回退/重导重定位/删书保源文件/备份映射）+ 添加 URL（`scheme://` 校验、`resolve_book_url` 发现源、`AddBookToShelf` 幂等更新目录）+ TXT 卷规则 `is_volume` 下游消费 + 最新整合原型「添加本地书籍」入口/模态/归组/反馈对照；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3`。
- 真实验证：`cargo test -p xy-reader-app --test l_local_import --offline -j 1` **6 passed / 0 failed / 0 ignored**；`cargo test -p xy-reader-local --lib --offline -j 1` **0 passed / 0 failed**（无单测目标）；`cargo test -p xy-reader-app --lib --offline -j 1` **30 passed / 0 failed / 0 ignored**；临时只读探针 `vs13_probe` **1 passed / 0 failed**（源码已删，日志 `host-a/vs13_probe.txt`）；根与桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 `members=15 target_crates=11/11` 0/0；schema `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`。证据：`host-a/vs13_{tests,probe,format_and_gates}.txt`。
- 新增缺口（均记 `03_gap_register.md` 与 `15_vs13_audit.md`）：
  - **GAP-046（D+E-P1，源码确认）**：`bindings/import_book.rs:43-79` 两个 UI 回调同步 `import_txt`/`add_by_url`，未走 `AsyncTasks`；URL 可同步走发现源网络抓取，TXT 按每条启用规则整本读+解码且逐章重读解码，违反 `XY-ARCH-008 §5.2`，无 busy/防重/取消。修复：后台任务+回 UI 线程+请求代号/按钮禁用+一次解码复用/流式索引评估。
  - **GAP-047（D+E-P2，探针）**：`BookImportFeature` 用 `error.user_message()`，探针 `invalid input: TXT 文件路径不能为空`/`invalid input: 仅支持导入 .txt 文件`/`invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)`/`invalid input: URL 格式无效，应包含 scheme://`/`chapter content unavailable: …fixture://nope（可用示例：fixture://yanhai）`；`ImportPage` 直显；统一 `safe_error_text`。
  - **GAP-048（D+UI-P2，探针）**：失败分支不清旧 `message`；探针先成功后空路径失败得 `message=Some("已导入《残留提示》…")` 与 `error=Some(...)` 并存，页面成功/错误两条同显。修复：失败清 `message` 或单一互斥 Notice。
  - **GAP-049（D+B-P2，探针）**：`AddBookToShelf` 已存在分支 `replace_book_with_chapters(..., None, &[], None, now_ms)`，`insert_chapters_tx` 换新章 ID，旧 `read_progress`/`bookmarks` 的 `chapter_id` 被 `ON DELETE SET NULL` 置空；探针 `created=false`、`old_ch1≠new_ch1`、`read_progress.chapter_id=None`、`bookmark.chapter_id=None`（URL/index/title 仍在）。修复：复用/抽取本地重导 `relocate_progress/bookmarks`，补 URL 重导带进度书签测试。
  - **GAP-050（D+B+UI-P2，探针）**：卷规则 `is_volume` 卷条计入 `chapters/total_chapter_count`/提示且目录/前后章未过滤；探针导入 1 卷 2 章 `result_chapters=3 total_chapter_count=3`、`message=已导入《分卷书》：3 章…`、`open_at(0)=Ready title=第一卷 风起 text_len=0 can_next_chapter=true`（空白页）；`load_shelf_book_info` 过滤后算 2 章。修复：统一卷语义/计数、目录不可选/打开跳过/前后章跳过并补测试。
  - **GAP-051（D+B-P2，探针）**：`local-txt://{raw path}` 未规范化；探针同文件绝对路径与 `…/sub/../重复同文件.txt` 两次导入 `first_created=true second_created=true same_book=false shelf 3→5`、`local_file_exists=true`。修复：`canonicalize`/规范化绝对路径作幂等键与映射，兼容旧键，补路径变体测试。
  - **GAP-052（D+UI+E-P2，源码+最新原型）**：最新原型书架菜单「导入导出 / 添加本地书籍」→模态（dropzone TXT/EPUB 单/多选、不上传云端、关闭+toast），当前菜单「导入 / URL」→独立 `ImportPage` 两固定卡片+页内消息；`XY-ARCH-008` 旧“Import 临时独立页”与最新原型冲突。原生选择器/EPUB/多选/拖放属 C 边界，不判 D；但入口命名/形态/反馈/文档口径需产品确认并同步。
  - **GAP-053（D+B+UI-P2，源码+最新原型）**：最新原型本地书归现有分组（优先「文学」否则第一组/未分组）+关闭模态+toast；当前 `ImportLocalTxtBook` 不写 `book_group_members` 落默认组，成功停留页内文本。修复：确认后首次创建单事务归入现有「文学」优先组、重导不覆盖手动移组，反馈按确认口径（模态关闭+toast）。
- 观察：OBS-031（`local_txt.rs` 每次 `parse/parse_whole/fetch_text` 整本读+解码，N 条规则最坏 N+2 次解码，坏正则/读错误 `Err(_) => continue` 无日志；记录已登记整体解码为后续增强）、OBS-032（`XY-IMPL-014` 旧路径与“resolve_book_url 仅内置示例 fixture”滞后于当前 `xy-reader-app`/`xy-reader-local`/native 真源）。
- 边界：旧路径/旧测试数不记缺陷；系统原生文件选择器/EPUB/多选/拖放/云上传（明确不上传）/流式大文件索引/更高性能解码为 C；删除本地书保留源文件满足，移出/删除进度缓存冲突归 VS-12 GAP-040；TXT 规则管理页归 VS-09、替换净化归 VS-10；外网真源/Android/当前桌面真实 UI 未执行；暂停项与 GAP-012 未动。
- 主机 B：恢复后基于 `origin/task/vs13-audit-a` 建 `task/vs13-audit-b`，只读复核并仅新增 `remote-vs13-b*`；完整可转发提示词见 `15_vs13_audit.md §7`；VS-05～VS-12 复核队列仍待做。VS-13 暂不判 A。

## 8.10 状态同步（2026-12-28 VS-15 导出与诊断主机 A 初检）

- 基线：`task/vs13-audit-a @ 91ad38d`（另一台主机仍不可用，主机 A 建 `task/vs15-audit-a` 独立工作树，只改审计文档/证据，未改业务代码/UI/schema/依赖，不推 `main`）；VS-14 首页补全已随 VS-07 综合初检完成，顺序跳过。
- 范围：`XY-IMPL-016` VS-15 应用诊断报告导出（应用版本/schema/各域计数/最近备份摘要、纯文本写 `<cache>/diagnostics/xingyue-diagnostic-{now_ms}.txt`、不含正文/规则/书签备注/订阅正文；完整书架导出/导入、WebDAV、日志中心按 P2 边界不扩）；遵守 `XY-ARCH-005 §8.1/§8.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 §5.2`、`XY-ARCH-011 §5.2`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3` 与最新整合原型「我的/账户菜单→诊断模态」（约 2488/3391/3442-3449）。
- 真实验证：`cargo test -p xy-reader-app --test n_export_diagnostics --offline -j 1` **3 passed / 0 failed / 0 ignored**；`cargo test -p xy-reader-app --lib --offline -j 1` **30 passed / 0 failed / 0 ignored**；临时只读探针 `crates/xy-reader-app/tests/vs15_probe.rs` **1 passed / 0 failed**（运行后删源码，输出 `host-a/vs15_probe.txt`）；根/桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` errors=0 warnings=0；`engine_gate` v1.6 `members=15 target_crates=11/11` 0/0；schema `0001`～`0011`、`LATEST_SCHEMA_VERSION=11`；`CREATE TABLE` 共 22 张表。
- 主链路通过项：诊断报告真实生成并写入独立 `cache/diagnostics` 目录；应用版本由 `main.rs:109` 注入真实版本；schema 动态读取 v11；空库/有数据/版本注入 3 项测试通过；报告不含章节正文/书名/规则/书签备注/凭证；最近备份读取失败在报告中注明且不阻断导出；写入失败明确报错不生成空文件；不修改权威表、不进备份数据集。
- 新增缺口（均记 `03_gap_register.md` 与 `16_vs15_audit.md`）：
  - **GAP-054（D+E-P2，源码+探针）**：`XY-ARCH-011 §5.2` 要求报告含应用版本、schema 版本、各业务表计数、最近备份摘要、平台能力矩阵摘要、最近错误摘要；`DiagnosticSnapshot` 仅 11 个计数，schema v11 共 22 张表漏统计 11 张（`app_settings`、`book_groups`、`book_group_members`、`book_series`、`read_progress`、`reading_daily_stats`、`reading_book_totals`、`book_source_groups`、`book_source_group_members`、`content_cache_entries`、`cache_entries`），且无平台能力矩阵摘要/最近错误摘要；探针建分组「诊断分组」后 `content_has_group_domain_line=false` 等；修复：以迁移表清单为单一来源补全计数+平台能力矩阵摘要+最近错误摘要（安全分类），更新 `XY-IMPL-016` 与测试，保持只读无迁移。
  - **GAP-055（D+E-P2，源码+探针）**：`bindings/maintenance.rs:328-346` `on_export_diagnostics` 在 Slint UI 回调同步执行 DB `MAX(version)`+11 次 `COUNT(*)`、`latest_backup()` 全量扫描解析所有备份 JSON、`create_dir_all`+`fs::write`；未走 `AsyncTasks`、无 busy/按钮禁用/请求代号，违反 `XY-ARCH-008 §5.2`，与 GAP-046 同族；探针同毫秒两次导出路径相同（`same_ms_paths_equal=true`）；修复：迁移至后台任务+回 UI 应用 snapshot+在途防重/切页取消，VS-06 GAP-016/017 同批回归。
  - **GAP-056（D+UI-P2，探针）**：`MaintenanceFeature::export_diagnostics` 失败分支只写 `last_error`，不清 `diagnostics_message`；探针先成功 `20002` 再目录占用失败 `20003`：`snapshot.error=storage error: 创建诊断目录失败：File exists (os error 17)` 与旧 `diagnostics_message=诊断报告已导出：/tmp/…/xingyue-diagnostic-20002.txt` 并存，UI 顶部错误横幅+诊断卡旧成功同屏；修复：失败清 `diagnostics_message`/统一互斥反馈并补测试。
- 观察：OBS-033（损坏 `backup-1.json` 报告行 `最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`，含内部 backup id/英文前缀/JSON 细节，建议最近错误摘要脱敏；`write_report` 直接 `fs::write` 非临时+rename，同毫秒覆盖同名文件；`XY-IMPL-016` 仍写 schema 9/旧路径 `crates/xy-reader-host/tests/n_export_diagnostics.rs`/旧壳 `apps/reader-slice`/旧 61 项数字，建议与 GAP-054 同批更新）。
- 已有 VS-06 项不重复编号：GAP-016（维护页错误安全文案，含 `on_export_diagnostics` 原始 `error.to_string()` 覆盖）、GAP-017（关闭重进假「已取消恢复」/跨页瞬态残留）、OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡固定高度待 host-b）、OBS-014（备份无清理/进页同步全量解析）；最新原型诊断模态 vs 维护页诊断卡已由 VS-06 §1.4 按维护页分区承接登记，不重复判 D。
- 边界：完整书架导出/导入、WebDAV、日志采集/查看中心、日志级别设置按 `XY-IMPL-016 §1`/`XY-DESIGN-004 v1.2 §1.2` P2 不扩；真实桌面 UI 宽窄屏/点击/卡高度/目录占用错误/成功→失败残留/有备份大库卡顿交主机 B；Android/真实外网/托管 CI 未执行，不声称通过；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 移交 VS-16。
- 主机 B：恢复后基于 `origin/task/vs15-audit-a` 建 `task/vs15-audit-b`，只读复核并仅新增 `remote-vs15-b*`；完整可转发提示词见 `16_vs15_audit.md §7`；VS-05～VS-13 复核队列仍待做。VS-15 暂不判 A。

## 8.11 状态同步（2026-12-28 VS-16 发现页主机 A 初检）

- 基线：`task/vs15-audit-a @ bbd1ded`（另一台主机仍不可用，主机 A 建 `task/vs16-audit-a` 独立工作树，只改审计文档/证据，未改业务代码/UI/schema/依赖，不推 `main`）。
- 范围：`XY-IMPL-021` VS-16 发现页（发现入口仅 `is_enabled && is_explore_enabled`、排序/置顶/分组 chips、宽屏双栏与窄屏手风琴与 `ExploreBooksPage`、懒加载分类、分类书单夹具分页 `BOOK_PAGE_SIZE=2`/加载更多/空错重试、详情 `DetailOrigin::Discover` 与返回恢复、编辑四字段、刷新源、发现搜索进 Search 并返回、示例源默认关闭且 `XINGYUE_SLICE_SEED_SAMPLE=1`+标记防复活、`cache_entries` 非权威派生表 TTL 30 分钟不进备份）；遵守 `XY-PLAN-006` VS-16 P0、`XY-PLAN-016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型发现页段落（约 2125-2155、2500-2538、6400-6485）。
- 真实验证：`cargo test -p xy-reader-app --test o_explore --offline -j 1` **6 passed / 0 failed / 0 ignored**；`cargo test -p xy-reader-app --lib --offline -j 1` **30 passed / 0 failed / 0 ignored**；临时只读探针 `crates/xy-reader-app/tests/vs16_probe.rs` **1 passed / 0 failed**（运行后删源码，输出 `host-a/vs16_probe.txt`）；根/桌面壳 `cargo fmt --check` exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema `0001`～`0011`、v11。
- 主链路通过项：入口过滤/排序/置顶/分组筛选/懒加载分类/夹具分页加载更多/刷新/编辑四字段/搜索进 Search 返回/详情来源栈与恢复/空错重试均静态/轻量真实；错误经 `err_text`→`safe_error_text` 保持安全中文；`apply_entries` 清理不可见源展开/分类/书单并清失效选中。
- 缺口（均记 `03_gap_register.md` 与 `17_vs16_audit.md`）：
  - **GAP-012（既有，D+UI-P2，确认仍存在）**：坏源失败后切正常源分类 Ready 仍保留旧 `error="该源未配置发现入口"`/`stale=true`；共享单 `error/stale` 跨源覆盖。
  - **GAP-057（D+UI-P2）**：`refresh_source` 忽略当前分类书单刷新失败并写「已刷新发现源」清 error/stale（探针 `error=None/stale=false/books Ready=1`）；分类被移除同样被吞。
  - **GAP-058（D+UI-P2）**：来源改组后 `group_filter` 滞留（`Some("玄幻")` vs 选项 `["全部","都市"]`），可见源 0、Ready 且无空态，“全部”未选中。
  - **GAP-059（D+UI-P2，待 host-b）**：编辑来源弹层 `SourceEditorOverlay` 缺全屏/面板 `TouchArea` 拦截（同 GAP-044 族）且固定高 396、无遮罩取消，错误态窄屏可能裁切。
  - **GAP-060（D+UI-P2，待 host-b）**：`on_open_sources` 未判 dirty 即弹放弃确认；确认仅关弹层不继续打开书源管理/关闭发现页，返回/关闭同。
  - **GAP-061（D+UI-P2）**：`entries_message`/`entries_stale` 已投影但 UI 未绑定未显示；旧成功消息在 `load()` 成功/后续失败不清理（`msg_after_load`/`refresh_books_msg_still` 与 error 并存）。
  - **GAP-062（D+B+E-P2）**：发现缓存 key 仅 source_id，书源 upsert 改 `explore_url=""` 后 `load()` 仍保留 3 分类/2 书单与缓存且无错误。
- 观察：OBS-034（`XY-IMPL-021` 旧路径/schema 10/`app.slint=819`/78 passed 滞后；`close_search` 注释称重载 Explore 实际未调用 `load()`）、OBS-035（来源行增加分组/类型+3 按钮 vs 最新原型仅名称+箭头、默认未选分类、`books-page-label` 未渲染、宽屏右栏无单独刷新书单）、OBS-036（`list_entries` N+1、`write_cache` 失败拖垮读路径、追加分页无 `detail_key` 去重、写后 reload 失败报失败但已写库、刷新源仅强刷当前分类页）。
- 边界：真实网络/JS 规则发现源、超时/取消/并发去重归后续源适配（`XY-ARCH-010`）；源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题不在 VS-16；`cache_entries` 不进备份/不参与 `CacheRepository`；源编辑仅四字段；真实桌面 UI 待主机 B；Android/真实外网/托管 CI 未执行；OBS-003/OBS-004②/GAP-004 暂停未动。
- 主机 B：恢复后基于 `origin/task/vs16-audit-a` 建 `task/vs16-audit-b`，只读复核并仅新增 `remote-vs16-b*`；完整可转发提示词见 `17_vs16_audit.md §7`；VS-05～VS-13/VS-15 复核队列仍待做。VS-16 暂不判 A。

## 8.12 状态同步（2026-12-28 VS-17 书架分组与编辑态主机 A 初检）

- 基线/工作树：`task/vs16-audit-a @ 14c1c3c` 新建 `task/vs17-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs17-audit-a-20261228`）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；主机 B 仍不可用，主机 A 继续只读初检。
- 范围：`XY-IMPL-022` VS-17「书架分组与编辑态」（内置虚拟只读「全部」「默认」、自定义分组 CRUD/重命名/排序/删除与校验、S17 选择模式批量移动/删除、拖拽排序与置顶边界、书籍信息只读、书架入口换源、`Route::BookGroups=15`/S10 与 `window-state.conf`、迁移 `0011`）+ 最新整合原型书架/分组/选择/拖拽/信息/换源/订阅源段落；遵守 `XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`。
- 验证：`p_bookshelf_groups` 5/0（1.43s）、`k_bookshelf_management` 2/0（1.01s）、`app lib` 30/0、临时 SQLite 迁移探针 1/0（0.08s，源码已删）、根/桌面 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；证据 `18_vs17_audit.md`、`host-a/vs17_{tests,probe,format_and_gates}.txt`。
- 初检缺口：
  - **GAP-063（D+UI+E-P2，待产品口径）**：最新原型分组管理为书架模态（仅名称/计数/删除、删除去向「未分组」、toast 本数、`maxlength=12`）；当前按 `XY-PLAN-007` 为独立页 S10、含重命名/上下移、删除去向「默认」、无本数、输入无前端限长、720 行内 5 按钮挤压；需先定唯一真源并同步设计/路由文档。
  - **GAP-064（D+UI-P2，待 host-b 确认）**：`BookshelfPage.slint:609-641/643-700` 移动分组/书籍信息弹层外层仅背景 `Rectangle`，无全屏/面板 `TouchArea` 拦截（同 GAP-044/059 族），可穿透下层且点遮罩不关闭。
  - **GAP-065（D+UI-P2，源码确认）**：`shell/window.rs:429-438` 路由 0 Esc/返回先判 `shelf_selection_mode` 再判 `shelf_move_menu_open`，移动弹层打开时先退出选择且弹层不关（`exit_selection`/`refresh_shelf_view` 不清菜单），空选择移动错误被遮罩挡。
  - **GAP-066（D+UI-P2，源码确认）**：`bindings/bookshelf.rs:1097-1117` 换源成功后仅 `set_shelf_info_source`，信息弹层目录数/进度/作者/加入时间仍为旧值。
  - **GAP-067（D+E-P2，探针确认）**：`0011` 只改遗留真实内置行（`is_builtin=1`/`group_code='all'/'default'`）名称，未归一标志/编码；摘要出现虚拟内置+只读“旧分组-…”影子组且移动选项选中报 `invalid data: 不能移动到内置分组`；补迁移测试/读时归一。
- 观察：OBS-037（`XY-IMPL-022`/`XY-PLAN-006`/`XY-DESIGN-006 §7` 订阅源网格记录已被 `XY-IMPL-040`～`052` 后续 UI 系列按最新原型改回行式源列表覆盖，非缺功能）、OBS-038（BookGroupsPage 固定 `parent.height - 210px` 滚动区/输入无 `maxlength`/720 按钮挤压）、OBS-039（筛选切换旧 shelf 消息残留、取消重命名旧消息、Feature 刷新摘要失败成功/错误并存）。
- 边界：M2 布局设置、私密书架/书系/下载/WebDAV/导入导出/本地书入口不在 VS-17；VS-12 GAP-040～045 沿原编号不重复；真实桌面 UI/Windows/Android/多源换源待 host-b；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 仍移交 VS-16 待修复。
- 主机 B：恢复后基于 `origin/task/vs17-audit-a` 建 `task/vs17-audit-b`，只读复核并仅新增 `remote-vs17-b*`；完整可转发提示词见 `18_vs17_audit.md §7`；VS-05～VS-13/VS-15/VS-16 复核队列仍待做。VS-17 暂不判 A。

## 8.13 状态同步（2026-12-28 VS-18 缓存查看与维护补全主机 A 初检）

- 基线/工作树：`task/vs17-audit-a @ e9e8a70` 新建 `task/vs18-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs18-audit-a-20261228`）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；主机 B 仍不可用，主机 A 继续只读初检。
- 范围：`XY-IMPL-023` VS-18「缓存查看与维护补全」及 `XY-IMPL-051` 阅读页离线缓存浮层：`CacheKind` 六分类与 Other 兜底、`CacheOverview` 统计、`CacheRepository` 概览/按类/全部清理与失败保留行报告阶段+key、`MaintenanceFeature` 状态/反馈槽、维护页缓存卡与分 kind 行、账户菜单缓存入口、`PendingConfirm::ClearCache` 二次确认、阅读页浮层章节汇总/当前章状态/清理成功日志与 toast；遵守 `XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002` 与最新整合原型账户菜单缓存入口/维护页缓存区/阅读页离线缓存段落。
- 验证：`q_cache_maintenance` 3/0（1.34s）、`e_basic_maintenance` 7/0（2.32s）、`app lib` 30/0、临时只读探针 1/0（1.01s，源码已删）、根/桌面 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；证据 `19_vs18_audit.md`、`host-a/vs18_{tests,probe,format_and_gates}.txt`。
- 初检缺口：
  - **GAP-068（D+B+UI-P2，探针确认）**：`bindings/reader.rs:898-910` 用 `content.cached && chapter_cache_entries > 0` 推断当前章，首次源取正文已写缓存仍显示「未缓存」；清理当前章后他章有缓存/残留又显示「已缓存」；需当前章存在性只读查询并同步 `XY-DESIGN-006 §1.4/§7`、`XY-IMPL-051` 口径。
  - **GAP-069（D+E-P2，源码确认）**：`bindings/maintenance.rs:120-131,238-247`、`project_reader_cache`/`on_open_maintenance → load` 同步执行概览 SQL 与逐条 blob 文件删除+DB 删行，未走 AsyncTasks、无 busy/防重/进度/取消，违反 `XY-ARCH-011 §1.2/§6.1`；同 GAP-046/055 族。
  - **GAP-070（D+UI-P2，源码确认）**：`MaintenanceFeature::refresh_cache_overview` 成功/失败均不清旧 `cache_message`，`reload_overview_after_clear` 失败也保留成功消息；`MaintenancePage.slint:294-307` 同时渲染错误与成功，清理成功→刷新失败同屏矛盾；与 GAP-017/048/056/061/OBS-039 同族，需统一缓存反馈槽。
  - **GAP-071（D+UI-P2，源码确认，待 host-b 确认重叠）**：阅读页离线缓存清理失败分支仅 `set_error_text` 写全局错误条，不投影 `reader-cache-error`/剩余概览；全局错误条 `y=height-220` 绘制在浮层之后，1280×800/720×520 按布局覆盖浮层按钮/中部，需改走浮层错误槽并避免 `project_reader_cache` 刷新清掉失败错误。
- 观察：OBS-040（缓存错误/成功单行 elide 截断 + 卡片高度按每条 30px 累加，待 host-b 实测长文案布局）、OBS-041（最新整合原型缓存模态仍写“缓存查看将在 VS-18 补齐”/仅章节封面/仅清理缓存，阅读页原型逐章与缓存全部为已登记边界；当前六分类维护页超出原型旧占位，建议原型/设计文档同步；`XY-IMPL-023` 旧路径归 GAP-004 暂停族不重复）、OBS-042（部分清理失败不提示已清理 N 条，语义见 `XY-IMPL-023 §7.3`，建议返回部分计数/明确文案）。
- 边界：无逐章明细/单章清理/缓存全部章节/TTL/LRU/配额/命中率；Other 仅全部清理可删；失败不回滚已删条目；备份/恢复不含 `cache_entries`；真实桌面 UI/大量缓存性能/损坏路径行未测；VS-06 GAP-016/017、OBS-012～014 沿原编号不重复；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 仍移交 VS-16 待修复。
- 主机 B：恢复后基于 `origin/task/vs18-audit-a` 建 `task/vs18-audit-b`，只读复核并仅新增 `remote-vs18-b*`；完整可转发提示词见 `19_vs18_audit.md §7`；VS-05～VS-13/VS-15/VS-16/VS-17 复核队列仍待做。VS-18 暂不判 A。

## 8.14 状态同步（2026-12-28 VS-19 应用外观基础设置主机 A 初检）

- 基线/工作树：`task/vs18-audit-a @ 68520ef` 新建 `task/vs19-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs19-audit-a-20261228`）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；编号避让 `main`（VS-05 主机 B `d378c6a`）已占用的 GAP-072/073，本片自 GAP-074/OBS-043 起。
- 范围：`XY-IMPL-024` VS-19「应用外观基础设置」：`AppearanceSettings`（主题三档/字体缩放三档/`show_covers`/书架密度两档）、`appearance.settings` 与 `reader.settings` 隔离、`SystemThemeSource`/`resolve_dark_mode`、`AppearanceFeature` 保存/失败保留/损坏不覆盖/备份恢复重载、启动与维护页重投影、`Theme` 深浅+`font-scale`、维护页应用外观区、书架封面与密度投影、侧栏/底栏主题切换 + 最新整合原型「我的→外观」模态对照；遵守 `XY-PLAN-016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-19 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`。
- 验证：`r_appearance` 5/0（1.61s）、`s_vs20_home_goal` 7/0（1.89s）、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0（0.35s）、根/桌面 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；证据 `20_vs19_audit.md`、`host-a/vs19_{tests,model_store_platform,store_tests,static_checks,format_and_gates}.txt`。
- 初检缺口：
  - **GAP-074（D+UI-P2，源码确认）**：书架密度「舒适/紧凑」无视觉效果——`shelf-density` 投影到 `BookshelfPage.slint:553 compact: root.density == 1`，但 `ShelfBookCard.compact`（`:104`）在卡片高度/封面/信息行/网格列数间距中 0 引用；点击只改勾选与 DB `shelf_density`，书架布局完全不变；`XY-IMPL-024 §1` 紧凑高度 `108/92`/大字号 `+14px` 与实现不符。
  - **GAP-075（D+E-P2，源码确认，同 GAP-069 族）**：`bindings/bookshelf.rs:38-47 load_cover_image` 对本地 `cover_url` 同步 `Path::is_file`+`slint::Image::load_from_path`；`shelf_items_with_query:126` 无条件调用（不检查 `show_covers`）；`refresh_shelf_view:266-290` 被 25+ UI 回调同步调用，无缓存/后台/代次，违反 `XY-ARCH-011 §1.2`。
  - **GAP-076（D+UI-P2，源码确认）**：`app.slint:156 toggle-theme()` 经 `MaintenanceUi` 回调进 `AppearanceFeature::set_theme_mode`（真实接线，非假按钮）；保存失败仅 stderr+重投影，错误只写 `maintenance_appearance_error`（仅 `MaintenancePage.slint:154-156` 可见）；非维护页点主题切换失败时当前页面无可见错误、旧值保持，用户误以为按钮失灵。
- 观察：OBS-043（维护页外观区固定 256px/行 34px/标签宽 92px/`PaperButton` 38px 压缩、115% 大字号 6 字标签约 96.6px > 92px、`appearance-error` 单行 22px elide 截断长 JSON 错误，待 host-b 1280×800/960×700/720×520 × 100%/115% 实测）、OBS-044（最新整合原型 `:3413-3434` 外观模态含实时预览/主题色 4 色/显示首页开关/恢复默认、入口为我的→外观/账户菜单，当前维护页内联仅主题/字体缩放/封面/密度；`XY-SPEC-004` 注记与 `XY-IMPL-024 §8` 已列不做项/基础子集，按 C 边界不判 D，若以最新原型为验收唯一依据则属未实现项，待用户确认口径/同步原型注记或另立切片）。
- 边界：Windows 注册表系统主题仅映射单测/非 Windows `Unknown`→浅色；不监听系统主题变化；远程封面不抓取、仅本地路径/`file://`；仅 S14/S21 基础子集；字体缩放只作用应用壳层；外观挂维护页无新 Route/迁移，schema v11；外观错误细节归 GAP-016 同口径、跨进页瞬态消息归 GAP-017、错误态高度归 OBS-013 不重复；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 仍移交 VS-16 待修复。
- 主机 B：排完 VS-18 后基于 `origin/task/vs19-audit-a` 建 `task/vs19-audit-b`，只读复核并仅新增 `remote-vs19-b*`；完整可转发提示词见 `20_vs19_audit.md §7`；新问题自 GAP-077/OBS-045 起。VS-19 暂不判 A。

## 8.15 状态同步（2026-12-28 VS-21 词典查词主机 A 初检）

- 基线/工作树：`task/vs19-audit-a @ 8e679fd` 新建 `task/vs21-audit-a`（`/home/user/Doubao/chats/38461405970773506-vs21-audit-a-20261228`）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；编号避让 `main` 已占 GAP-072/073、VS-19 GAP-074～076/OBS-043～044，本片自 GAP-077/OBS-045 起。
- 范围：`XY-IMPL-026` VS-21 词典查词（Model 词典模型/端口、`DefaultDictionaryRepository` + `dict_rules` schema v11、`xy-reader-rule::RealDictionaryExecutor` + 桌面 `CompositeDictionaryExecutor` 真实装配、`DictionaryFeature`/`DictionaryLookupTask` 异步六态、`Overlay::ReaderDictionary` priority 7、`ReaderPageGeometry` 分页/滚动选区、`ReaderText` 长按 450ms/拖动扩选/「复制｜查词」操作条、`ReaderDictionarySheet` 响应式六态、Esc/返回链路、账户菜单字典规则入口）+ 最新整合原型词典浮层/JS 对照；遵守 `XY-PLAN-016/017`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §4.7/§4.8`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-21 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`。
- 验证：`t_vs21_dictionary` 2/0（0.86s）、`u_p4_dictionary_feed_host` 2/0（1.06s）、`app lib` 30/0、`rule dictionary` 2/0（0.08s）、`store lib` 20/0（0.35s）、根/桌面 fmt exit 0、`ui_gate` 742 行 0/0、`engine_gate` v1.6 0/0、schema v11；证据 `21_vs21_audit.md`、`host-a/vs21_{tests,static_checks,format_and_gates}.txt`。
- 初检缺口：
  - **GAP-077（D+UI-P2，源码确认，待 host-b）**：`ReaderDictionarySheet.slint` 的 `panel` 普通 Rectangle 无拦截 TouchArea，全屏 backdrop TouchArea 在下方；点击查询词/释义/来源/底部说明等面板空白区穿透关闭浮层；兄弟浮层均有面板拦截 TouchArea。
  - **GAP-078（D+E-P2，源码确认）**：词典查词后台任务不可取消；`RealDictionaryExecutor` 每规则 `SourceCancel::new()`、默认 15s、多条顺序执行；`generations.dictionary` 仅丢弃过期 UI 结果，关闭/重试/换词/离页仍遗留任务占用默认 4 worker `AsyncTasks`，最坏 `N×15s`；违反 `XY-ARCH-011 §1.2/§6.1`。
  - **GAP-079（D+E-P2，源码确认）**：`DictionaryFeature::format_lookup_error` 非 `RuleFailed` 直拼 `查词失败：{other}`，规则仓储失败显示 `storage error:` 等英文/SQLite 细节；与 GAP-016/019/026 同口径不一致。
- 观察：OBS-045（最新整合原型词典浮层拼音/生词本/收起/本地词库/鼠标选中 vs 当前候选 A 长按+操作条+规则六态，待用户确认口径）、OBS-046（滚动选区完全滚出视口操作条固定左上 `(8,10)`，待 host-b 实测）、OBS-047（`XY-SPEC-003 v1.5 §2.12` 主表 `FixtureDictionaryExecutor`/不联网滞后、`XY-IMPL-026` 旧 `apps/reader-slice`/同步夹具/旧行数滞后、「不做在线词典」术语歧义）、OBS-048（忽略 `tasks.spawn` 返回 bool，队列满/关闭永久 loading，跨任务系统性）。
- 边界：结果区无内部滚动（`XY-IMPL-026 §8` 已知，panel 无 clip/ScrollView）；不内置在线词典/AI 释义/划词翻译/朗读/规则编辑器增强/生词本/拼音生成；`FixtureDictionaryExecutor` 仅 `fixture://dict` 夹具；schema v11；不改页码/进度/书签/缓存/阅读会话；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 仍移交 VS-16 待修复。
- 主机 B：排完 VS-19 后基于 `origin/task/vs21-audit-a` 建 `task/vs21-audit-b`，只读复核并仅新增 `remote-vs21-b*`；完整可转发提示词见 `21_vs21_audit.md §7`；新问题自 GAP-080/OBS-049 起。VS-21 暂不判 A。

## 8.16 状态同步（2026-12-28 VS-06 基础维护主机 B 复核）

- 分支/基线：`task/vs06-audit-b @ c16ddf8`，基于 `origin/task/vs06-audit-a @ daed518`；仅新增 `remote-vs06-b.md`、15 份日志、36 张截图与 DB 快照，不改业务代码/UI/schema/依赖；已由主机 A 将证据合入 `task/vs21-audit-a` 最新审计链并同步文档。
- 主机 B 自动化：桌面壳 build exit 0、桌面壳 test 34 passed/0 failed/2 ignored；根 `--no-fail-fast` 418 passed/1 failed（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`），`nobody` 同一二进制 7/0，有效 419/0；`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0、`xy-doctor` 7/0；fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；schema v11。
- 真实 UI 主链路：1280×800/960×700/720×520 宽窄屏、账户菜单 6 项、空缓存禁用、6 行缓存顺序与 Other「仅展示」、分类清理二次确认、全量失败保留行且用户表不变、备份 18 数据集导出/连续导出/两段恢复取消确认、外观四组即时生效/隔离/损坏配置保留旧值/恢复回退、书签/返回/Alt+Right、重启干净、阅读进度写库全部通过。
- 复核结论：**GAP-016、GAP-017、OBS-012、OBS-014 全部确认复现**；新增 **GAP-080（D+UI-P2 原 N1：错误条位于 `ScrollView` 首行不吸顶，底部失败不可见，成功外观操作后旧错残留）**、**GAP-081（D+UI-P3 原 N2：0 条缓存分类行「清理」按钮未禁用）**；原 **OBS-013**（诊断卡固定 104px 按钮约 30px 压缩贴底）按初检定级条件升级 **GAP-082（D+UI-P3）**；**VS-06 暂不判 A**，待用户确认修复批次后修复 + 主机 B 三视口/底部失败/空行按钮/诊断卡复验。
- 文档同步：`08_vs06_audit.md §8`、`remote-vs06-b.md`、01～04、README、总索引 v5.13、OVERVIEW 补记 34；编号避让至 GAP-079/OBS-048，阶段 2 切片主机 B 后续新问题自 GAP-085/OBS-052 起（阶段 3 初检已使用 GAP-083/084/OBS-049～051）。OBS-003/OBS-004②/GAP-004 保持暂停，GAP-012 仍移交 VS-16。

## 8.17 状态同步（2026-12-28 阶段 3 UI 改造增量专项追溯主机 A 只读初检）

- 分支/基线：`task/stage3-audit-a`（基于 `task/vs21-audit-a @ 01472e3`，含 VS-06 主机 B 复核 GAP-080～082 与 VS-21 初检）；仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main；详表 `22_stage3_audit.md`。
- 范围/约束：`XY-PLAN-016 Phase 0–7` 未单列切片覆盖的增量（Phase 6A 阅读设置子页、Phase 6B 搜索/缓存/日志浮层、Phase 7 滚动模式），并核对 `XY-IMPL-041` 页面数据边界、`XY-IMPL-050/051/052/053`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006 §1.3/§1.4/§4.7/§4.8`、`XY-SPEC-003 v1.5 §2.13.4`、`XY-SPEC-004`、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002` 与最新整合原型 `ui-prototype-paper-ink-integrated-v1.html`。
- 通过：Phase 6A 五子页真实接线（上下滚动已启用；对齐/页边距/自动翻页本地预览并诚实标注；恢复默认复位预览/真实设置）；Phase 6B 搜索仅当前章真实匹配最多 6 条/页码真实/Anchor 跳转/重开保留、日志会话内真实倒序最多 30 条不落库/清空、缓存真实 `CacheOverview`/二次确认沿 VS-18 边界；三浮层 `Overlay::ReaderSearch/ReaderLog/ReaderCache` priority 1 已登记 `XY-ARCH-008`/`XY-SPEC-003 v1.5 §2.13.4`，无新 Route/global/表/迁移（schema v11）；页面目录直读 `*Ui` global 为 0，`app.slint=742`；无生产演示数据；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0。
- 新增缺口/观察：
  - **GAP-083（D+E-P2，源码确认，待 host-b 异常路径复核）**：`bindings/reader.rs` 搜索跳转失败 `跳转搜索结果失败：{error}`（`reader_open_error()` 取 `last_error` 原字符串）、刷新当前章失败把原 error 同时写错误条与日志 `刷新当前章失败：{error}`、刷新后/多处 `保存阅读进度失败：{error}`（555/630/1163/1336/1554/1973）、缓存清理失败日志用原 message；`ReadingError::user_message()` 仅 SourceFailed 映射，其余 Display 为 `chapter content unavailable:`/`storage error:`/`invalid input:` 等；与 GAP-016/019/024/079 同族不重复编号。
  - **GAP-084（D+UI-P2，源码确认，待 host-b 真实 UI）**：`ReaderSearchSheet.has-query = query != ""` 与 Binder `trim()` 错位，纯空白输入 → results/count_text 空但 has-query=true → 显示「没有找到匹配内容」+换词建议；`content()` 为 None 时 count_text「当前章节正文尚未加载，暂无法搜索。」同时仍渲染「没有找到匹配内容」空态；无结果主文案实现与 `XY-DESIGN-006 §1.4`「没有找到相关内容」不一致。
  - 观察：**OBS-049** 搜索逐键同步全章扫描（`edited → search-requested → find_text_hits`，UI 线程 O(章长×词长)，无防抖/上限，普通章无感、超长章可能掉帧，待 host-b 10 万/50 万字实测）；**OBS-050** 整合原型旧模态日志 80 条/浮层 20 条 vs 规范/实现 30 条（`XY-IMPL-051 §6` 仅记 20），`XY-IMPL-050` 上下滚动弱化/toast 未加 `XY-IMPL-053` Phase 7 后续注记；**OBS-051** 更正 VS-21 OBS-048：`AsyncTasks::spawn` 队列满 256 时溢出一次性线程 `xy-ui-task-overflow` 并返回 `is_ok()`，仅溢出线程创建失败/池关闭/结果 `send` 失败丢回调；调用方忽略 `bool` 仍成立。
- 边界/C：搜索仅当前章原文/最多 6 条/繁体当前显示字可能不命中；日志 30 条仅会话不持久化；缓存无逐章明细/缓存全部章节；对齐/页边距/自动翻页仅本地预览；初始焦点在 `focus-anchor`；`let _ =` 仅 `async_tasks`/`rule_bridge` weak/`native_source/cache` 最佳努力 upsert/`reader_render` 预取缓存，已归 OBS-051 或 C 边界；主机 A 未执行桌面壳构建/真实 UI/全量/慢章压测/Windows/Android/CI。
- 证据：`22_stage3_audit.md`、`host-a/stage3_format_and_gates.txt`、`host-a/stage3_static_checks.txt`。
- 主机分工：主机 A 已完成阶段 3 初检与文档同步；主机 B 保持阶段 2 队列 VS-07→…→VS-21（提示词见 `09_vs07_audit.md §7`，新编号自 GAP-085/OBS-052 起），之后执行阶段 3 复核 `task/stage3-audit-b`（基于 `origin/task/stage3-audit-a`，只新增 `remote-stage3-b*`，提示词见 `22_stage3_audit.md §7`）。阶段 3 暂不判定整体 A，待主机 B 复核与用户确认 GAP-083/084 修复批次；OBS-003/OBS-004②/GAP-004 保持暂停，GAP-012 仍移交 VS-16。

### 8.33 最终收口（2026-12-29，XY-AUDIT-003）

- 状态：**XY-PLAN-017 已完成收口**。阶段 0–5、VS-01～VS-21、`XY-PLAN-016 Phase 0–7` UI 增量与 4 个 UI 专项项均已审计；`XY-PLAN-021` 十批修复、文档注记与证据已合入 `main`。
- 最终结果：VS-01～VS-04 已判 A；VS-05～VS-21 代码/离线闭环完成并登记 A（代码闭环·离线验证），真实 Slint 点击、窄屏截图、桌面大壳构建测试与 Windows 真机验收列入集中大内存补证，不伪造通过。
- 最终报告：`docs/engineering/XY-AUDIT-003_UI改造后端闭环与垂直切片复核最终报告_v1.0.md`。
- 本轮最终验证（2026-12-29）：fmt 0；`ui_gate` 0/0（`app.slint=759`）；`engine_gate v1.6` 0/0；`xy-reader-app --lib` 35/0；`xy-reader-store --lib` 25/0；`h_rules` 4/0、`o_explore` 6/0、`q_cache_maintenance` 3/0、`d_subscription` 2/0；`git diff --check` 通过；证据 `docs/test/evidence/ui-backend-audit-20261227/host-a/final_*`。
- 缺口收口：GAP-001～084 全部关闭或按用户确认口径保留原型注记；保留项见 `03_gap_register.md §0` 与 `XY-AUDIT-003 §4`。

## 9. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-27 | v1.0 | 新建：从 VS-01 阅读续读起步的垂直切片复核 + UI 改造后端闭环排查方案；明确 A–E 判定、五层追溯、阶段 0–5、双主机分工、证据目录与退出标准；仅记录方案，不改代码 |
| 2026-12-27 | v1.0（状态同步） | GAP-001 已由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`；状态行/适用基线与缺口登记、切片矩阵、UI 增量矩阵、证据索引同步，历史阶段 0 审计快照保留并加注 |
| 2026-12-27 | v1.0（VS-03 校准） | 阶段 2 首片 VS-03 书源就绪完成主机 A 静态/轻量核查与测试补齐（`a_source_ready` 2/0，无 D 级缺口，GAP-004/OBS-003/004 登记），待 host-b 当前桌面壳真实 UI 复核；新增 `05_vs03_audit.md` 与本地夹具 |
| 2026-12-27 | v1.0（VS-03 复核） | host-b 回传完成（`task/vs03-audit-b` @ `1d44a75`，49 张截图）：自动化全绿、真实 UI 主链路/持久化通过，新发现 GAP-005/006/007（P2，待用户确认优先级），OBS-003/004 按实测更新；两主机结果与缺口登记合入主线，VS-03 暂不最终关闭 |
| 2026-12-27 | v1.0（GAP-005～007 修复方案） | 新增 `XY-PLAN-018`：整理 GAP-005/006/007 根因与修复方案、规范/整合原型约束、测试与文档同步清单；按主机实测分配主机 A（2 vCPU/3.9 GiB）实现+轻量验证+文档、主机 B（5 vCPU/8.2 GiB）桌面构建/根全量/真实 UI 复核，附资源估算与停止线；状态为待用户确认启动，未改业务代码 |
| 2026-12-27 | v1.0（GAP-005～007 修复完成） | `XY-IMPL-059`：GAP-005/006/007 修复完成并经主机 B 复核通过，桌面壳初检 `cargo fmt -- --check` 阻塞项由主机 A 修正；独立干净集成工作树合入 `task/vs03-gap-fix-a`（`9f9ad46`）与 `task/vs03-gap-fix-b`（`d35cab4`）并推送 `main`；VS-03 关闭为 A，GAP-005/006/007 登记改为已修复关闭；OBS-003/OBS-004②/GAP-004 仍未纳入 |
| 2026-12-27 | v1.0（用户决策与下一片） | 用户确认 OBS-003、OBS-004②、GAP-004 三项一起暂停（保留登记、不纳入当前修复）；按 VS-01～VS-21 顺序推进下一片 VS-04 找书加书架排查；同步核查并补齐 XY-PLAN-016 补充 12、XY-SPEC-003 v1.5 补充、XY-OVERVIEW-001 补记 15、索引 v4.92；未改生产代码 |
| 2026-12-27 | v1.0（VS-04 初检） | 阶段 2 下一片 VS-04 找书加书架完成主机 A 静态/轻量审计（基线 `main 797b3e8`）：`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、`o_explore` 6/0、`app lib` 25/0、fmt/两门禁通过；新增 `06_vs04_audit.md`、GAP-008（P1）与 GAP-009～012（P2）、OBS-005～007，同步切片矩阵/UI 增量矩阵/缺口登记/证据索引；初检不判 A，待 host-b 复核与用户确认修复批次，未改生产代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-04 主机 B 复核与集成） | 主机 B 基于 `7dc118d` 完成 `task/vs04-audit-b` @ `844fdca`（仅新增 `remote-vs04-b*`：37 张真实 UI 截图/日志/DB 快照）：桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项经 `nobody` 7/7 有效 411/0、`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、fmt/两门禁 0/0，真实 UI 主链路/重启通过；**GAP-008 P1 与 GAP-009～012 P2 全部确认**（无新增 D，补充 OBS-008，修正 GAP-010 真实源 UI 文案为「书源规则未匹配」）；同步 `06_vs04_audit.md` §7、01/02/03/04、README、索引 v4.94；VS-04 暂不判 A，待用户确认修复批次；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-04 决策与修复方案） | 新增 `XY-PLAN-019`：按用户决定 **GAP-012 移交 VS-16**；整理 GAP-008（P1 非法分组半写入）、GAP-009/010/011（P2）与 OBS-008 的根因/修复设计、规范与最新整合原型约束、文件与行数边界、主机 A/B 分工/资源估算/验收最小集及可直接转发提示词，状态为待确认启动；同步 `03_gap_register.md`、`06_vs04_audit.md`、`01/02/04`、`XY-OVERVIEW-001` 补记 16、README、总索引 v4.95；仅文档规划，未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-04 最终收口） | 主机 A `94c810f` 完成 N1～N3 修复；主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图）复核 N1/N2/N3 通过、GAP-008～011 + OBS-008 快速回归通过；自动化桌面壳 34 passed/2 ignored、根 418 passed/1 failed 既有 root 权限项 `nobody` 7/0 有效 419/0、`vs04_gap_fixes` 3/0、app lib 30/0、fmt/两门禁 0/0；独立干净集成工作树合并 `b4d840a`、`f6de6f0`，新增 `XY-IMPL-060` 并同步 `03_gap_register.md`、`06_vs04_audit.md §10`、`04_evidence_index.md §13`、`01/02`、`XY-PLAN-019/020`、`XY-OVERVIEW-001` 补记 18、`README.md`、总索引 v4.97；**GAP-008～011 + OBS-008 + N1～N3 关闭，VS-04 判 A**；GAP-012 移交 VS-16，暂停项/未纳入项不变，下一片 VS-05 待排查 |
| 2026-12-27 | v1.0（VS-05 主机 A 初检） | 阶段 2 下一片 VS-05 订阅阅读完成主机 A 静态/轻量初检（基线 `main 2091113`，分支 `task/vs05-audit-a`）：`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`net feed_fetch` 4/0、fmt/两门禁 0/0；新增 `07_vs05_audit.md`、**GAP-013（D-P1 文章手动标记已读无效/单页不可达且虚假成功）**、**GAP-014（D/E-P2 订阅错误文案英文前缀/内部细节并持久化）**、**GAP-015（D/UI-P2 添加成功弹窗/选中/筛选偏离整合原型，待 host-b 确认）**、OBS-009～011，同步 01/02/03/04、README、总索引与总览；VS-05 暂不判 A，待主机 B 复核与用户确认修复批次；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-06 主机 A 初检） | 因另一台主机暂不可用，主机 A 基于 `task/vs05-audit-a @ 5fa9943` 建 `task/vs06-audit-a` 继续 VS-06 基础维护静态/轻量初检：`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `08_vs06_audit.md`、**GAP-016（D/E-P2 维护页错误文案）**、**GAP-017（D/UI-P2 虚假「已取消恢复」）**、OBS-012～014，同步 01/02/03/04、README、总索引与总览；VS-05/VS-06 暂不判 A，待主机 B 复核；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-07 主机 A 初检） | 因另一台主机仍不可用，主机 A 基于 `task/vs06-audit-a @ daed518` 建 `task/vs07-audit-a` 继续 VS-07 统计与首页续读（合并 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准）静态/轻量初检：`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `09_vs07_audit.md`、**GAP-018（D/UI-P2 记录/全部记录/查看书架路由错绑）**、**GAP-019（D/E-P2 首页错误文案直出）**、**GAP-020（D/E-P2 今日一句写死原型引文与虚构书名）**、**GAP-021（D/UI-P2 损坏 goal 阻断本地聚合 + stale 误清）**、OBS-015～018，同步 01/02/03/04、切片表列规范化、README、总索引与总览；VS-05/VS-06/VS-07（含 VS-14/VS-20）暂不判 A，待主机 B 复核；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-08 主机 A 初检） | 因另一台主机仍不可用，主机 A 基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a` 继续 VS-08 书签静态/轻量初检：`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `10_vs08_audit.md`、**GAP-022（D/UI-P2「← 书架」实际回维护页）**、**GAP-023（D/UI-P2 排序说明与实际最近更新相反）**、**GAP-024（D/E-P2 书签错误文案直出英文/UUID）**、OBS-019/020，同步 01/02/03/04、切片表、README、总索引与总览；VS-05/06/07/08 暂不判 A，待主机 B 复核；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-09 主机 A 初检） | 因另一台主机仍不可用，主机 A 基于 `task/vs08-audit-a @ 10a7d4f` 建 `task/vs09-audit-a` 继续 VS-09 规则管理静态/轻量初检：`h_rules` 3/0、关联集成 4+2+2=8/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `11_vs09_audit.md`、**GAP-025（B/D-P2 词典编辑重名直出 SQLite UNIQUE）**、**GAP-026（D/E-P2 规则错误文案直出英文前缀/正则解析/内部 ID）**、**GAP-027（D/UI-P2 取消编辑/Esc/Alt+Left 误关整页）**、**GAP-028（D/UI-P2 规则页结构/文案偏离最新整合原型）**、**GAP-029（D/UI-P2 编辑器字段无可见标签）**、OBS-021～023，同步 01/02/03/04、切片表、README、总索引与总览；VS-05/06/07/08/09 暂不判 A，待主机 B 复核；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.0（VS-10 主机 A 初检） | 因另一台主机仍不可用，主机 A 基于 `task/vs09-audit-a @ c73b24c` 建 `task/vs10-audit-a` 继续 VS-10 替换净化应用静态/轻量初检：`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `12_vs10_audit.md`、**GAP-030（D+B-P2 刷新/重试当前章作用域按过滤后标题重判 Z→X）**、**GAP-031（D+B-P2 同 sort_order 启停/编辑顺序漂移 乙丙→丙丙）**、**GAP-032（B+D-P2 历史/外部空 pattern 正文膨胀）**、**GAP-033（D+E-P2 规则读取失败静默降级）**、**GAP-034（D/UI-P2 最新原型阅读选项「替换净化」入口缺失）** 与 OBS-025～026；同步 01/02/03/04、总索引 v5.03、OVERVIEW 补记 24、README；未改生产代码/UI/schema/依赖；VS-10 暂不判 A |
| 2026-12-27 | v1.0（VS-11 主机 A 初检） | 因另一台主机仍不可用，主机 A 基于 `task/vs10-audit-a @ 5009d83` 建 `task/vs11-audit-a` 继续 VS-11 换源静态/轻量初检：`j_book_switch` 2/0、`app lib` 30/0、fmt/两门禁 0/0、探针 1/0；新增 `13_vs11_audit.md`、**GAP-035（D/UI-P2 换源选项 8 项仅会话状态不传后端/toast 假生效）**、**GAP-036（D/UI+E-P2 顶部菜单校验作者/加载详情 no-op 且菜单/选项切换不写日志）**、**GAP-037（D-P2 逐条校验纯本地 520ms 计时模拟）**、**GAP-038（D/E-P2 换源错误文案直出英文前缀/detail_key）**、**GAP-039（B/D-P2 换源后旧章节缓存孤儿/删除已下载章节无后端）**、OBS-027～028；同步 01/02/03/04、总索引 v5.04、OVERVIEW 补记 25、README；未改生产代码/UI/schema/依赖；VS-11 暂不判 A |
| 2026-12-27 | v1.0（状态同步） | VS-12 书架管理主机 A 初检完成：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0；新增 GAP-040～045 与 OBS-029～030，更新状态行/适用基线/切片表/§8.8；VS-12 暂不判 A，主机 B 提示词见 `14_vs12_audit.md §7` |
| 2026-12-27 | v1.0（状态同步） | VS-13 本地导入与添加 URL 主机 A 初检完成：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 GAP-046（P1）～053 与 OBS-031～032，更新状态行/适用基线/切片表/§8.9；VS-13 暂不判 A，主机 B 提示词见 `15_vs13_audit.md §7`；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（状态同步） | VS-15 导出与诊断主机 A 初检完成：`n_export_diagnostics` 3/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11（22 张表）；新增 GAP-054（D+E-P2 报告仅 11/22 表计数且缺平台能力矩阵/最近错误摘要）、GAP-055（D+E-P2 UI 线程同步诊断导出）、GAP-056（D+UI-P2 失败后旧成功提示+绝对路径残留同屏）与 OBS-033；更新状态行/适用基线/切片表/§8.10；VS-15 暂不判 A，主机 B 提示词见 `16_vs15_audit.md §7`，同步 01/02/03/04/README/总索引 v5.07/OVERVIEW 补记 28；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（状态同步） | VS-16 发现页主机 A 初检完成：`o_explore` 6/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；GAP-012 确认仍存在，新增 GAP-057～062（均 P2：刷新源吞书单失败、分组筛选滞留空白、编辑弹层遮罩/固定高、放弃编辑确认不续动作、成功 message/stale 未接 UI 且旧消息残留、书源更新发现缓存不失效）与 OBS-034～036；更新状态行/适用基线/切片表/§8.11；VS-16 暂不判 A，主机 B 提示词见 `17_vs16_audit.md §7`，同步 01/02/03/04/README/总索引 v5.08/OVERVIEW 补记 29；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（状态同步） | VS-17 书架分组与编辑态主机 A 初检完成：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 GAP-063（D+UI+E-P2 待口径：S10/「默认」vs 最新原型模态/「未分组」/本数/限长）、GAP-064（D+UI-P2 移动/信息弹层缺遮罩拦截）、GAP-065（D+UI-P2 移动弹层 Esc 先退选择且残留）、GAP-066（D+UI-P2 换源后信息字段不刷新）、GAP-067（D+E-P2 0011 遗留内置影子组）与 OBS-037～039；更新状态行/适用基线/切片表/§8.12；VS-17 暂不判 A，主机 B 提示词见 `18_vs17_audit.md §7`，同步 01/02/03/04/README/总索引 v5.09/OVERVIEW 补记 30；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（状态同步） | VS-18 缓存查看与维护补全主机 A 初检完成：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；新增 GAP-068（D+B+UI-P2 当前章已缓存按本次命中+总条目推断，首次加载/他章残留误报）、GAP-069（D+E-P2 缓存概览/清理 UI 线程同步执行）、GAP-070（D+UI-P2 刷新/重载失败保留旧成功消息与错误同屏）、GAP-071（D+UI-P2 阅读页浮层清理失败不投影浮层错误/概览，全局错误条与浮层重叠待 host-b）与 OBS-040～042；更新状态行/适用基线/切片表/§8.13；VS-18 暂不判 A，主机 B 提示词见 `19_vs18_audit.md §7`，同步 01/02/03/04/README/总索引 v5.10/OVERVIEW 补记 31；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（VS-19 主机 A 初检） | VS-19 应用外观基础设置主机 A 只读初检完成：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；新增 GAP-074（D+UI-P2 书架密度紧凑仅改勾选/DB、`compact` 未使用、`XY-IMPL-024` 文档漂移）、GAP-075（D+E-P2 书架本地封面 UI 线程同步逐本加载且 `show_covers=false` 仍读，同 GAP-069 族）、GAP-076（D+UI-P2 全局主题切换保存失败无当前页可见反馈）与 OBS-043～044；编号避让 `main` GAP-072/073，自 GAP-074 起；更新状态行/适用基线/切片表/§8.14；VS-19 暂不判 A，主机 B 提示词见 `20_vs19_audit.md §7`，同步 01/02/03/04/README/总索引 v5.11/OVERVIEW 补记 32；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（VS-21 主机 A 初检） | VS-21 词典查词主机 A 只读初检完成：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；新增 GAP-077（D+UI-P2 词典浮层面板空白区点击穿透关闭）、GAP-078（D+E-P2 查词后台不可取消占用 4 worker AsyncTasks）、GAP-079（D+E-P2 非 RuleFailed 错误直拼英文/内部细节）与 OBS-045～048；编号避让 `main` GAP-072/073、VS-19 GAP-074～076/OBS-043～044，自 GAP-077/OBS-045 起；更新状态行/适用基线/切片表/§8.15；VS-21 暂不判 A，主机 B 提示词见 `21_vs21_audit.md §7`，同步 01/02/03/04/README/总索引 v5.12/OVERVIEW 补记 33；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（VS-06 主机 B 复核） | VS-06 主机 B 只读复核完成（`task/vs06-audit-b @ c16ddf8`，36 张截图/15 份日志/DB 快照）：桌面壳 34/0/2 ignored、根 418/1 既有 root 项 `nobody` 7/0 有效 419/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；确认 GAP-016/017 与 OBS-012/013/014，新增 GAP-080/081、原 OBS-013 升级 GAP-082；VS-06 暂不判 A；同步 `08_vs06_audit.md §8`、`remote-vs06-b*`、01/02/03/04/README/总索引 v5.13/OVERVIEW 补记 34；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（阶段 3 主机 A 初检） | 阶段 3「UI 改造增量专项追溯」主机 A 只读初检完成：基于 `task/vs21-audit-a @ 01472e3` 新建 `task/stage3-audit-a`；覆盖 `XY-PLAN-016 Phase 0–7`（重点 Phase 6A 设置子页/Phase 6B 搜索缓存日志浮层/Phase 7 滚动模式）与页面数据边界、Overlay 登记、异步、token、错误安全、原型一致性；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11；新增 **GAP-083（D+E-P2 搜索跳转/刷新/保存进度/日志失败直出原始错误）**、**GAP-084（D+UI-P2 搜索空白/未加载误判无结果+文案偏离规范）**、OBS-049（搜索逐键同步扫描）、OBS-050（原型日志上限 80/20 vs 30、XY-IMPL-050 未加 Phase 7 注记）、OBS-051（OBS-048 `AsyncTasks` 溢出更正）；阶段 3 暂不判定整体 A；同步 `22_stage3_audit.md`、01/02/03/04、README、总索引 v5.14、OVERVIEW 补记 35；后续新编号自 GAP-085/OBS-052 起；未改业务代码/UI/schema/依赖 |
| 2026-12-28 | v1.0（流程合并 + VS-07 接替复核） | 用户决定合并双主机任务、简化流程：§6 改为单轨综合只读审计 + 大内存集中补证；4 GiB 主机只跑静态/轻量测试/探针，重型任务预算 >2.5 GiB 即停止并登记；VS-07 `task/vs07-audit-b @ a60c237` 轻量复核全绿（`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0、schema v11），桌面壳编译 3.35 GiB/19 分钟未完成、真实 UI 0 张截图受限登记，GAP-018～021/OBS-015～018 仍存在，VS-07 暂不判 A；后续切片单轨推进，真实 UI 集中补证 |
| 2026-12-28 | v1.0（单轨 VS-08 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 624a54e` 复核 VS-08 书签：`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`app lib` 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-022/023/024 与 OBS-019/020 仍存在，无新增 GAP/OBS，VS-08 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `10_vs08_audit.md §8`、01/03/04、README、总索引 v5.17、`§8.20` |
| 2026-12-28 | v1.0（单轨 VS-09 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ d6c6ee8` 复核 VS-09 规则管理：`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-025～029、OBS-021～023 仍存在，无新增 GAP/OBS，VS-09 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `11_vs09_audit.md §9`、01/03/04、README、总索引 v5.18、`§8.21` |
| 2026-12-28 | v1.0（单轨 VS-10 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ ef4a702` 复核 VS-10 替换净化应用：`i_rule_application` 4/0、`h_rules` 3/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-030～034、OBS-025/026 仍存在，无新增 GAP/OBS，VS-10 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `12_vs10_audit.md §9`、01/03/04、README、总索引 v5.19、`§8.22` |
| 2026-12-28 | v1.0（单轨 VS-11 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 3c05f0f` 复核 VS-11 换源：`j_book_switch` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-035～039、OBS-027/028 仍存在，无新增 GAP/OBS，VS-11 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `13_vs11_audit.md §9`、01/03/04、README、总索引 v5.20、`§8.23` |
| 2026-12-28 | v1.0（单轨 VS-12 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 784de40` 复核 VS-12 书架管理：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-040～045、OBS-029/030 仍存在，无新增 GAP/OBS，VS-12 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `14_vs12_audit.md §9`、01/03/04、README、总索引 v5.21、`§8.24` |
| 2026-12-28 | v1.0（单轨 VS-13 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 05016bd` 复核 VS-13 本地导入与添加 URL：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-046～053、OBS-031/032 仍存在，无新增 GAP/OBS，VS-13 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `15_vs13_audit.md §9`、01/03/04、README、总索引 v5.22、`§8.25` |
| 2026-12-28 | v1.0（单轨 VS-15 轻量复核） | 按 §6 策略在 `task/stage3-audit-a @ 8fbc5fb` 复核 VS-15 导出与诊断：`n_export_diagnostics` 3/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-054～056、OBS-033 仍存在，无新增 GAP/OBS，VS-15 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `16_vs15_audit.md §9`、01/03/04、README、总索引 v5.23、`§8.26` |
| 2026-12-28 | v1.0（单轨 VS-16 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ bc5ebea` 复核 VS-16 发现页：`o_explore` 6/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-012、GAP-057～062、OBS-034～036 仍存在，无新增 GAP/OBS，VS-16 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证清单；同步 `17_vs16_audit.md §9`、01/03/04、README、总索引 v5.24、`§8.27` |
| 2026-12-28 | v1.0（单轨 VS-17 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 8c9b915` 复核 VS-17 书架分组与编辑态：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-063～067、OBS-037～039 仍存在，GAP-040～045 沿用 VS-12 结论，无新增 GAP/OBS；VS-17 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证；同步 `18_vs17_audit.md §9`、01/03/04、README、总索引 v5.25、`§8.28` |
| 2026-12-28 | v1.0（单轨 VS-18 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 50b350f` 复核 VS-18 缓存查看与维护补全：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-068～071、OBS-040～042、VS-06 GAP-016/017 仍存在，无新增 GAP/OBS；VS-18 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证；同步 `19_vs18_audit.md §9`、01/03/04、README、总索引 v5.26、`§8.29` |
| 2026-12-28 | v1.0（单轨 VS-19 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ f4ba64e` 复核 VS-19 应用外观基础设置：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-074～076、OBS-043～044、VS-06 GAP-016 同口径仍存在，无新增 GAP/OBS；VS-19 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证；同步 `20_vs19_audit.md §9`、01/03/04、README、总索引 v5.27、`§8.30` |
| 2026-12-28 | v1.0（单轨 VS-21 轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ d6a69c8` 复核 VS-21 词典查词：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-077～079、OBS-045～048 仍存在，无新增 GAP/OBS；VS-21 暂不判 A，真实 UI/桌面壳/全量进待大内存集中补证；同步 `21_vs21_audit.md §9`、01/03/04、README、总索引 v5.28、`§8.31` |
| 2026-12-28 | v1.0（阶段 3 单轨轻量复核） | 按 §6 单轨策略在 `task/stage3-audit-a @ 3ee8ac9` 复核阶段 3：`app lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0、fmt/两门禁 0/0、schema v11；源码复核 GAP-083/084、OBS-049～051 仍存在，Phase 6 三浮层静态接线通过，UI 专项项结论维持，无新增 GAP/OBS；阶段 3 整体暂不判 A，真实 UI/异常路径/慢章压测/UI 专项项点击进待大内存集中补证；同步 `22_stage3_audit.md §10`、`23_ui_increment_trace_matrix.md §7`、01/03/04、README、总索引 v5.29、`§8.32` |


## 8.19 状态同步（2026-12-28 双主机任务合并 + VS-07 接替受限复核）

- 流程调整：取消“主机 A 初检→主机 B 逐片复核”双轨串行，改为**单轨综合只读审计**（当前 4 GiB 主机完成静态/源码/轻量测试/探针/缺口登记），大内存任务（桌面壳 Slint 构建/测试、根 workspace 全量、Xvfb 真实 UI、Android/压力）进入**集中补证清单**，仅在 ≥8 GiB 主机可用时批量执行；4 GiB 主机不重复尝试重型构建。
- 大内存策略：所有 cargo `--offline -j 1`、串行单任务、共享 target、`--test-threads=1`、`CARGO_PROFILE_DEV_CODEGEN_UNITS=1`、`CARGO_PROFILE_DEV_DEBUG=0`；连续编译峰值 >2.5 GiB 或可用内存 <300 MiB 即停止并登记受限，不阻塞后续轻量审计。
- VS-07 接替复核：基于 `origin/task/vs07-audit-a @ 6d344e9` 建 `task/vs07-audit-b @ a60c237`（已推送并合入当前审计链），仅新增 `remote-vs07-b*`；定向自动化全部通过：`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`xy-reader-app --lib` 30/0、`xy-doctor` 7/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11。
- 受限登记：桌面壳 `cargo build` 尝试后 `rustc` RSS 约 3.35 GiB、cgroup 近 3.94 GiB、可用 16 MiB、无 swap，19 分钟未产出二进制，手动停止；桌面壳测试、根全量、真实 UI 截图/点击/DB 快照均未执行（0 张截图），详见 `remote-vs07-b.md`、`remote-vs07-b-build-memory.txt`。
- VS-07 复核结论：主机 A 初检的 GAP-018/019/020/021、OBS-015～018 经源码/现有探针再次核对仍存在，无新增自动化失败，无新增 GAP/OBS（编号仍自 GAP-085/OBS-052 起）；**真实 UI 与桌面壳/全量待集中大内存补证，VS-07 暂不判 A**。
- 后续队列简化为单轨：**VS-08→VS-09→VS-10→VS-11→VS-12→VS-13→VS-15→VS-16→VS-17→VS-18→VS-19→VS-21→阶段 3 复核**，每片在当前主机直接完成静态+轻量测试+探针并登记缺口；真实 UI/重型项统一追加到 `待大内存补证清单`，不再逐片输出双主机提示词。用户确认修复优先级后再启动修复批次。

## 8.32 状态同步（2026-12-28 阶段 3 单轨轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 3ee8ac9`；按 `§6` 单轨策略由 4 GiB 主机完成阶段 3 的静态/源码/轻量自动化复核，真实 UI/异常路径/长章压测/UI 专项项点击列入集中补证清单。
- 自动化：`xy-reader-app --lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-083（保存进度/结束会话/搜索跳转/刷新失败直拼 `{error}`，`reader_open_error` 取原 `last_error`，`ReadingError::user_message` 仅 `SourceFailed` 映射）仍存在；GAP-084（搜索 `has-query = query != ""`，空白与正文未加载误渲染「没有找到匹配内容」、文案未对齐「没有找到相关内容」）仍存在；OBS-049（逐键同步整章扫描无防抖/后台/上限）仍存在；OBS-050（原型日志 80/20 vs 规范/实现 30、`XY-IMPL-050` 滚动弱化注记滞后）仍存在；OBS-051（`AsyncTasks::spawn` 队列满溢出一次性线程、仅池关闭/线程创建失败 false 被忽略、结果回传失败忽略）仍存在。
- 静态通过：`ReaderSearchSheet`/`ReaderLogSheet`/`ReaderCacheSheet` 面板拦截 `TouchArea` 存在（词典仍缺，GAP-077 不重复）；`Overlay` 三浮层 priority 1、词典 7；`ui/pages` 直读 global 0；`23_ui_increment_trace_matrix.md` 的 UI 专项项结论维持；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：阶段 3 单轨轻量复核完成，整体暂不判 A（待用户确认 GAP-083/084 修复批次、OBS-050 文档收口与大内存真实 UI 补证）；证据 `host-a/stage3_single_*`、`22_stage3_audit.md §10`、`23_ui_increment_trace_matrix.md §7`、`04_evidence_index.md §44`；阶段 2/3 单轨只读复核全部完成，下一步待用户确认修复批次优先级或安排大内存集中补证。

## 8.31 状态同步（2026-12-28 单轨 VS-21 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ d6a69c8`；按 `§6` 单轨策略由 4 GiB 主机完成静态/源码/轻量自动化复核，真实 UI 列入集中补证清单。VS-01～VS-21 阶段 2 逐片单轨轻量复核至此覆盖完毕（VS-14 并入 VS-07）。
- 自动化：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0、`xy-reader-rule dictionary` 2/0、`xy-reader-store --lib` 20/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-077（`ReaderDictionarySheet` 面板无拦截 `TouchArea`，点查询词/释义/来源/底部说明穿透遮罩关闭）、GAP-078（`dispatch_dictionary_task` 仅 spawn+代次、无取消令牌；`DictionaryLookupTask` 无取消；`RealDictionaryExecutor` 仍 `SourceCancel::new()`、`_cancel` 未用；关闭/重试/换词/离页不中止在途请求）、GAP-079（`format_lookup_error` 非 `RuleFailed` 仍 `查词失败：{other}` 泄漏 `storage error:`/`invalid input:`/SQLite 细节）与 OBS-045（原型拼音/生词本/收起/本地词库 vs 现行候选 A）、OBS-046（滚动选区出视口 rect=0 仍 active、操作条固定左上）、OBS-047（XY-SPEC-003/XY-IMPL-026/XY-SPEC-004 旧夹具/旧路径/术语漂移）、OBS-048（忽略 `tasks.spawn` bool；队列满溢出一次性线程，仅池关闭/创建失败返回 false 致 Loading 永不回填）仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-21 单轨轻量复核完成，暂不判 A（待用户确认 GAP-077～079 修复批次/OBS-045 口径、大内存真实 UI 补证）；证据 `host-a/vs21_single_*`、`21_vs21_audit.md §9`、`04_evidence_index.md §43`；阶段 2 轻量复核收尾，下一步转阶段 3 复核/待大内存集中补证与修复批次确认。

## 8.30 状态同步（2026-12-28 单轨 VS-19 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ f4ba64e`；按 `§6` 单轨策略由 4 GiB 主机完成静态/源码/轻量自动化复核，真实 UI 列入集中补证清单。
- 自动化：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`xy-reader-app --lib` 30/0、`xy-reader-model settings` 14/0、`xy-reader-platform --lib system_theme` 2/0、`xy-reader-store --lib` 20/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-074（`ShelfBookCard compact` 仅声明/传参，卡片高度/封面/文字/网格未引用，舒适/紧凑视觉不变）、GAP-075（`load_cover_image` 同步 `Image::load_from_path`，`shelf_items_with_query` 每本无条件调用、不判断 `show_covers`、无缓存/代次，`refresh_shelf_view` 大量 UI 回调同步触发）、GAP-076（`run_appearance_action` 失败仅 stderr+`maintenance-appearance-error`，书架/发现/订阅/首页/导航无错误槽）与 OBS-043（卡片 256/行 34/标签 92px、PaperButton 38px 压缩、长错误单行 elide）、OBS-044（最新原型外观模态含预览/主题色/显示首页/恢复默认 vs 维护页内联基础四组）仍存在；VS-06 GAP-016 同口径沿用；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起（GAP-072/073 为历史 VS-05 编号）。
- 结论：VS-19 单轨轻量复核完成，暂不判 A（待用户确认 OBS-044 口径与 GAP-074～076 修复批次、大内存真实 UI 补证）；证据 `host-a/vs19_single_*`、`20_vs19_audit.md §9`、`04_evidence_index.md §42`；后续按队列继续 VS-21 词典查词。

## 8.29 状态同步（2026-12-28 单轨 VS-18 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 50b350f`；按 `§6` 单轨策略由 4 GiB 主机完成静态/源码/轻量自动化复核，真实 UI 列入集中补证清单。
- 自动化：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-068（当前章状态仍按 `content.cached && chapter_cache_entries > 0` 推断、无按章存在性查询）、GAP-069（`on_open_maintenance`/`on_refresh_cache`/`confirm_clear_cache`/阅读页浮层概览均同步 UI 线程，无 AsyncTasks/忙态/代次）、GAP-070（`refresh_cache_overview` 与 `reload_overview_after_clear` 失败保留旧 `cache_message`、界面错误/成功同屏）、GAP-071（阅读页清理失败只 `set_error_text`，不投影浮层错误/概览；全局条 y=height-220 绘制在浮层后）与 OBS-040～042、VS-06 GAP-016/017 仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-18 单轨轻量复核完成，暂不判 A（待用户确认 GAP-068～071 修复批次与大内存真实 UI 补证）；证据 `host-a/vs18_single_*`、`19_vs18_audit.md §9`、`04_evidence_index.md §41`；后续按队列继续 VS-19。

## 8.28 状态同步（2026-12-28 单轨 VS-17 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 8c9b915`；按 `§6` 单轨策略由 4 GiB 主机完成静态/源码/轻量自动化复核，真实 UI 列入集中补证清单。
- 自动化：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-063（S10 独立页/「默认」vs 最新原型书架内模态/「未分组」/本数 toast/无 maxlength，口径待确认）、GAP-064（移动分组/书籍信息弹层无全屏遮罩与面板 TouchArea 拦截）、GAP-065（路由 0 返回 selection 先于 move_menu，退出选择不清移动菜单、错误在遮罩下）、GAP-066（换源成功仅 `set_shelf_info_source`，目录/进度/作者/加入时间未重绑）、GAP-067（0011 仅改 name 未归一 `is_builtin/group_code`，摘要出现只读影子组、移动被拒）与 OBS-037～039 仍存在；既有 GAP-040～045 沿用 VS-12 单轨复核结论、本片未动；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-17 单轨轻量复核完成，暂不判 A（待用户确认 GAP-063 口径与 GAP-064～067 修复批次、大内存真实 UI 补证）；证据 `host-a/vs17_single_*`、`18_vs17_audit.md §9`、`04_evidence_index.md §40`；后续按队列继续 VS-18。

## 8.27 状态同步（2026-12-28 单轨 VS-16 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ bc5ebea`；按 `§6` 单轨策略不再等待 `task/vs16-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`o_explore` 6/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-012（跨源旧错误/stale 残留，仍存在未关闭）、GAP-057（刷新源吞书单失败虚假成功）、GAP-058（分组筛选滞留）、GAP-059（编辑来源弹层无遮罩拦截/固定高 396）、GAP-060（`on_open_sources` 干净也确认，确认/关闭不续动作；取消路径已判 dirty）、GAP-061（`entries_message`/`entries_stale` 未接 UI，旧成功消息不清）、GAP-062（发现缓存不随书源更新失效）及 OBS-034～036 仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-16 单轨轻量复核完成，暂不判 A（待用户确认 GAP-012/GAP-057～062 修复批次与大内存真实 UI 补证）；证据 `host-a/vs16_single_*`、`17_vs16_audit.md §9`、`04_evidence_index.md §39`；后续按队列继续 VS-17。

## 8.26 状态同步（2026-12-28 单轨 VS-15 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 8fbc5fb`；按 `§6` 单轨策略不再等待 `task/vs15-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`n_export_diagnostics` 3/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-054（报告仍仅 11/22 表计数，缺平台能力矩阵摘要与最近错误摘要）、GAP-055（`on_export_diagnostics` 在 Slint 回调同步执行 DB 计数+全量备份解析+写文件）、GAP-056（失败不清旧成功消息，错误横幅与旧绝对路径同屏）及 OBS-033（备份读取原始错误入报告、同毫秒同名覆盖、`fs::write` 非原子、文档滞后）仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-15 单轨轻量复核完成，暂不判 A（待用户确认 GAP-054～056 修复批次与大内存真实 UI/DB 补证）；证据 `host-a/vs15_single_*`、`16_vs15_audit.md §9`、`04_evidence_index.md §38`；后续按队列继续 VS-16。

## 8.25 状态同步（2026-12-28 单轨 VS-13 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 05016bd`；按 `§6` 单轨策略不再等待 `task/vs13-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-046（导入/URL 在 Slint 回调同步执行，P1）、GAP-047（错误直出英文/OS/示例 URL）、GAP-048（旧成功条残留双条并存）、GAP-049（URL 重导 `chapter_id` 置空未重定位）、GAP-050（`is_volume` 未在阅读/总数正确消费）、GAP-051（路径未规范化重复建书）、GAP-052（入口/独立页偏离原型模态）、GAP-053（未自动归「文学」组）及 OBS-031/032 仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-13 单轨轻量复核完成，暂不判 A（待用户确认 GAP-046～053 修复批次与大内存真实 UI/DB 补证）；证据 `host-a/vs13_single_*`、`15_vs13_audit.md §9`、`04_evidence_index.md §37`；后续按队列继续 VS-15（VS-14 已并入 VS-07）。

## 8.24 状态同步（2026-12-28 单轨 VS-12 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 784de40`；按 `§6` 单轨策略不再等待 `task/vs12-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-040（原型「移出保留本地文件/阅读进度缓存」vs 硬删清进度书签 + 缓存孤儿）、GAP-041（query 非空时「收起」无效）、GAP-042（置顶卡仍可拖拽/作落点并报 `invalid input:`）、GAP-043（错误文案直出内部 ID/裸 `{error}`）、GAP-044（删除确认遮罩缺满卡拦截）、GAP-045（空自定义分组仍套全局空态）及 OBS-029/030 仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-12 单轨轻量复核完成，暂不判 A（待用户确认 GAP-040～045 修复批次与大内存真实 UI/DB 补证）；证据 `host-a/vs12_single_*`、`14_vs12_audit.md §9`、`04_evidence_index.md §36`；后续按队列继续 VS-13。

## 8.23 状态同步（2026-12-28 单轨 VS-11 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 3c05f0f`；按 `§6` 单轨策略不再等待 `task/vs11-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`j_book_switch` 2/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-035（8 项换源选项仅会话位掩码，`SwitchBookSource::execute` 不接收 options）、GAP-036（`CHECK_AUTHOR`/`LOAD_DETAIL` 未读取，仅成功换源写日志）、GAP-037（520ms 本地计时按 `chapter_count` 判可用/失败）、GAP-038（错误直出 `invalid input:`/`book not found:` 与 `{error}`）、GAP-039（换源路径无缓存清理/旧 `chapter_id` 孤儿/删除已下载章节无后端）及 OBS-027/028 仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-11 单轨轻量复核完成，暂不判 A（待用户确认 GAP-035～039 修复批次与大内存真实 UI 补证）；证据 `host-a/vs11_single_*`、`13_vs11_audit.md §9`、`04_evidence_index.md §35`；后续按队列继续 VS-12。

## 8.22 状态同步（2026-12-28 单轨 VS-10 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ ef4a702`；按 `§6` 单轨策略不再等待 `task/vs10-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`i_rule_application` 4/0、`h_rules` 3/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-030（`begin_retry_current` 复用已过滤标题致作用域重判）、GAP-031（`updated_at DESC` 次排序 + 启停更新 `updated_at` 致顺序漂移）、GAP-032（空 pattern 运行期膨胀）、GAP-033（规则读取失败静默降级）、GAP-034（阅读页缺「替换净化」入口）及 OBS-025（过滤后偏移续读漂移）、OBS-026（每次加载重编译正则）仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-10 单轨轻量复核完成，暂不判 A（待用户确认 GAP-030～034 修复批次与大内存真实 UI 补证）；证据 `host-a/vs10_single_*`、`12_vs10_audit.md §9`、`04_evidence_index.md §34`；后续按队列继续 VS-11。

## 8.21 状态同步（2026-12-28 单轨 VS-09 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ d6c6ee8`；按 `§6` 单轨策略不再等待 `task/vs09-audit-b`，由 4 GiB 主机完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-app --lib` 30/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码复核：GAP-025（`save_dict_rule` UPDATE 分支仍直出 SQLite UNIQUE）、GAP-026（`RuleFeature` `user_message()` + Binder `to_string()` + 正则英文解析直出）、GAP-027（取消编辑仍 `RuleNavAction::Close` 退整页）、GAP-028（规则中心三分类/卡片/术语/说明与最新原型结构差异）、GAP-029（字段主要靠 placeholder，超时/排序预填裸值无持久标签）及 OBS-021（旧成功条）、OBS-022（`timeout_ms` 未消费）、OBS-023（TXT 坏正则可保存）均仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-09 单轨轻量复核完成，暂不判 A（待用户确认 GAP-025～029 修复批次与大内存真实 UI 补证）；证据 `host-a/vs09_single_*`、`11_vs09_audit.md §9`、`04_evidence_index.md §33`；后续按队列继续 VS-10。

## 8.20 状态同步（2026-12-28 单轨 VS-08 轻量复核）

- 基线：当前审计链 `task/stage3-audit-a @ 624a54e`；按 `§6` 单轨策略不再等待 `task/vs08-audit-b`，由 4 GiB 主机直接完成静态/轻量自动化复核，真实 UI 归入集中补证清单。
- 自动化：`g_bookmarks` 3/0、`j_book_switch` 2/0、`k_bookshelf_management` 2/0、`l_local_import` 6/0、`p_bookshelf_groups` 5/0、`q_cache_maintenance` 3/0、`t_vs21_dictionary` 2/0、`xy-reader-app --lib` 30/0、`xy-doctor` 7/0；根/桌面壳 fmt exit 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11 无 `0012+`。
- 源码/旧探针复核：GAP-022（`BookmarksPage.slint:44`「← 书架」+ `routes.back()` 回维护页）、GAP-023（说明称按书籍/位置排序，实际全局 `updated_at DESC`）、GAP-024（Feature/Binder/抽屉错误直出英文前缀与 UUID）、OBS-019（`excerpt` 模糊恢复未实现）、OBS-020（旧成功 message 残留）均仍存在；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起。
- 结论：VS-08 单轨轻量复核完成，暂不判 A（待用户确认 GAP-022/023/024 修复批次与大内存真实 UI 补证）；证据 `host-a/vs08_single_*`、`10_vs08_audit.md §8`、`04_evidence_index.md §32`；后续按队列继续 VS-09。

## 8.18 状态同步（2026-12-28 阶段 3 补充：Phase 0–7 全量 UI 增量矩阵 + UI 专项项）

- 目标：补齐阶段 3「对 `XY-PLAN-016 Phase 0–7` 与 `XY-IMPL-044/050/051/053` 新增/变更的每个 UI callback、属性、Route、Overlay 建立逐项链路；无切片归属的登记 UI 专项项」要求；基线 `task/stage3-audit-a @ 0dfcfa9`，仅改审计文档/证据，不改业务代码/UI/schema/依赖、不推 main。
- 产出：新增 `23_ui_increment_trace_matrix.md` 与 `host-a/stage3_ui_increment_checks.txt`；覆盖 Phase 0（基线/对照清单）、Phase 1（根壳/导航/账户菜单9项/共享控件/首页）、Phase 2（书架）、Phase 3（发现）、Phase 4（订阅双栏/动态分类/资源详情/Route16/舞台Route17/五类舞台/添加弹窗）、Phase 5（书源管理双栏/校验/导入弹窗）、Phase 6A/6B/7（沿用 `22_stage3_audit.md` GAP-083/084、OBS-049～051）与 §12 回归项。
- 静态核对：`navigation.rs` 0～17 共 18 Route 在 `app.slint` 一一挂载；14 个 `Overlay` 枚举 priority 与 `XY-DESIGN-006 §4.7` 一致；`XY-ARCH-008`/`XY-SPEC-003 v1.5` 已登记 Phase4 新 Route16/17、Phase5 无新 Route/Overlay、Phase6A 无新 Overlay、Phase6B 新增 `Overlay::ReaderSearch`；页面直读 `*Ui` global 0；`app.slint=742`（≤760）、`ui_gate` 0/0、`engine_gate` v1.6 0/0、schema v11。
- UI 专项项（不占 GAP/OBS 编号、无新 D 缺口）：**UI-P1-01** 根壳桌面4/窄屏5导航、账户菜单9项、共享控件/token（静态回调均非 no-op；后6项维护入口 VS-06 B 已验，前3项分别落 VS-03/09/21；待 B 阶段 3 补 9 项逐点击/三尺寸/115%）；**UI-P4-01** 订阅资源详情 Route16/舞台 Route17（VS-05 已归档，补三尺寸/115%/逐级返回/Alt+Left/重启恢复）；**UI-P6-01** 阅读回归浮层（目录书签/三点菜单/换源/字体详情/词典各主路径与 Esc/遮罩）；**UI-P7-01** Phase 7 未逐项重放清单（订阅四类舞台/书源导入/账户菜单其他子页/词典六态）证据补证，不伪造通过。
- 编号：本补充未新增 GAP/OBS，后续新问题仍自 **GAP-085 / OBS-052** 起；阶段 3 暂不判定整体 A；host-b 阶段 3 提示词已在 `22_stage3_audit.md §7` 追加 `23_ui_increment_trace_matrix.md §4` 清单。
- 主机分工：主机 A 已完成阶段 2 全切片初检、阶段 3 初检与 UI 全量矩阵/专项项登记；主机 B 继续队列 VS-07→…→VS-21，随后执行 `task/stage3-audit-b`（基于最新 `origin/task/stage3-audit-a`，只新增 `remote-stage3-b*` 证据）；用户确认 GAP-083/084 修复批次与 OBS-050 文档/原型口径。
| 2026-12-28 | v1.0（阶段 3 UI 增量矩阵补充） | 新增 `23_ui_increment_trace_matrix.md`、`host-a/stage3_ui_increment_checks.txt`：Phase 0–7 全量 UI 增量逐项链路 + 4 个 UI 专项项（UI-P1-01 根壳/账户菜单9项/共享控件、UI-P4-01 订阅 Route16/17/舞台、UI-P6-01 阅读回归浮层、UI-P7-01 Phase7 未重放清单）；18 Route/14 Overlay 静态核对、`app.slint=742`、`ui_gate` 0/0、`engine_gate` 0/0、schema v11；无新增 GAP/OBS，编号仍自 GAP-085/OBS-052 起；同步 01/02/03/04、README、总索引 v5.15、OVERVIEW 补记 36；阶段 3 暂不判定整体 A |
