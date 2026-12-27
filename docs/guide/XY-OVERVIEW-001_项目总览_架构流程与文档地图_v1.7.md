# XY-OVERVIEW-001：星阅项目总览、架构、流程与文档地图 v1.7

> **VS-19 应用外观基础设置主机 A 初检补记（2026-12-28，`XY-PLAN-017` 阶段 2，基于 `task/vs18-audit-a @ 68520ef`，分支 `task/vs19-audit-a`，索引 v5.11，补记 32）**：主机 A 完成 VS-19 应用外观基础设置（`XY-IMPL-024` + 最新整合原型「我的→外观」模态对照，遵守 `XY-PLAN-016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.12`、`XY-SPEC-004` VS-19 范围注记、`XY-SPEC-007 v2.0/v2.1`、`XY-ENG-001/002`）静态/轻量初检（`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11），未改业务代码/UI/schema/依赖。主题三档/跟随系统降级、字体缩放三档仅壳层、书架封面开关、保存失败保留旧值、损坏 JSON 不覆盖、`appearance.settings`/`reader.settings` 隔离、备份恢复重载、侧栏主题切换真实走 Feature 均通过；新增 **GAP-074（D+UI-P2 书架密度舒适/紧凑仅改勾选与 DB 值，`ShelfBookCard.compact` 在布局中 0 引用、书架视觉完全不变，`XY-IMPL-024 §1` 高度描述漂移）**、**GAP-075（D+E-P2 同 GAP-069 族：书架本地封面 UI 回调逐本同步 `Image::load_from_path`、无缓存/后台/代次且 `show_covers=false` 仍加载，违反 `XY-ARCH-011 §1.2`）**、**GAP-076（D+UI-P2 全局主题切换保存失败仅写维护页错误槽、当前页无可见反馈）** 与 **OBS-043～044**（维护页外观区固定 256px/行 34px/标签 92px/38px 按钮压缩、115% 裁切与错误 elide 待 host-b；最新原型外观模态含预览/主题色/显示首页/恢复默认 vs 当前维护页基础子集，范围注记已排除，待用户确认口径）；编号避让 `main` 已占 GAP-072/073，自 GAP-074/OBS-043 起；VS-06 GAP-016/017、OBS-013 不重复；VS-19 暂不判 A，待主机 B 复核（提示词 `20_vs19_audit.md §7`，排在 VS-18 后）与用户确认修复批次；详表 `docs/test/evidence/ui-backend-audit-20261227/20_vs19_audit.md`、`host-a/vs19_*`。

> **VS-18 缓存查看与维护补全主机 A 初检补记（2026-12-28，`XY-PLAN-017` 阶段 2，基于 `task/vs17-audit-a @ e9e8a70`，分支 `task/vs18-audit-a`，索引 v5.10，补记 31）**：因另一台主机仍不可用，主机 A 完成 VS-18 缓存查看与维护补全（`XY-IMPL-023` + `XY-IMPL-051` 阅读页离线缓存浮层 + 最新整合原型账户菜单缓存入口/维护页/阅读页缓存段落，遵守 `XY-PLAN-006/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`）静态/轻量初检（`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11），未改业务代码/UI/schema/依赖。主链路（六分类概览/Other 兜底、按类/全部清理、失败保留行并报阶段+key、二次确认、维护页缓存卡/分项行、阅读页缓存浮层诚实未接逐章/缓存全部、成功 toast/日志）通过；新增 **GAP-068（D+B+UI-P2 探针确认：当前章已缓存/未缓存按本次命中+总条目>0 推断，首次加载/他章残留误报）**、**GAP-069（D+E-P2 缓存概览/清理在 UI 线程同步执行，未走 AsyncTasks）**、**GAP-070（D+UI-P2 刷新/重载失败保留旧成功消息与错误同屏）**、**GAP-071（D+UI-P2 阅读页浮层清理失败不投影浮层错误/概览，改写全局错误条并与浮层重叠，待 host-b 确认）** 与 **OBS-040～042**；VS-06 GAP-016/017、OBS-012～014 沿原编号不重复；VS-18 暂不判 A，待主机 B 复核与用户确认修复批次；详表 `docs/test/evidence/ui-backend-audit-20261227/19_vs18_audit.md`、`host-a/vs18_*`。

> **VS-17 书架分组与编辑态主机 A 初检补记（2026-12-28，`XY-PLAN-017` 阶段 2，基于 `task/vs16-audit-a @ 14c1c3c`，分支 `task/vs17-audit-a`，索引 v5.09，补记 30）**：因另一台主机仍不可用，主机 A 完成 VS-17 书架分组与编辑态（`XY-IMPL-022` + 最新整合原型书架/分组/选择/拖拽/信息/换源/订阅源段落，遵守 `XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001/002`）静态/轻量初检（`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/两门禁 0/0、schema v11），未改业务代码/UI/schema/依赖。主链路（虚拟内置/自定义分组 CRUD 校验排序删除保书、选择模式批量移动删除、拖拽事务/置顶边界、信息字段/UTC+8 时间、书架换源事务、S10 路由与 `window-state.conf` 恢复、0011 非法名迁移）通过；新增 **GAP-063（D+UI+E-P2 待产品口径：独立页 S10/「默认」vs 最新原型模态/「未分组」/本数 toast/前端限长）**、**GAP-064（D+UI-P2 移动/信息弹层缺遮罩与面板拦截可穿透且遮罩不关闭）**、**GAP-065（D+UI-P2 移动弹层 Esc/返回先退选择且弹层残留）**、**GAP-066（D+UI-P2 换源成功后信息弹层仅刷新来源，目录/进度等仍旧值）**、**GAP-067（D+E-P2 0011 遗留真实内置行出现只读影子组且移动被拒，探针确认）** 与 **OBS-037～039**；VS-12 GAP-040～045 沿原编号不重复；VS-17 暂不判 A，待主机 B 复核与用户确认修复批次；详表 `docs/test/evidence/ui-backend-audit-20261227/18_vs17_audit.md`、`host-a/vs17_*`。

> **VS-15 导出与诊断主机 A 初检补记（2026-12-28，`XY-PLAN-017` 阶段 2，基于 `task/vs13-audit-a @ 91ad38d`，分支 `task/vs15-audit-a`，索引 v5.07）**：因另一台主机仍不可用，主机 A 完成 VS-15 导出与诊断只读初检（`n_export_diagnostics` 3/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11；22 张表）；主链路报告生成/写独立目录/真实版本注入/不含正文/最近备份失败不阻断/失败明确报错通过；新增 **GAP-054（D+E-P2 报告仅 11/22 表计数且缺平台能力矩阵/最近错误摘要）**、**GAP-055（D+E-P2 UI 线程同步诊断导出）**、**GAP-056（D+UI-P2 失败后旧成功提示+绝对路径残留同屏）** 与 **OBS-033（报告最近备份失败行原始错误、同毫秒覆盖/非原子写、`XY-IMPL-016` 旧路径滞后）**；VS-06 已登记 GAP-016/017、OBS-012～014 不重复；VS-15 暂不判 A，待主机 B 复核与用户确认；详表 `docs/test/evidence/ui-backend-audit-20261227/16_vs15_audit.md`。

> **VS-13 本地导入与添加 URL 主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs12-audit-a @ 8305bac`，分支 `task/vs13-audit-a`，索引 v5.06）**：因另一台主机仍不可用，主机 A 完成 VS-13 本地导入与添加 URL（`XY-IMPL-014` + TXT 卷规则 `is_volume` 消费 + 最新整合原型书架「添加本地书籍」对照，遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型）静态/轻量初检（`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；临时探针 1/0，源码已删、`host-a/vs13_probe.txt`；schema v11），未改业务代码/UI/schema/依赖。新增 **GAP-046（D+E-P1 导入/URL 在 UI 回调同步执行未走 AsyncTasks，含网络抓取/多次整本解码）**、**GAP-047（D+E-P2 导入错误直出英文前缀/OS 错误/示例 URL）**、**GAP-048（D+UI-P2 成功提示在后续失败后残留与错误条并存）**、**GAP-049（D+B-P2 URL 重导更新目录后旧进度/书签 chapter_id 被置空未重定位）**、**GAP-050（D+B+UI-P2 卷规则卷条计入章数/提示并可打开空白页）**、**GAP-051（D+B-P2 同文件路径变体重复建书）**、**GAP-052（D+UI+E-P2 独立页「导入 / URL」与最新原型「添加本地书籍」模态不一致）**、**GAP-053（D+B+UI-P2 未按原型归入「文学」优先分组/成功反馈未对齐）**，观察 OBS-031～032；详表 `docs/test/evidence/ui-backend-audit-20261227/15_vs13_audit.md`（含主机 B 可转发提示词 §7）；**VS-05～VS-13 暂不判 A**，待主机 B 复核与用户确认修复口径；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-12 书架管理主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs11-audit-a @ 34d93f0`，分支 `task/vs12-audit-a`，索引 v5.05）**：因另一台主机仍不可用，主机 A 完成 VS-12 书架管理（`XY-IMPL-013` + 当前书架页叠加 VS-17 分组/编辑态/拖拽/信息/书架换源 + `XY-IMPL-046` Phase 2 视觉，遵守 `XY-DESIGN-004 §1.2`/`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-006/007`、`XY-ENG-001 §7.3` 与最新整合原型）静态/轻量初检（`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；临时探针 1/0，源码已删、`host-a/vs12_probe.txt`；schema v11），未改业务代码/UI/schema/依赖。新增 **GAP-040（D+UI+E-P2 最新原型移出保留进度缓存 vs 硬删级联进度书签 + 删除后章节缓存孤儿）**、**GAP-041（D+UI-P2 搜索收起在 query 非空时无效）**、**GAP-042（D+UI-P2 置顶卡仍可拖拽/落点并报英文前缀）**、**GAP-043（D+E-P2 书架错误文案直出英文/内部 ID）**、**GAP-044（D+UI-P2 删除确认遮罩无指针拦截可穿透，待 host-b 复核）**、**GAP-045（D+UI-P2 空自定义分组误套全局空态文案）**，观察 OBS-029～030；详表 `docs/test/evidence/ui-backend-audit-20261227/14_vs12_audit.md`（含主机 B 可转发提示词 §7）；**VS-05～VS-12 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-11 换源主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs10-audit-a @ 5009d83`，分支 `task/vs11-audit-a`，索引 v5.04）**：因另一台主机仍不可用，主机 A 完成 VS-11 换源（`XY-IMPL-012`/`XY-IMPL-044` 叠加 `XY-DESIGN-006 §4.1–§4.9`、`XY-ENG-001 §7.3`、`XY-SPEC-007` 与最新整合原型换源段落）静态/轻量初检（`j_book_switch` 2/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-035（D/UI-P2 换源选项 8 项仅会话状态不传后端、toast 假生效）**、**GAP-036（D/UI+E-P2 顶部菜单校验作者/加载详情 no-op、菜单/选项切换不写日志）**、**GAP-037（D-P2 逐条校验纯本地 520ms 计时）**、**GAP-038（D/E-P2 换源错误文案直出英文前缀/detail_key）**、**GAP-039（B/D-P2 换源后旧章节缓存孤儿/删除已下载章节无后端）**，观察 OBS-027（详情失败候选静默丢弃/目录失败无原因）/OBS-028（切换失败旧消息与错误并存）；详表 `docs/test/evidence/ui-backend-audit-20261227/13_vs11_audit.md`（含主机 B 可转发提示词 §7）；**VS-05～VS-11 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-10 替换净化应用主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs09-audit-a @ c73b24c`，分支 `task/vs10-audit-a`，索引 v5.03）**：因另一台主机仍不可用，主机 A 完成 VS-10 替换净化应用（`XY-IMPL-011` 叠加 `XY-ENG-001 §7.3`、`XY-SPEC-006/007`、`XY-DESIGN-004/005/006` 与最新整合原型阅读选项段落）静态/轻量初检（`i_rule_application` 4/0、`h_rules` 3/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-030（D+B-P2 刷新/重试当前章作用域按过滤后标题重判 `Z`→`X`）**、**GAP-031（D+B-P2 同 sort_order 启停/编辑顺序漂移 `乙丙`→`丙丙`）**、**GAP-032（B+D-P2 历史/外部空 pattern 正文膨胀）**、**GAP-033（D+E-P2 规则读取失败静默降级）**、**GAP-034（D/UI-P2 最新原型阅读选项「替换净化」入口缺失）**，观察 OBS-025（过滤坐标续读漂移，记录已声明 clamp）/OBS-026（重复编译正则，旧审计 10-3）；详表 `docs/test/evidence/ui-backend-audit-20261227/12_vs10_audit.md`（含主机 B 可转发提示词 §7）；**VS-05/VS-06/VS-07/VS-08/VS-09/VS-10 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。
>
> **VS-09 规则管理主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs08-audit-a @ 10a7d4f`，分支 `task/vs09-audit-a`，索引 v5.02）**：因另一台主机仍不可用，主机 A 完成 VS-09 规则管理（`XY-IMPL-010` 叠加 `XY-IMPL-020 §7.3/§10`、`XY-DESIGN-004/005/006`、`XY-PLAN-016` 与最新整合原型规则段落）静态/轻量初检（`h_rules` 3/0、`i_rule_application` 4/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-025（B/D-P2 词典规则编辑重名直出 SQLite UNIQUE 错误）**、**GAP-026（D/E-P2 规则错误文案直出英文前缀/正则多行解析/内部 ID/SQLite 细节）**、**GAP-027（D/UI-P2 取消编辑/Esc/Alt+Left 误关整页）**、**GAP-028（D/UI-P2 规则页结构/文案偏离最新整合原型）**、**GAP-029（D/UI-P2 编辑器字段无可见标签、超时/排序裸值）**，观察 OBS-021（旧成功条与错误并存）/OBS-022（`timeout_ms` 存而未用）/OBS-023（TXT 坏正则保存不校验）；详表 `docs/test/evidence/ui-backend-audit-20261227/11_vs09_audit.md`（含主机 B 可转发提示词 §7）；**VS-05/VS-06/VS-07/VS-08/VS-09 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。
>
> **VS-08 书签主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs07-audit-a @ 6d344e9`，分支 `task/vs08-audit-a`，索引 v5.01）**：因另一台主机仍不可用，主机 A 完成 VS-08 书签静态/轻量初检（`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-022（D/UI-P2 独立书签页「← 书架」实际回设置与维护页）**、**GAP-023（D/UI-P2 独立页说明称按书籍与阅读位置排序、实际全局按最近更新排序）**、**GAP-024（D/E-P2 书签错误文案直出英文前缀/内部细节/UUID）**，观察 OBS-019/020；详表 `docs/test/evidence/ui-backend-audit-20261227/10_vs08_audit.md`（含主机 B 可转发提示词 §7）；**VS-05/VS-06/VS-07/VS-08 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。
>
> **VS-07 统计与首页续读（含 VS-14/VS-20 首页）主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs06-audit-a @ daed518`，分支 `task/vs07-audit-a`，索引 v5.00）**：因另一台主机仍不可用，主机 A 完成 VS-07 统计与首页续读并合并核对 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准静态/轻量初检（`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-018（D/UI-P2 首页阅读记录/「全部记录」错绑 recent 与维护页入口「查看书架」回维护页）**、**GAP-019（D/E-P2 首页错误文案直出英文前缀/源失败内部细节）**、**GAP-020（D/E-P2 今日一句写死原型引文与《山河入卷》第二章）**、**GAP-021（D/UI-P2 损坏 `reading.goal` 阻断本地聚合且 stale 误清）**，观察 OBS-015～018；详表 `docs/test/evidence/ui-backend-audit-20261227/09_vs07_audit.md`（含主机 B 可转发提示词 §7）；**VS-05/VS-06/VS-07（含 VS-14/VS-20）暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-06 基础维护主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基于 `task/vs05-audit-a @ 5fa9943`，分支 `task/vs06-audit-a`，索引 v4.99）**：因另一台主机暂不可用，主机 A 完成 VS-06 基础维护（`XY-IMPL-007` 叠加 VS-15 诊断导出/VS-18 缓存概览与清理/VS-19 应用外观基础设置）静态/轻量初检（`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-016（D/E-P2 维护页错误文案直出英文前缀/OS 错误/缓存 key/本地绝对路径）**、**GAP-017（D/UI-P2 关闭维护页重进备份区虚假显示「已取消恢复」）**，观察 OBS-012～014；详表 `docs/test/evidence/ui-backend-audit-20261227/08_vs06_audit.md`（含主机 B 可转发提示词 §7）；**VS-05/VS-06 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-05 订阅阅读主机 A 初检补记（2026-12-27，`XY-PLAN-017` 阶段 2，基线 `main 2091113`，分支 `task/vs05-audit-a`，索引 v4.98）**：主机 A 静态五层链路/轻量测试/只读探针完成（`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、app lib 30/0、net feed_fetch 4/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0；探针 1/0，源码已删），未改业务代码/UI/schema/依赖。新增 **GAP-013（D-P1 文章「标记已读」无效且虚假成功、单页文章不可达）**、**GAP-014（D/E-P2 订阅错误文案直通英文前缀/完整 URL 并写入 `last_update_error`）**、**GAP-015（D/UI-P2 添加成功不关闭弹窗/不选中新源/失败筛选隐藏新源，待 host-b 确认）**，观察 OBS-009～011；详表 `docs/test/evidence/ui-backend-audit-20261227/07_vs05_audit.md`（含主机 B 可转发提示词 §7）；**VS-05 暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停。

> **VS-04 修复最终收口并判 A 补记（2026-12-27，`XY-IMPL-060`，`XY-PLAN-019` / `XY-PLAN-020`，索引 v4.97）**：主机 A `task/vs04-gap-fix-a @ 94c810f` 完成 GAP-008（写前分组校验零写入）、GAP-009（详情消息纯助手）、GAP-010 + OBS-008（搜索/发现空词与错误态空占位/状态投影）、GAP-011（`safe_error_text` 安全中文）及主机 B 复核新增 N1（搜索错误态透明弹性占位）/N3（空词清输入框）/N2（发现空源态提示/chips 非拉伸 + 透明占位）；主机 B 首轮 `task/vs04-gap-fix-b @ bf26521`（37 张截图）确认 GAP 修复生效并发现 N1～N3，二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图）确认 N1/N2/N3 全部通过且 GAP 快速回归通过；自动化桌面壳 **34 passed / 0 failed / 2 ignored**、根 **418 passed / 1 failed**（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 7/0，有效 **419/0**，不宣称 root 全绿）、`vs04_gap_fixes` 3/0、app lib 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0；独立干净集成工作树合并 `b4d840a`、`f6de6f0` 并推送 `main`；**GAP-008/009/010/011 + OBS-008 + N1/N2/N3 全部关闭，VS-04 判定为 A**；GAP-012 移交 VS-16；OBS-003/OBS-004②/GAP-004 暂停；OBS-005/006/007 未纳入；下一片 **VS-05** 待排查；证据 `docs/test/evidence/vs04-gap-fix-20261227/`，实施记录 `XY-IMPL-060`；受限未执行项见 `XY-IMPL-060 §4`。

> **VS-03 排查与修复补记（2026-12-27，基线 `main 092bac2`）**：`XY-PLAN-017` 排查进行中，阶段 0、VS-01/VS-02 校准与 VS-03 书源就绪完成；`XY-PLAN-018`/`XY-IMPL-059` 修复 GAP-005/006/007 并经主机 B 复核（桌面壳 **28 passed / 2 ignored**、根 **410 passed / 1 failed** 既有 root 权限项、`nobody` 7/7 有效 **411/0**、真实 UI 25 张截图）后合入 `main`，**VS-03 判 A、GAP-005/006/007 关闭**；用户确认 **OBS-003、OBS-004②、GAP-004 三项一起暂停**（保留登记），下一片 **VS-04 找书加书架**待排查；`XY-PLAN-016` 升补充 12、`XY-SPEC-003 v1.5` 补书源修复后口径、索引升 v4.92；未改生产代码/schema/依赖。

> **VS-04 修复方案补记（2026-12-27，`XY-PLAN-019`，基线 `main 2c75a84`，仅规划未改业务代码）**：用户确认 **GAP-012 移交 VS-16**；GAP-008（P1 非法分组半写入）、GAP-009（详情加载消息残留）、GAP-010 + OBS-008（搜索/发现空关键词与错误态占位）、GAP-011（安全中文错误映射）方案已整理为 `XY-PLAN-019`（状态：已整理·待确认启动）；方案明确架构/UI/文档规范与最新整合原型约束、不改 schema v11/依赖/`BookDetailPage.slint`、`app.slint`≤760、新文件≤400 行与 `explore.rs` 795/`features/explore/feature.rs` 478 棘轮不增长、主机 A/B 分工与资源估算（非实测）、真实 UI 验收最小集、文档同步清单与可直接转发提示词（§8）；`OBS-005` 随 GAP-004 暂停，`OBS-006`/`OBS-007` 默认不纳入；VS-04 仍暂不判 A；同步缺口登记/审计/矩阵/索引/README/总索引 v4.95；未改业务代码/UI/schema/依赖。

> **VS-04 修复实施与 N1～N3 补记（2026-12-27，`XY-PLAN-019` / `XY-PLAN-020`）**：主机 A 在 `task/vs04-gap-fix-a @ b269e10` 完成 GAP-008（写前分组校验零写入）、GAP-009（详情消息纯助手）、GAP-010 + OBS-008（搜索/发现空词与状态投影）、GAP-011（`safe_error_text` 安全中文）实现与轻量验证（`vs04_gap_fixes` 3/0、app lib 30/0、回归 1/0、6/0、2/0、fmt/两门禁 0/0、桌面 `cargo check --tests` exit 0）；主机 B 在 `task/vs04-gap-fix-b @ bf26521` 复核上述行为修复均真实生效（桌面壳 34 passed/2 ignored、根 412 passed/1 failed 既有 root 权限项 `nobody` 同二进制 7/7 有效 413/0、app lib 30/0、`xy-doctor` 7/0、真实 UI 37 张截图），并新增 **N1（P2 搜索错误态隐藏占位后横幅贴底）/N3（P3 空白关键词输入框未清空）/N2（P3 宽屏发现空源态提示后分组 chips 下坠）**；用户确认 N1、N3、N2 一起修，方案 `XY-PLAN-020` 已落库（规范/最新整合原型约束、根因/修复设计、主机 A/B 分工与资源估算、验收最小集、可转发提示词，状态：已确认启动·主机 A 实施中，主机 B 复核待执行）；GAP-012 仍移交 VS-16；OBS-003/OBS-004②/GAP-004 暂停；VS-04 暂不判 A；同步缺口登记/审计 §9/矩阵/证据索引 §12/README/索引 v4.96。

> **M5-5 补记（2026-12-27，`task/m5-5-417d314`，基线 `417d314`，`XY-IMPL-056`）**：`pre-e6-m5`@`cf63f7e` 回退演练通过（根/slice check 0、Legacy `source_bridge` 19 passed）；词典/订阅新旧差异关闭（0 处未解释差异）；删除 `EngineBackend::Legacy`、app `test-support/legacy_bridge` 与 11 个旧 `xy-*` crate，members 23→14，`engine_gate` 升 v1.5（旧 `xy-*` 边 0）；根 workspace 84 目标 396 passed / 0 failed（root 权限环境 1 项由 `nobody` 复验通过）、切片 24 passed / 2 ignored、`ui_gate` 741 0/0、UI 与 schema v11 零改动；fixture 私有语料与 Android NDK 环境受限未执行；归档 tag `archive-e6-m5-5-old-engine`→`417d314`（已推送 tag）。证据 `docs/test/evidence/collab/20261227/remote-m5-5.md`。下表保留 v1.7 历史日期快照，不改写历史数字与旧哈希。

> **M5-6 补记（2026-12-27，`task/m5-6-8fe4252`，基线 `8fe4252`，`XY-IMPL-057`）**：`apps/reader-slice` 改名 `apps/reader-desktop`（UI 49 文件哈希一致、`diff -r` 为空、`app.slint=741`、`layout.rs` 字节一致）；新增根 workspace 成员 `apps/xy-doctor`（只读 env/schema/migrations/cache/sources/diagnostics，7 项冒烟通过，不改业务库）；`engine_gate` 升 **v1.6**（11 个目标 crate + 2 壳，members=15，旧 `xy-*` 边 0，0/0）、`ui_gate` 741 0/0；`cfg(target_os)` 字体选择器迁入 `xy-reader-platform`，平台外平台判断归零；CI 等价命令本机留证（无托管 CI 实跑）；根 workspace 88 目标 **403 passed / 0 failed**（含 `xy-doctor` 7 项；root 权限 1 项由 `nobody` 复验通过）、桌面壳 24 passed / 2 ignored、schema v11；汇总见 `docs/test/evidence/collab/20261227/remote-m5-6.md`。下表保留历史日期快照，不改写历史数字与旧哈希。

| 项目 | 内容 |
|---|---|
| 版本 | v1.7（2026-12-28 补记 31：**VS-18 缓存查看与维护补全主机 A 初检完成，新增 GAP-068～071 与 OBS-040～042，VS-05～VS-13/VS-15/VS-16/VS-17/VS-18 暂不判 A，待主机 B 复核与用户确认修复口径（索引 v5.10）**；前期补记保留） |
| 当前阶段 | **当前执行焦点（2026-12-28 补记 31）：`XY-PLAN-017` 排查进行中，VS-03、VS-04 已判 A；VS-05 订阅阅读、VS-06 基础维护、VS-07 统计与首页续读（含 VS-14/VS-20 综合初检）、VS-08 书签、VS-09 规则管理、VS-10 替换净化应用、VS-11 换源、VS-12 书架管理、VS-13 本地导入与添加 URL、VS-15 导出与诊断、VS-16 发现页、VS-17 书架分组与编辑态、VS-18 缓存查看与维护补全均主机 A 初检完成，暂不判 A，待主机 B（另一台主机仍不可用）复核与用户确认修复批次；VS-19～VS-21 待排查。详见 `00-项目文档总索引.md` 与 `XY-PLAN-017 §8.13`** |
| 验证基线 | **M5-6 后**：根 workspace **88 个测试目标 403 passed / 0 failed**（含 `xy-doctor` 7 项；root 权限环境 1 项由 `nobody` 复验通过）、`apps/reader-desktop` **24 passed / 0 failed / 2 ignored**、`apps/xy-doctor` 7 passed、`app.slint=741`（上限 760）、`tools/ui_gate.py` 0/0、`tools/engine_gate.py` v1.6 15 members（11 目标 crate + `xy-doctor` + 3 spike）/ 0/0、UI 49 文件哈希一致、schema v11 无 `0012+`、fixture 私有语料与 Android NDK 环境受限未执行；历史 M5-5 后基线：根 84 目标 396 passed / 0 failed（root 1 项 `nobody` 复验）、切片 24/2 ignored、`engine_gate` v1.5 14 members；历史 M5-4 后基线：根 484 + local 15、切片 24/2 ignored、`engine_gate` v1.4 22 members；E5 后历史基线（419/105 目标/18/686/23 members）见各实现记录 |
| 唯一入口 | `00-项目文档总索引.md`（v5.10；最新状态以索引与 `XY-IMPL-040`～`060` 为准；VS-03/VS-04 已判 A；VS-05～VS-13、VS-15、VS-16、VS-17、VS-18 主机 A 初检完成，GAP-013～071 分组待主机 B 复核与用户确认修复；OBS-003/OBS-004②/GAP-004 暂停，GAP-012 移交 VS-16） |
| 活跃执行计划 | `XY-PLAN-014 v1.0（补充 2）`（M5-0～M5-6 已完成，M5-7 待开始）+ `XY-PLAN-015 v1.0（补充 12）`（Phase 0–8 完成，已随 M5-4 迁入新 crate；仅人工 UI 验收与计划关闭待确认）+ `XY-PLAN-009`（1.0 发布收口，未启动）+ `XY-PLAN-010`（平台验收/Android 立项，未启动）+ `XY-PLAN-012`（产品候选，未立项）+ `XY-PLAN-016`（UI 整合原型改造 Phase 0–7 完成，补充 12 记录 VS-03 排查/修复关闭）+ `XY-PLAN-017`（排查进行中，VS-03/VS-04 判 A；VS-05/VS-06/VS-07（含 VS-14/VS-20）/VS-08/VS-09/VS-10/VS-11 主机 A 初检完成，GAP-013～039 + OBS-009～028 待 host-b 复核与用户确认修复批次，暂不判 A；OBS-003/OBS-004②/GAP-004 暂停）+ `XY-PLAN-018`（VS-03 GAP-005～007 修复已完成）+ `XY-PLAN-019`（VS-04 GAP-008～011 修复：已完成并关闭）+ `XY-PLAN-020`（VS-04 复核 N1～N3 修复方案：已完成并关闭）；`XY-PLAN-006/007/008` 已收口，`XY-PLAN-011` 已归档 |

## 1. 定位与边界

- **是什么**：兼容 Legado 3.x 生态的跨平台原生阅读器；**Rust 共享无头核心 + 每端独立 UI 壳 + 自研中文排版 + Material 3**。
- **当前新基线**：`crates/xy-reader-*`（`model/text/local/render/rule/js/net/source/store/app/platform`）+ `apps/reader-desktop`（Slint 桌面壳，M5-6 由旧切片壳改名）+ `apps/xy-doctor`（只读诊断命令行，根 workspace 成员）；旧 `xy-*` 已于 M5-5 退场，`apps/android` 只作历史保留。
- **不是什么**：不内置任何书源或书籍内容；不承诺 100% 兼容；不支持 WebView 登录态/验证码绕过/RAR/非对称签名（C3）。
- **平台顺序**：先以 `apps/reader-desktop` 打通共享核心与纵向切片，当前推进 Windows 桌面 W1；Android 新基线壳需独立立项；不把旧 Android 壳能力当作新基线证据。

## 2. 已确认决策（不要重复讨论）

| 决策 | 内容 | 依据 |
|---|---|---|
| 许可 | GPL-3.0-or-later | ADR-0001 |
| 语言 | 全 Rust 核心；Go 只做兼容性工具链，不进安装包 | ADR-0002 |
| 排版/渲染 | Parley/HarfRust + vello_cpu 优先（旧基线验证）；平台排版按端口接入 | ADR-0005 |
| EPUB | 受控最小解析器方向，不引入 ebook-rs | ADR-0006 |
| 规则引擎 | 外部保留 Legado 方言，内部 XY-IR；按 `XY-ADR-0012/0013` 与 `XY-PLAN-013/014` 实施（E0–E5、M5-0～M5-4 已完成，M5-4 `b8b163a` 切片全量补跑通过）；`XY-SPEC-005 v0.2（校订 1）` 为前端/执行规格；排版/字体口径见 `XY-SPEC-002 v0.3` + `XY-ADR-0016` | ADR-0008（加注）、ADR-0012、ADR-0013、ADR-0015、ADR-0016、SPEC-005、COMPAT-001 v0.5（补充 1） |
| 多平台分档 | 标准档骨架 + 严格档共享核心 + 轻量档边缘；旧代码棘轮迁移 | ADR-0010、ARCH-004 |
| 多平台 UI | 共享无头核心 + 薄 Binder + 每端独立 Shell；业务状态归 Feature，路由/布局/主题归平台 | ADR-0011、ARCH-008 |
| 数据基线 | 新基线独立迁移序列 `0001`～`0011`；用户权威数据与缓存分离 | SPEC-007 v2.1 |
| 当前推进 | **`XY-PLAN-014` 已推进到 M5-4 完成并验证（`b8b163a`，`XY-IMPL-055`，`G0-A Go`）：M5-0 基线冻结、M5-1 真实外网 R-1 + Native-only 基线、M5-2 app 合并、M5-3 store/platform 收口、M5-4 text/local/render 迁移均完成，切片全量补跑通过（`7fd2c3c`）；用户已确认进入 M5-5（2026-12-27；旧四件与 app `test-support` 的 Legacy 退场）**；并行 `XY-PLAN-015` Phase 0–8 文档收口与旧兼容排版生产回退路径清理完成（`332ebb4` / `d8f9316`），已随 M5-4 迁入新 crate，仅人工 UI 验收与计划关闭待用户确认；**`XY-PLAN-016` Phase 0–7 完成并收口**；后续 `XY-PLAN-009` R-1～R-7、`XY-PLAN-010` T-1～T-5 未启动；旧 Android 线不作为约束 | 用户 2026-12-27 状态同步 |

## 3. 当前真实状态（截至 2026-12-27）

| 能力 | 状态 | 说明 |
|---|---|---|
| 新基线核心 crate | ✅ | 现行为 `xy-reader-model/text/local/render/rule/js/net/source/store/app/platform`（11 个）+ `apps/reader-desktop` + `apps/xy-doctor`；E2–E5 与 M5-0～M5-6 已完成；M5-5 已删除旧 `xy-*` 与 Legacy；M5-6 后根 workspace **88 目标 403 passed / 0 failed**（含 `xy-doctor` 7 项；root 1 项由 `nobody` 复验）、`engine_gate` v1.6 15 members 0/0、旧 `xy-*` 边 0 |
| 垂直切片 VS-01～VS-21 | ✅ | VS-01～VS-16 见 `XY-IMPL-001`～`016`/`021`；VS-17 见 `XY-IMPL-022`；VS-18 见 `XY-IMPL-023`；VS-19 见 `XY-IMPL-024`（应用外观基础设置）；VS-20 首页补缺见 `XY-IMPL-025`（今日目标/进度/清除、14-1 保旧、14-3 `source_key`、14-4 失败不跳转、07-3 最近阅读 ≤3、本地日期重建与偏移标记）；VS-21 词典查词见 `XY-IMPL-026`（候选 A 长按按字选词 + 操作条「复制｜查词」、词典六态浮层与夹具执行器；无新表/迁移） |
| 新基线 UI 壳与诊断壳 | ✅ | `apps/reader-desktop`（M5-6 由旧切片壳改名，包名/二进制名 `xingyue-reader-desktop`，UI 49 文件哈希一致、`app.slint=741`、`ui_gate` 0/0）构建通过（Slint 基线 `ReaderPage.slint:49` 11 行未使用组件告警如实记录）；按整合原型完成 UI 改造 Phase 0–7（`XY-IMPL-040`～`052`），`XY-PLAN-015` 字体/排版设置与滚动模式已接入；`apps/xy-doctor` 只读 env/schema/migrations/cache/sources/diagnostics 命令，7 项冒烟通过，不改业务库 |
| 剩余计划切片 | 🟡 | 无既定 VS 切片（VS-16～VS-21 完成）；`XY-PLAN-015` Phase 0–8 与旧兼容排版生产回退路径清理完成，仅人工 UI 验收与计划关闭待确认；`XY-PLAN-014` M5-6 已完成（`XY-IMPL-057`），M5-7 待开始；`XY-PLAN-009` R-1～R-7、`XY-PLAN-010` T-1～T-5 未启动；`XY-PLAN-012` P-01～P-12 未立项 |
| W1 桌面端 | ✅ | 按 `XY-DESIGN-005` 实现窗口默认/最小尺寸与尺寸记忆、动态断点、Rail/侧栏/双栏、桌面快捷键；`W1-R` 整改与遗留收口见 `XY-IMPL-020 §11/§12`、`XY-IMPL-022` |
| 在线源/真实规则引擎 | 🟡 | `XY-PLAN-014` E0–E5 + M5-0～M5-6 已完成（Native 唯一后端，Legacy 与旧引擎已于 M5-5 退场）；G0-A 的 M5-1 真实外网 R-1 全链路通过；`XY-PLAN-015` 排版/字体 Phase 0–8 文档收口完成并随 M5-4 迁入 `xy-reader-text`/`xy-reader-render`；真实外网全量 R-1 仍待 M5-7 复跑，自签证书/Windows/Android 未验证；旧引擎与 `source_bridge` 已于 M5-5 退场 |
| 架构门禁/CI | 🟡 | `XY-ENG-002` 目标矩阵与 allowlist 已按 M5-6 更新；`tools/ui_gate.py` 通过（`app.slint=741`，0/0）；`tools/engine_gate.py` **v1.6** 通过（11 目标 crate + 2 壳，members=15，旧 `xy-*` 边 0，0/0）；CI 命令清单已同步 `reader-desktop`/`xy-doctor` 并在本机逐条执行等价命令留证，但仓库仍无托管 CI 实跑（不得声称已由 GitHub Actions 验证）；R-5 最终复跑仍待 M5-7 |
| 旧 Android 分支 | 历史保留 | `apps/android`、`XY-PLAN-005` 保留用于追溯；不参与新基线设计与验收 |

## 4. 架构总览

```text
apps/reader-desktop（Slint 桌面壳）+ apps/xy-doctor（只读诊断）
        │  Binder / AppState / callback（R-2 后拆 Shell + RouteHost）
        ▼
ReaderSliceHost（xy-reader-host：组装、版本、时钟、注入）
        │
        ▼
Feature（xy-reader-feature：页面状态机，XxxState/命令，无 UI/DB 依赖）
        │ 只依赖 Core 端口与用例
        ▼
Core（xy-reader-core：领域模型、端口、UseCase、错误）
        ▲
        │ 实现端口
Data（xy-reader-data：Repository、数据源端口、缓存/导入适配）
        ▲
        │ 实现 Store/数据源端口（窄边，见 ARCH-009 §2.2）
Platform（xy-reader-platform：SQLite、文件 Blob、排版、时钟、未来网络/JS/平台能力）
```

> 注：上图为 R-2 五层历史示意；M5-2/M5-3 已合并为 `xy-reader-app` + `xy-reader-store` 并去掉 platform `source_bridge`，M5-4 已迁移 `xy-reader-text/local/render` 并删除 store `compat`；M5-5 退场旧四件与 app `test-support` Legacy（`platform::source_bridge` 已于 M5-3 删除）。现行依赖与目标白名单以 `XY-ARCH-007 v2.0 §2.8`、`XY-ARCH-005 v1.2`、`XY-SPEC-003 v1.5 §2.12` 为准。

- **依赖方向**：以 `XY-ARCH-007 v2.0` 与 `XY-ARCH-005` 现行口径为准；M5 目标为 11 个 `xy-reader-*` crate + 2 壳，`xy-reader-app` 只依赖 `xy-reader-model`，禁止反向、跨 Feature 直连、UI 直访存储/网络；
- **UI 边界**：业务状态/快照归 Feature，路由栈、布局类别、Theme、PageUiState、临时 Effect 归平台 Shell；共享 UI 契约见 `XY-SPEC-003 v1.5 §2.13`（含 VS-21 `Overlay::ReaderDictionary` 优先级 7、`ReaderUi` 属性/回调与 Phase 7 滚动模式 4 属性/4 回调）；
- **平台能力**：现状矩阵与降级见 `XY-ARCH-009 v1.0`；未实现能力不得暴露死入口；
- **源与规则**：目标分层、JS 沙箱、失败/缓存/并发边界见 `XY-ARCH-010 v1.1（补充 1）`；E0–E5、M5-0～M5-4 已完成/已实现，按 `XY-PLAN-014` 继续 M5-5～M5-7；MD3 开发文档对照边界见 `XY-COMPAT-001 v0.5（补充 1）§12.6` 与 `XY-SPEC-005 v0.2（校订 1）§4.1`；排版/字体口径见 `XY-SPEC-002 v0.3` 与 `XY-ADR-0016`；
- **横切约束**：线程、取消、错误、日志、性能预算、安全底线见 `XY-ARCH-011 v1.1`。

## 5. 流程（新基线）

```text
需求/缺口 → 对照 DESIGN-004/ARCH-005 判断主路径与优先级
  → 设计：更新对应 ARCH/SPEC/DESIGN（或先出切片小设计）
  → 实现：只在新基线 crates/xy-reader-* 与 apps/reader-slice 推进
  → 验证：fmt + 测试 + 构建；按平台/切片要求补人工或真机验收
  → 记录：XY-IMPL-* + 索引快照/文档地图；必要时归档旧版
  → 下一步：按 XY-PLAN-006 顺序继续
```

- 新基线任务状态以 `XY-PLAN-006` 与实现记录为准；索引只放快照与地图；
- 文档被替代即移入 `docs/archive/` 并在 `docs/archive/README.md` 登记；活动目录不保留同编号多版本；
- 架构/接口/目录变更先改文档再改代码；例外按 ADR 记录范围、原因与退出条件。

## 6. 架构与文档地图（现行）

| 类别 | 文档 | 作用 / 状态 |
|---|---|---|
| 唯一总索引 | `00-项目文档总索引.md` | v4.77；快照、文档地图、维护规则 |
| 项目总览 | `XY-OVERVIEW-001 v1.7` | 本文件 |
| 总体设计 | `XY-DESIGN-001 v2.2` | 项目总体设计（历史/总纲，细节以新基线文档为准） |
| 页面主路径 | `XY-DESIGN-004 v1.2` | 页面功能分层、P0–P2、VS-16～VS-21 映射 |
| MD3 全界面 | `XY-DESIGN-003 v0.4` + 原型 | 28 全屏 + 13 浮层目标页面地图 |
| 桌面自适应 | `XY-DESIGN-005 v1.0` | W1 窗口/断点/导航/双栏/快捷键/验收；2026-12-26 补充 4 项导航 + 账户菜单、三页双栏确认并整合入现行原型 |
| 纸墨阅读设计 | `XY-DESIGN-006 v1.0（补充 7）` | 纸墨阅读 UI 依据；§1.1 字体选择/繁简/导入字体保留；§1.2 章首标题居中与换行左对齐；§1.3 滚动模式已由 `XY-PLAN-015` Phase 7 落地（补充 7）；§4.8 VS-21 选词查词（候选 A）；§4.9 换源当前实现边界；§7 当前实现边界 |
| 整合交互原型 | `ui-prototype-paper-ink-integrated-v1.html` | 现行交互视觉参考（不替代 ARCH-008 + DESIGN-005/006，不接后端）；桌面导航 + 双栏 + 阅读页当前实现 + 各浮层；换源按当前 `ReaderPage.slint` 对齐（`XY-IMPL-043`） |
| 结构体系 | `XY-ARCH-003 v1.1` | 5 层 + 2 类基础资产；参考结构原则 |
| 分档与共享边界 | `XY-ARCH-004 v1.0` + `ADR-0010` | 标准/严格/轻量分档；`platform→data` 口径见 ARCH-009 §2.2 |
| 主路径边界 | `XY-ARCH-005 v1.2` | 页面/Feature/Core 端口/数据归属/P1-P2 边界 |
| 垂直切片示例 | `XY-ARCH-006 v1.0` | 阅读续读端到端示例 |
| 目录与模块 | `XY-ARCH-007 v2.0` | 新基线目录树、拆分标准、11 目标 crate + 2 壳目标白名单与旧 crate 退场；M5-4 已落位 text/local/render，M5-5 按计划退场旧四件 |
| 多平台 UI | `XY-ARCH-008 v1.0` + `ADR-0011` | 共享核心/薄 Binder/独立 Shell、路由/状态/布局 |
| 平台能力矩阵 | `XY-ARCH-009 v1.2`（文件名沿用 v1.0） | 各平台能力现状、归属层、降级与验收 |
| 源与规则执行 | `XY-ARCH-010 v1.1（补充 2）` | 源生命周期、规则/JS 沙箱、并发/缓存/失败/迁移；MD3 对照边界；M5-4 后现状更新 |
| 横切非功能 | `XY-ARCH-011 v1.1` | 线程、取消、错误、日志诊断、性能、安全底线 |
| 代码与命名 | `XY-ENG-001 v1.1` | 领域术语、命名、文件/数据库/多语言规范 |
| 架构门禁 | `XY-ENG-002 v1.1` | 依赖/纯度/UI 边界检查、棘轮、例外与 CI 阶段 |
| 数据设计 | `XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1` | 数据库设计、主路径数据基础、端口与迁移 |
| 接口契约 | `XY-SPEC-003 v1.5` | 核心 trait、Phase1a 旧契约、§2.12 新基线端口、§2.13 UI 契约（含 Phase 7 滚动投影补充） |
| 兼容/规则 | `XY-COMPAT-001 v0.5（补充 1）`、`XY-SPEC-005 v0.2（校订 1）`、`XY-SPEC-002 v0.3` | Legado 兼容基线与 C2 清单（§12.6 MD3 文档差异）；XY-IR 现行草案与 §4.1 对照范围；排版引擎规格 v0.3（§11 新基线） |
| 切片计划 | `XY-PLAN-006 v1.1`、`XY-PLAN-013 v1.0（补充 4）`、`XY-PLAN-014 v1.0（补充 2）`、`XY-PLAN-015 v1.0（补充 12）`、`XY-PLAN-016 v1.0（补充 12）`、`XY-PLAN-017 v1.0（进行中）`、`XY-PLAN-018 v1.0（已完成）`、`XY-PLAN-019 v1.0（待确认启动，规划）` | VS-16 起顺序、新引擎目标架构、1.0 前 E0–E6 / M5 切片（E0–E5、M5-0～M5-4 已完成，切片全量补跑通过，请用户确认 M5-5；M5-5 剩余旧四件与 app `test-support` Legacy 退场，`platform::source_bridge` 已于 M5-3 删除）、排版字体 Phase 0–8（已随 M5-4 迁入新 crate）、UI 整合原型改造 Phase 0–7（完成） |
| 实现记录 | `XY-IMPL-001`～`059`、`XY-AUDIT-001` | 已完成切片、引擎/UI/排版/修复实现记录与证据；最新 `XY-IMPL-057`（M5-6 壳改名/xy-doctor/门禁 v1.6）、`XY-IMPL-058`（GAP-001 回滚修复）、`XY-IMPL-059`（VS-03 GAP-005～007 修复并复核关闭） |
| 发布/运行 | `XY-RUNBOOK-001 v0.2`、`XY-TEST-003 v0.1` | 构建/发布/故障手册；T24 引擎复测报告 |
| 决策记录 | `XY-ADR-0000 v1.6` 及 ADR-0001/0002/0005/0006/0008/0009/0010/0011/0012/0013/0015/0016 | 已接受决策索引；`XY-ADR-0016` 排版内置优先/单一真源与多来源字体 |
| 归档 | `docs/archive/README.md` | 只读历史版本 |

## 7. 下一步

0. **当前执行焦点（2026-12-28 补记 32）**：`XY-PLAN-017` 阶段 2 排查继续；VS-03、VS-04 已判 A；VS-05～VS-13、VS-15、VS-16、VS-17、VS-18、VS-19 主机 A 初检完成并暂不判 A，待另一台主机恢复后 host-b 复核与用户确认修复批次；VS-18 新增 GAP-068～071/OBS-040～042（提示词 `19_vs18_audit.md §7`）；VS-19 新增 GAP-074～076/OBS-043～044（编号避让 `main` 已占 GAP-072/073；提示词 `20_vs19_audit.md §7`，排在 VS-18 后）；下一片按顺序 VS-21 词典查词（待确认）。OBS-003/OBS-004②/GAP-004 暂停保留；OBS-005 随 GAP-004 暂停，OBS-006/OBS-007 默认不纳入本轮。
1. **已完成并收口**：VS-01～VS-21、`XY-PLAN-008` P1～P4、UI 在线接口异步化（`XY-IMPL-031/032`）、UI 按整合原型改造 Phase 0–7（`XY-IMPL-040`～`052`）、`XY-PLAN-015` 排版与字体 Phase 0–8 文档收口（`XY-IMPL-053/054`）均已落地；`XY-PLAN-016` 已收口。
2. **引擎切片当前下一步**：`XY-PLAN-014` E0–E5、M5-0～M5-4 已完成（G0-A Go；M5-4 `b8b163a`，`XY-IMPL-055`；切片全量补跑通过 `7fd2c3c`）；**用户已确认进入 M5-5（2026-12-27）**（旧四件与 app `test-support` Legacy 退场；`platform::source_bridge` 已于 M5-3 删除），再推进 M5-6（`apps/reader-desktop`/`apps/xy-doctor`/门禁扩写）、M5-7/E6（R-1～R-7 全量 + G0-B）。
3. **排版 Phase 8 剩余待确认项**：旧兼容排版生产回退路径已按用户确认删除（`d8f9316`），并已随 M5-4 迁入 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`（`b8b163a`）；当前仅无显示环境人工 UI 验收与计划关闭待用户确认；确认后再关闭 `XY-PLAN-015`。
4. **1.0 发布收口**：`XY-PLAN-009` 的 R-1～R-7 尚未正式启动；R-1 已作为 G0-A 输入在 M5-1 做过真实外网基线，最终结论须在 M5-7 后复跑；补齐 R-2 连接级取消/主线程耗时/并发压测、R-3 安全与自签证书策略、R-4 数据恢复矩阵、R-5 门禁与 CI、R-6 安装包/签名/NOTICE、R-7 G0-B。
5. **平台验收**：`XY-PLAN-010` T-1 Windows 实机验收、T-2 Android 新基线立项（需用户确认）、T-3 首切片、T-4 macOS/iOS/Web 决策门、T-5 既有 UI 待优化复核（部分已由 UI 系列解决，需去重确认）均未启动。
6. **1.0 后候选**：`XY-PLAN-012` 的 P-01～P-12 未立项，不阻塞当前发布；`XY-PLAN-011` 已归档（被 `XY-PLAN-013/014` 取代）。

## 8. 风险与约束（摘要）

- 新基线真实在线源/JS 通过 `XY-PLAN-014` E0–E5 与 M5-0～M5-4 落地，G0-A 的 M5-1 真实外网 R-1 全链路通过；但自签证书/Windows/Android 未验证，M5-5 前旧引擎仍保留；R-2 连接级取消/全量并发压测未完成，不按全平台完成对外描述；
- 书架换源 UI 当前仅验证空候选提示（示例源无备用源），真实切换由 Host 测试覆盖；信息面板加入时间固定 UTC+8 格式化；
- 订阅源网格按可用内容宽度分 3/2/1 列，960/1280 双栏嵌入左栏实测单列（不宣称 2/3 列）；未新增未读数统计；
- VS-18 缓存统计/清理只覆盖 `content_cache_entries` + Blob（不含 `cache_entries`）；`Other` 未知类型仅展示不单清；无配额/自动淘汰；最近访问按系统本地时区显示；
- VS-19 外观：Windows 系统主题注册表仅映射单测、非 Windows 返回 Unknown→浅色，不监听系统主题变化；远程封面不抓取、仅本地路径/`file://`；仅 S14/S21 基础子集（无最新原型预览/主题色/显示首页/恢复默认，已列范围不做项，待用户确认口径）；字体缩放只作用应用壳层；外观挂维护页无新 Route/迁移，schema v11；
- VS-19 仅落地 S14/S21 基础子集（主题三档/全局字体缩放三档/封面开关/书架密度）；系统主题 Windows 注册表路径未在 Windows 目标实编/实机验证，Linux/Android 未接按 `Unknown→浅色` 且不监听系统事件；封面仅本地路径/`file://` 加载，远程封面占位；应用外观区块暂挂 `MaintenancePage`；不改阅读正文主题/字号；
- VS-20 仅覆盖 PLAN-006 范围，不宣称 P4 全量（连续天数卡片与「关闭显示首页」开关待确认）；不监听运行中时区/午夜事件，时区切换以启动/恢复备份/进首页或刷新为检查点；14-4 由 `open_reading_inner` 守卫+Binder+缺章书实测锁定（未单列 Binder 单测）；960/720 紧凑导航中文标签换行为既有 `AppNavigation` 待优化项；
- VS-21 词典查词已接 P4 真实规则执行器（`http(s)` GET 模板 + 旧 `xy-rule` 显示规则 + QuickJS，失败单句可读不泄 snippet、不伪造释义），`fixture://dict` 的「星阅」「剑」「剑意」仍走夹具；显示规则仅旧规则子集，不支持 POST/Cookie/Header；选区为字符粒度（非分词/词级）；词典结果区未做内部滚动（失败规则很多时可能超出最大高度）；`≤640px` 紧凑布局未在桌面实测（窗口最小宽 720）；底栏/三点菜单不新增项；
- 订阅真实抓取已接（P4 `RealFeedFetch` RSS 2.0/Atom 1.0/RDF），但仅本地回环验证；`enclosure`/`media:*` 未映射（`cover_url`/`media_url=None`），媒体条目仅文字说明、不宣称媒体播放可用；`fixture://` 夹具源仍保留；
- Windows 文件/渲染/DPI/快捷键未在目标平台验证；平台能力矩阵中标 ⬜ 的能力不得暴露死入口；
- 部分旧实现记录仍引用其成文时的旧版本，属于历史引用；现行版本以 `00-项目文档总索引.md` 文档地图为准。

## 9. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.4–v1.6 | 旧 Android/Alpha 线快照与文档地图（已归档） |
| 2026-12-24 | v1.7 | 切换新基线口径：更新状态为 VS-01～VS-15 完成/VS-16～21 与 W1 待执行；补 ARCH-009/010/011、ENG-002、ADR-0010/0011；更新架构总览、文档地图与下一步；旧 Android 线标为历史保留 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-17 完成：更新阶段/验证基线/真实状态/下一步；登记 R-2、W1-R、`R2-02`（`app.slint` 623，上限 760）与 VS-17 边界；索引同步 v4.31 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-18 完成：更新阶段/验证基线（89/227/12，`app.slint=630`）/真实状态/下一步（VS-19）；登记 `XY-IMPL-023` 与缓存维护边界；索引同步 v4.32 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-19 完成：更新阶段/验证基线（106/244/12，`app.slint=648`）/真实状态/下一步（VS-20）；登记 `XY-IMPL-024` 与应用外观边界（S14/S21 基础子集、系统主题降级、封面范围）；索引同步 v4.33 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-20 完成：更新阶段/验证基线（119/257/12，`app.slint=660`）/真实状态/下一步（VS-21 先选词入口评审）；登记 `XY-IMPL-025` 与首页补缺边界（P4 未全量、时区/午夜事件边界、14-4 锁定方式、紧凑导航待优化）；索引同步 v4.34 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-21 选词入口评审中：登记 A/B 交互原型与 `XY-DESIGN-007 v0.1（评审稿）`；下一步改为等待用户确认候选与复制并列项，确认后更新 DESIGN-006/SPEC-004 再编码（未改实现代码）；索引同步 v4.35 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-21 完成：用户确认候选 A，`XY-IMPL-026` 交付 Core/Data/Feature/Host/Overlay/UI 与 18 张证据；更新阶段/验证基线（138/276/16，`app.slint=686`）/真实状态/下一步/风险；登记 VS-21 边界（夹具执行器、字符级选区、结果区暂无内部滚动、`≤640` 未实测）；索引同步 v4.36 |
| 2026-12-25 | v1.7（补充） | 下一步启动：新增 `XY-PLAN-008 v1.0`（真实源接入准备与端口适配方案，方案评审中，待确认 D1/D2/D3），更新活跃执行计划/当前推进/下一步；未改生产代码；索引同步 v4.37 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P1/P2 完成同步：`XY-PLAN-008` D1/D2/D3 已采纳并落地 Core/Data 契约、Platform `source_bridge`（无 JS、零外网 mock 测试）与切片依赖收紧，新增 `XY-IMPL-027`；更新验证基线 163/301/16、阶段/当前推进/下一步/实现记录；索引同步 v4.38；P2b/P3/P4 与真实外网未完成 |
| 2026-12-25 | v1.7（补充） | 后续规划文档化：新增 `XY-PLAN-009`（1.0 发布收口与质量验收）、`XY-PLAN-010`（平台验收与 Android 新基线立项）、`XY-PLAN-011`（XY-IR 与新规则引擎演进）、`XY-PLAN-012`（1.0 后产品能力候选清单）；完成分工/重叠复核（词典体验归 012 P-10、Windows 实机验收归 010 T-1）；更新阶段/活跃计划/当前推进/下一步；索引同步 v4.39；四份文档均未启动/未立项 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P2b 完成同步：Platform 生产路径注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime），`@js:` 全阶段、异常→`Script`、取消/外层超时优先与 3 项 JS 测试落地，新增 `XY-IMPL-028`；更新验证基线 166/304/16、阶段/活跃计划/当前推进/下一步/实现记录；索引同步 v4.40；P3/P4 与真实外网未完成 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P3 完成同步：Host `CompositeBookDiscovery` 双轨发现与 `HostChapterSourceRouter` 三路正文、Core/Feature 友好错误文案、`SearchState::Partial` 与搜索页失败提示/重试、本地回环集成测试 2 项、Xvfb 1280×800/720×520 证据 6 张落地，新增 `XY-IMPL-029`；更新验证基线 169/307/16、阶段/活跃计划/当前推进/实现记录；索引同步 v4.41；P4 待做，UI 主线程同步调用边界与真实外网/跨平台未验证已登记 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P4 完成同步：Platform `RealDictionaryExecutor`/`RealFeedFetch`、Host `CompositeDictionaryExecutor`/`CompositeFeedFetch`、`RefreshSubscription` 友好失败状态、Platform 直接依赖 `xy-rule`、Host 回环集成测试 2 项、Go 工具链与 `compat-scan` 复核与归档一致落地，新增 `XY-IMPL-030`；更新验证基线 171/309/16、阶段/活跃计划/当前推进/真实状态/下一步/实现记录；索引同步 v4.42；`XY-PLAN-008` P1～P4 全部完成，UI 主线程同步（词典/订阅并入）、真实外网/跨平台、订阅媒体扩展与词典规则旧子集边界已登记 |
| 2026-12-25 | v1.7（补充） | UI 在线接口异步化首切片完成同步：App Shell 固定工作池/结果队列/16ms 轮询/请求代次、Core 7 用例 `Clone`、Feature `prepare_*`/`apply_*_result` 与搜索/详情/目录/词典/订阅/首页/换源 Binder 迁移落地，新增 `XY-IMPL-031`；更新验证基线切片 16→17（171/309/17）、阶段/活跃计划/当前推进/真实状态/下一步/实现记录；索引同步 v4.43；`ReaderFeature` 在线打开/切章/重试与换源后打开新目录、压力/主线程耗时、取消连接级中断仍未完成并已登记 |
| 2026-12-25 | v1.7（补充） | UI 在线接口异步化 Reader 路径完成同步：Core `LoadChapter::reflow`、Feature 章节任务与 begin/finish 边界、UI `reader_load` 第 9 个代次槽 + `open_reading_async`、9 个打开调用点/切章/目录/书签/重试/换源后打开迁移落地，新增 `XY-IMPL-032`；更新验证基线 172/310/18、阶段/活跃计划/当前推进/真实状态/下一步/实现记录与边界（连接级取消与主线程耗时/并发压测未做）；索引同步 v4.46；`XY-PLAN-009` 前置同步调用边界清除 |
| 2026-12-25 | v1.7（补充） | 引擎文档按 Legado-with-MD3 开发文档校订 1：同步 `XY-SPEC-005 v0.2（校订 1）`、`XY-COMPAT-001 v0.5（补充 1）§12.6`、`XY-ARCH-010 v1.1（补充 1）`、`XY-PLAN-013 v1.0（补充 3）`、`XY-PLAN-014 v1.0（补充 1）`；更新规则引擎决策、在线源/规则状态、架构总览与文档地图（含 `XY-IMPL-033`、E0/E1 完成、E2 待确认）；索引同步 v4.51；未改生产代码 |
| 2026-12-26 | v1.7（补充） | 排版/字体专项方案登记：新增 `XY-PLAN-015 v1.0`（内置优先+单一真源、段距块叠放/首行缩进/章首标题块、系统默认+内置+导入字体、字体指纹缓存、Phase 0–7）；完成 `XY-SPEC-002`/`XY-ADR-0005`/`XY-ARCH-007/008`/`XY-DESIGN-006`/`XY-PLAN-014` 约束核对与冲突登记；索引同步 v4.58；未改生产代码，方案待确认未启动 |
| 2026-12-26 | v1.7（补充） | 字体/繁简确认同步：`XY-PLAN-015 v1.0（补充 1）`（三款字体按需下载不随包内置、约 61.3 MiB、OFL 1.1、SHA-256 校验；默认系统字体、缺字只回退系统默认；OpenCC `t2s`/`s2t`、`script_mode`/`script_convert` 默认关闭、不写回原文、偏移映射与缓存键）；`XY-DESIGN-006 v1.0（补充 1）` §1.1 字体选择弹层与繁简 UI；同步总索引 v4.59 与 README；未改生产代码，方案未启动 |
| 2026-12-26 | v1.7（补充） | 全部决策确认同步：`XY-PLAN-015 v1.0（补充 2）`（D1=A 页图路线、D2 薄规则、D4 字距 0–0.5em/默认 0、D5 滚动模式要做并列为独立 Phase 7、D6 章首标题 1.5×/700 不缩进/单行居中/换行整块左对齐/二级三级左对齐/`heading_gap_em` 1.5em、F1 导入字体保留且去掉授权提示；Phase 0–8）；`XY-DESIGN-006 v1.0（补充 2）` §1.2 标题样式、§1.3 滚动规划、§6 验收与 §7 落地口径；同步总索引 v4.60 与 README；未改生产代码，方案已确认未启动 |
| 2026-12-26 | v1.7（补充） | UI 架构审计整改同步：新增 `XY-IMPL-040 v1.0`，发现/订阅/书源 Expanded+ 双栏、route5 重复挂载修复、字体/设置浮层栈与 Esc 逐层关闭、字体弹层自适应与键盘可访问、顶层五项导航；`app.slint=667`、切片 19 passed、`ui_gate` 通过；截图证据 `docs/test/evidence/ui-audit-fix-20261226/`；遗留页面全局直读/字体元数据硬编码与 Compact 实机复验 |
| 2026-12-26 | v1.7（补充） | 页面数据边界专项同步：新增 `XY-IMPL-041 v1.0`，DiscoverPage/DiscoverPanels/ExploreBooksPage 移除 ExploreUi 直读并新增 DiscoverRoute 装配层，字体名称/版本/URL/SHA-256 等元数据迁至 Rust `font_catalog` 投影；`app.slint=668`、切片 20 passed、`ui_gate` 通过；Compact 560×780 实机复验（临时放宽最小宽度后恢复 720）；证据 `docs/test/evidence/ui-data-boundary-20261226/`；索引同步 v4.61；关闭 XY-IMPL-040 页面边界/字体元数据/Compact 三项遗留 |
| 2026-12-27 | v1.7（补充 8） | 状态同步至 `332ebb4`：`XY-PLAN-015` Phase 0–8 文档收口完成（根 484 / 切片 24+2 ignored / `app.slint=741` / `engine_gate` 22 members 0/0）、`XY-PLAN-014` M5-0～M5-3 完成（M5-4 待确认）、`XY-PLAN-016` Phase 0–7 完成；刷新顶部状态/验证基线/真实状态/文档地图/下一步/风险；索引 v4.76 与 README 同步 |
| 2026-12-27 | v1.7（补充 9） | 状态同步至 `d8f9316`：`XY-PLAN-015` Phase 8 旧兼容排版生产回退路径删除并更新 `XY-IMPL-054`、`XY-ADR-0016`、`XY-SPEC-002`、`XY-PLAN-015`；store `compat-ports` 30 passed、app 147 passed、根 484/106 目标、slice `cargo check --tests` 通过（4 GiB 全量测试 OOM 未重跑）、`ui_gate` 741/0/0、`engine_gate` 22/0/0；仅人工 UI 验收与计划关闭待确认；索引 v4.77 与 README/总索引同步 |
| 2026-12-27 | v1.7（补充 10） | 状态同步至 M5-4 `b8b163a`（`XY-IMPL-055`）：`xy-text`/`xy-local`/`xy-render` → `xy-reader-text`/`xy-reader-local`/`xy-reader-render`，store `compat-ports` 删除，`PageFrame`/`ReaderSurface`/`LocalBookStore` 上移 model；根 484 + local 15、`engine_gate` v1.4 22 members 9 引擎 crate、Android 11 核心 crate check、`ui_gate` 741、UI/`layout.rs` 零 diff、schema v11；切片 `cargo check --tests` 通过，全量测试待 8 GiB 主机补跑；同步 ARCH-007 §2.8、ARCH-009 v1.2、ARCH-005 §8.1、PLAN-009/014/015、README、总索引 v4.78 |
| 2026-12-27 | v1.7（补充 11） | 合入 M5-4 切片全量补跑 `7fd2c3c`（8 GiB 主机 `task/m5-4-slice-test`，基线 `a1c8a89`）：`apps/reader-slice` 全量 **24 passed / 2 ignored**，证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`；M5-4 全部核查项勾选；同步 `XY-IMPL-055`、PLAN-009/014、README、总索引 v4.79 与 ARCH-009 验证口径；下一步请用户确认 M5-5；依赖治理另作 8 GiB 主机轻量任务 |
| 2026-12-27 | v1.7（补充 12） | 文档一致性复核：同步 README、总索引 v4.80、PLAN-012/013/014/009、ARCH-005/009/010/011、ENG-001/002 的当前状态、版本引用与现有 CI 骨架口径；文档地图更正 ARCH-009 v1.2、ARCH-010 补充 2、ARCH-011/ENG-001/ENG-002 v1.1 与实现记录 001～055；明确 `platform::source_bridge` 已于 M5-3 删除，M5-5 剩余旧四件与 app `test-support` Legacy；代码与验证基线无变化 |
| 2026-12-27 | v1.7（补充 14） | M5-6 同步（`task/m5-6-8fe4252`，`XY-IMPL-057`）：`apps/reader-slice` 改名 `apps/reader-desktop`；新增 `apps/xy-doctor` 只读诊断；`engine_gate` v1.6（11 crate + 2 壳，members=15，旧边 0）、`ui_gate` 741；`cfg(target_os)` 字体选择器迁入 platform；CI 命令清单同步并本机留证；根 88 目标 403 passed / 0 failed（root 1 项 `nobody` 复验）、桌面壳 24/2 ignored、schema v11；同步 ARCH/ENG/RUNBOOK/PLAN-009/013/014 与总索引 v4.82 |
| 2026-12-27 | v1.7（补充 15） | VS-03 排查与修复同步：`XY-PLAN-017` 阶段 2 首片 VS-03 初检 GAP-005/006/007，由 `XY-PLAN-018`/`XY-IMPL-059` 修复并经主机 B 复核（桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项、`nobody` 7/7 有效 411/0、真实 UI 25 张截图）合入 `main 092bac2`，VS-03 判 A、三项关闭；用户确认 OBS-003/OBS-004②/GAP-004 三项暂停，下一片 VS-04 找书加书架待排查；同步 `XY-PLAN-016` 补充 12、`XY-SPEC-003 v1.5` 书源修复后口径、索引 v4.92；未改生产代码 |
| 2026-12-27 | v1.7（补充 16） | VS-04 找书加书架双主机复核与修复方案同步：用户决定 GAP-012 移交 VS-16；GAP-008（P1 非法分组半写入）/GAP-009（详情加载消息残留）/GAP-010 + OBS-008（搜索/发现空词与错误态占位）/GAP-011（安全中文错误映射）纳入 `XY-PLAN-019`（已整理·待确认启动，仅规划未改业务代码；含规范与最新整合原型约束、主机 A/B 分工与资源估算、验收最小集、可转发提示词）；VS-04 暂不判 A；同步缺口登记/审计/矩阵/证据索引/总索引 v4.95/README |
| 2026-12-27 | v1.7（补充 17） | VS-04 GAP-008～011 + OBS-008 实施/复核与 N1～N3 修复方案：主机 A `b269e10` 实现、主机 B `bf26521` 复核行为修复生效并新增 N1/N3/N2；用户确认一起修，新增 `XY-PLAN-020`（已确认启动·主机 A 实施中，含规范/最新原型约束、根因/修复设计、主机 A/B 分工与资源估算、验收最小集、可转发提示词）；同步缺口登记/审计 §9/矩阵/证据索引 §12/README/总索引 v4.96；VS-04 暂不判 A |
| 2026-12-27 | v1.7（补充 18） | VS-04 修复最终收口并判 A：主机 A `94c810f` 修复 N1/N3/N2，主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图）复核 N1/N2/N3 与 GAP 快速回归全部通过；自动化桌面壳 34 passed/2 ignored、根 418 passed/1 failed 既有 root 权限项 `nobody` 7/0 有效 419/0、`vs04_gap_fixes` 3/0、app lib 30/0、fmt/两门禁 0/0；独立干净集成工作树合并 `b4d840a`、`f6de6f0`，新增 `XY-IMPL-060` 并同步缺口登记/审计 §10/矩阵 §8/证据索引 §13/`XY-PLAN-017/019/020`/README/总索引 v4.97；GAP-008～011 + OBS-008 + N1～N3 关闭，**VS-04 判 A**；GAP-012 移交 VS-16，暂停项/未纳入项不变，下一片 VS-05 待排查 |
| 2026-12-27 | v1.7（补充 19） | VS-05 订阅阅读主机 A 初检：基于 `main 2091113`（`task/vs05-audit-a @ 5fa9943`），`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、app lib 30/0、net feed_fetch 4/0、fmt/两门禁 0/0、探针 1/0；新增 `07_vs05_audit.md`、GAP-013（P1）/GAP-014（P2）/GAP-015（待 host-b 确认）与 OBS-009～011，同步 01/02/03/04、`XY-PLAN-017`、总索引 v4.98、README；VS-05 暂不判 A，未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 20） | VS-06 基础维护主机 A 初检（另一台主机暂不可用）：基于 `task/vs05-audit-a @ 5fa9943` 建 `task/vs06-audit-a`，`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、app lib 30/0、fmt/两门禁 0/0、探针 1/0；新增 `08_vs06_audit.md`、GAP-016（D/E-P2）/GAP-017（D/UI-P2）与 OBS-012～014，同步 01/02/03/04、`XY-PLAN-017`、总索引 v4.99、README；VS-06 暂不判 A，VS-05 host-b 复核仍待执行，未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 21） | VS-07 统计与首页续读（含 VS-14 首页补全、VS-20 首页补缺与 UI Phase 1 首页校准）主机 A 初检（另一台主机仍不可用）：基于 `task/vs06-audit-a @ daed518` 建 `task/vs07-audit-a`，`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、app lib 30/0、fmt/两门禁 0/0、探针 1/0；新增 `09_vs07_audit.md`、GAP-018（D/UI-P2）/GAP-019（D/E-P2）/GAP-020（D/E-P2）/GAP-021（D/UI-P2）与 OBS-015～018，同步 01/02/03/04、`XY-PLAN-017`、总索引 v5.00、README；VS-07 暂不判 A，VS-05/VS-06 host-b 复核仍待执行，未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 22） | VS-08 书签主机 A 初检（另一台主机仍不可用）：基于 `task/vs07-audit-a @ 6d344e9` 建 `task/vs08-audit-a`，`g_bookmarks` 3/0、相关集成 j2/k2/l6/p5/q3/t2 全 0 failed、app lib 30/0、fmt/两门禁 0/0、探针 1/0；新增 `10_vs08_audit.md`、GAP-022（D/UI-P2 独立书签页「← 书架」实际回维护页）/GAP-023（D/UI-P2 排序说明与实际最近更新相反）/GAP-024（D/E-P2 书签错误文案直出英文/UUID）与 OBS-019（excerpt 模糊恢复未实现）/OBS-020（旧成功条残留），同步 01/02/03/04、`XY-PLAN-017 §8.4`、总索引 v5.01、README；VS-05/VS-06/VS-07/VS-08 暂不判 A，待 host-b 复核；未改业务代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 23） | VS-09 规则管理主机 A 初检（另一台主机仍不可用）：基于 `task/vs08-audit-a @ 10a7d4f` 建 `task/vs09-audit-a`，`h_rules` 3/0、关联集成 `i_rule_application` 4/0 + `t_vs21_dictionary` 2/0 + `u_p4_dictionary_feed_host` 2/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、探针 1/0；新增 `11_vs09_audit.md`、GAP-025（B/D-P2 词典规则编辑重名直出 SQLite UNIQUE 错误）/GAP-026（D/E-P2 规则错误文案直出英文前缀/正则多行解析/内部 ID/SQLite 细节）/GAP-027（D/UI-P2 取消编辑/Esc/Alt+Left 误关整页）/GAP-028（D/UI-P2 规则页结构/文案偏离最新整合原型）/GAP-029（D/UI-P2 编辑器字段无可见标签、超时/排序裸值）与 OBS-021（旧成功条与错误并存）/OBS-022（`timeout_ms` 存而未用）/OBS-023（TXT 坏正则保存不校验）；同步 `01/02/03/04`、`XY-PLAN-017 §8.5`、总索引 v5.02、README；VS-05/06/07/08/09 暂不判 A，未改生产代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 24） | VS-10 替换净化应用主机 A 初检（另一台主机仍不可用）：基于 `task/vs09-audit-a @ c73b24c` 建 `task/vs10-audit-a`，`i_rule_application` 4/0、`h_rules` 3/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、探针 1/0；新增 `12_vs10_audit.md`、GAP-030（D+B-P2 刷新/重试当前章作用域按过滤后标题重判 Z→X）/GAP-031（D+B-P2 同 sort_order 启停/编辑顺序漂移 乙丙→丙丙）/GAP-032（B+D-P2 历史/外部空 pattern 正文膨胀）/GAP-033（D+E-P2 规则读取失败静默降级）/GAP-034（D/UI-P2 最新原型阅读选项「替换净化」入口缺失）、OBS-025（过滤坐标续读漂移，记录已声明 clamp）/OBS-026（重复编译正则，旧审计 10-3）；同步 01/02/03/04、`XY-PLAN-017 §8.6`、总索引 v5.03、README；VS-05/06/07/08/09/10 暂不判 A，未改生产代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 25） | VS-11 换源主机 A 初检（另一台主机仍不可用）：基于 `task/vs10-audit-a @ 5009d83` 建 `task/vs11-audit-a`，`j_book_switch` 2/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、探针 1/0；新增 `13_vs11_audit.md`、GAP-035（D/UI-P2 换源选项 8 项仅会话状态不传后端/toast 假生效）/GAP-036（D/UI+E-P2 顶部菜单两项 no-op/不写日志）/GAP-037（D-P2 逐条校验本地 520ms 计时）/GAP-038（D/E-P2 错误文案直出英文前缀/detail_key）/GAP-039（B/D-P2 旧章节缓存孤儿/删除已下载章节无后端）、OBS-027（详情失败候选丢弃/目录失败无原因）/OBS-028（切换失败旧消息与错误并存）；同步 01/02/03/04、`XY-PLAN-017 §8.7`、总索引 v5.04、README；VS-05/06/07/08/09/10/11 暂不判 A，未改生产代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 26） | VS-12 书架管理主机 A 初检（另一台主机仍不可用）：基于 `task/vs11-audit-a @ 34d93f0` 建 `task/vs12-audit-a`，`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、app lib 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、探针 1/0、schema v11；新增 `14_vs12_audit.md`、GAP-040（D+UI+E-P2 删除/移出语义冲突+缓存孤儿）/GAP-041（D+UI-P2 搜索收起无效）/GAP-042（D+UI-P2 置顶卡可拖拽报错）/GAP-043（D+E-P2 错误文案直出英文/内部 ID）/GAP-044（D+UI-P2 删除确认遮罩穿透待 host-b）/GAP-045（D+UI-P2 空分组空态文案）、OBS-029（原型菜单/管理弹层差异边界）/OBS-030（置顶标记重复/文档滞后）；同步 01/02/03/04、`XY-PLAN-017 §8.8`、总索引 v5.05、README；VS-05～VS-12 暂不判 A，未改生产代码/UI/schema/依赖 |
| 2026-12-27 | v1.7（补充 27） | VS-13 本地导入与添加 URL 主机 A 初检（另一台主机仍不可用）：基于 `task/vs12-audit-a @ 8305bac` 建 `task/vs13-audit-a`，`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、探针 1/0（源码已删）、schema v11；新增 `15_vs13_audit.md`、GAP-046（D+E-P1 UI 线程同步执行导入/URL 发现）/GAP-047（D+E-P2 错误直出英文前缀/OS/示例 URL）/GAP-048（D+UI-P2 成功提示残留与错误并存）/GAP-049（D+B-P2 URL 重导后进度书签 chapter_id 置空）/GAP-050（D+B+UI-P2 卷条当正文打开空白页/章数不一致）/GAP-051（D+B-P2 同文件路径变体重复建书）/GAP-052（D+UI+E-P2 独立页与最新原型添加本地书籍模态不一致）/GAP-053（D+B+UI-P2 未按原型归入文学优先分组）、OBS-031（整本重复解码/逐规则重读/坏规则静默）/OBS-032（XY-IMPL-014 旧路径与 fixture 描述滞后）；同步 01/02/03/04、`XY-PLAN-017 §8.9`、总索引 v5.06、README；VS-05～VS-13 暂不判 A，未改生产代码/UI/schema/依赖 |
| 2026-12-28 | v1.7（补充 28） | VS-15 导出与诊断主机 A 初检（另一台主机仍不可用）：基于 `task/vs13-audit-a @ 91ad38d` 建 `task/vs15-audit-a`，`n_export_diagnostics` 3/0、`app lib` 30/0、探针 1/0 后删源码、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11（22 张表）；新增 **GAP-054（D+E-P2 报告仅 11/22 表计数且缺平台能力/最近错误摘要）**、**GAP-055（D+E-P2 UI 线程同步导出）**、**GAP-056（D+UI-P2 失败后旧成功提示+路径残留同屏）** 与 OBS-033；VS-06 GAP-016/017、OBS-012～014 不重复；VS-15 暂不判 A；同步索引 v5.07 与相关文档，未改代码/UI/schema/依赖 |
| 2026-12-28 | v1.7（补充 29） | VS-16 发现页主机 A 初检（另一台主机仍不可用）：基于 `task/vs15-audit-a @ bbd1ded` 建 `task/vs16-audit-a`，`o_explore` 6/0、`app lib` 30/0、探针 1/0 后删源码、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；GAP-012 确认仍存在，新增 **GAP-057（D+UI-P2 刷新源吞书单失败虚假成功）**、**GAP-058（D+UI-P2 分组筛选滞留空白）**、**GAP-059（D+UI-P2 编辑弹层遮罩/固定高待 host-b）**、**GAP-060（D+UI-P2 放弃编辑确认不续动作）**、**GAP-061（D+UI-P2 message/stale 未接 UI/旧成功残留）**、**GAP-062（D+B+E-P2 书源更新发现缓存不失效）** 与 OBS-034～036；VS-16 暂不判 A；同步索引 v5.08 与相关文档，未改代码/UI/schema/依赖 |
| 2026-12-28 | v1.7（补充 30） | VS-17 书架分组与编辑态主机 A 初检（另一台主机仍不可用）：基于 `task/vs16-audit-a @ 14c1c3c` 建 `task/vs17-audit-a`，`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；新增 **GAP-063（D+UI+E-P2 待口径：S10/「默认」vs 最新原型模态/「未分组」/本数/限长）**、**GAP-064（D+UI-P2 移动/信息弹层缺遮罩拦截）**、**GAP-065（D+UI-P2 移动弹层 Esc 先退选择且残留）**、**GAP-066（D+UI-P2 换源后信息字段不刷新）**、**GAP-067（D+E-P2 0011 遗留内置影子组/移动被拒）** 与 OBS-037～039；VS-17 暂不判 A；同步索引 v5.09 与相关文档，未改代码/UI/schema/依赖 |
| 2026-12-28 | v1.7（补充 31） | VS-18 缓存查看与维护补全主机 A 初检（另一台主机仍不可用）：基于 `task/vs17-audit-a @ e9e8a70` 建 `task/vs18-audit-a`，`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；新增 **GAP-068（D+B+UI-P2 当前章已缓存按本次命中+总条目推断，首次加载/他章残留误报）**、**GAP-069（D+E-P2 缓存概览/清理 UI 线程同步执行，未走 AsyncTasks）**、**GAP-070（D+UI-P2 刷新/重载失败保留旧成功消息与错误同屏）**、**GAP-071（D+UI-P2 阅读页浮层清理失败不投影浮层错误/概览，全局错误条与浮层重叠待 host-b）** 与 OBS-040～042；VS-06 GAP-016/017 等沿原编号；VS-18 暂不判 A；同步索引 v5.10 与相关文档，未改代码/UI/schema/依赖 |
| 2026-12-28 | v1.7（补充 32） | VS-19 应用外观基础设置主机 A 初检：基于 `task/vs18-audit-a @ 68520ef` 建 `task/vs19-audit-a`，`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11；新增 **GAP-074（D+UI-P2 书架密度紧凑仅改勾选与 DB、`compact` 未被布局引用、`XY-IMPL-024` 文档漂移）**、**GAP-075（D+E-P2 书架本地封面 UI 线程同步逐本加载且关闭仍读，同 GAP-069 族）**、**GAP-076（D+UI-P2 全局主题切换保存失败无当前页可见反馈）** 与 OBS-043～044；编号避让 `main` 已占 GAP-072/073；VS-19 暂不判 A；同步索引 v5.11、01/02/03/04、`XY-PLAN-017 §8.14`、`20_vs19_audit.md`、README，未改代码/UI/schema/依赖 |
