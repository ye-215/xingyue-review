## 0. 最终收口总表（2026-12-29，XY-AUDIT-003）

- **GAP-001～084 已全部收口**：GAP-001～012 由 `XY-IMPL-058/059/060` 及 VS-16 修复关闭；GAP-013～084 由 `XY-PLAN-021` 第二至第十批完成代码修复、定向测试与文档/原型注记；OBS 项按第九/十批及前置批完成或按确认口径保留注记。
- **用户确认保留注记/后续能力（不宣称关闭为代码改造）**：GAP-040 保留硬删+清缓存（原型“移出保留进度”需 schema 计划）；GAP-052/063 独立添加页/独立分组页为当前口径（模态为后续）；GAP-028 规则下拉/重置；OBS-044 外观完整模态；OBS-045 词典六态口径；OBS-022 `timeout_ms` 兼容保留说明；OBS-050 日志统一 30 条并同步原型。
- **最终验证（2026-12-29）**：fmt 0、`ui_gate` 0/0（759）、`engine_gate` v1.6 0/0、`xy-reader-app --lib` 35/0、`store --lib` 25/0、`h_rules` 4/0、`o_explore` 6/0、`q_cache_maintenance` 3/0、`d_subscription` 2/0；证据 `04_evidence_index.md §55`，汇总见 `XY-AUDIT-003`。
- 后续复核新问题从 **GAP-085 / OBS-052** 起编号，先登记后处理；真实 UI/Windows 大内存补证清单见 `XY-AUDIT-003 §5`。

# 03 缺口与观察项登记（阶段 0 + VS-01/VS-02 校准 + VS-03～VS-21 复核/初检 + 阶段 3 专项追溯）
- **2026-12-29 剩余链路与平台能力修复方案指针**：承接 `XY-PLAN-022` 的剩余项（WIN-007 收尾、CHAIN-02 收尾、CHAIN-03 完整文件工具、CHAIN-04 代理设置 UI/共享全局代理及 socks/zstd/multipart/WebView 决策门槛）见 [`XY-PLAN-023`](../../../plan/XY-PLAN-023_剩余链路缺口与平台能力修复方案_v1.0.md)；不占用 GAP 编号，不改已关闭项。
- **2026-12-28 Windows 真机与网页到前端链路统一修复方案落库（仅规划，不改业务代码）**：新增 [`XY-PLAN-022`](../../../plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md)，统一承接 `WIN-001`～`WIN-010` 与关联链路规划项 `CHAIN-01`（真实订阅正文抽取）、`CHAIN-02`（远程封面下载缓存显示）、`CHAIN-03`（统一文件工具端口；本轮 WIN-007 先落最小文本选择/读取）、`CHAIN-04`（网络兼容：代理/WebView 挑战/deflate·zstd/multipart/连接超时诊断，后续独立阶段）、`CHAIN-05`（阅读页内嵌图片/资源规则，后续独立阶段）；方案含架构/UI/数据/工程约束、外部项目参考、分项设计与落位、Wave 1～5 波次/文件边界、门禁与 Windows 真机验收、风险回退、待确认项与自查记录。`CHAIN-01`～`CHAIN-05` 为新规划编号，不占用 GAP/OBS/WIN 编号，不改变原 WIN-001～WIN-010 的“已登记·待统一修复”状态。
- **2026-12-28 Windows 真机测试问题登记（仅登记，待统一修复）**：GitHub Actions 构建的 `xingyue-reader-desktop.exe`（提交 `ebf523d`，SHA-256 `7c28bf2c...405766`）在 Windows 真机启动时弹出黑色控制台窗口，标题栏显示 exe 路径；新增 **WIN-001（P1 体验/打包配置）**，根因为 `apps/reader-desktop/src/main.rs` 缺少 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`。方案为入口补该属性、release 切 GUI 子系统、重新构建并真机复验无控制台窗口；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md` 与截图 `win001_console_window.png`。本轮未改业务代码，状态“已登记·待统一修复”。
- **2026-12-28 Windows 真机测试问题登记续（WIN-002/WIN-003，仅登记，待统一修复）**：新增 **WIN-002（P1 UI 图标/跨平台字体，范围扩展至全应用）**：阅读页顶栏三点、底栏搜索/目录/设置、阅读菜单，书架侧栏四项导航、右上角搜索/更多，以及账户菜单 9 项等图标均显示为方框；根因为多处 Slint 组件用 `Theme.font-ui`（`Noto Sans CJK SC`）文本绘制 `▤ ◉ ▭ ⌂ ☀ ☾ ⋮ ⌕ ☰ ⚙ ▣ ⇧ ◐ ▦ ◈ ⓘ ⇄ ↻ ✦ ⇩ ★ ☆ ¶ ≡ …` 等 Unicode 符号而字体缺字/未回退（涉及 `AppNavigation`、`AppTopBar`/`app.slint`、`BookshelfPage`、`ReaderPage`、`ReaderSettingsSheet`、`DiscoverPanels`、`SourcePanels`、`SubscriptionPanels`、`PaperControls` 等）；方案为新增 `PaperIcon` 矢量组件（Slint `Path` 对齐最新原型 SVG）全量替换非中文符号图标，并在 `ui_gate` 加回归检查。新增 **WIN-003（P1 交互/返回语义）**：阅读页顶栏「←」点击不能直接回书架，根因为顶栏返回复用 `root.reader-back()` → `bindings/reader.rs::reader_back` 的覆盖层/chrome/二次确认链条，chrome 展开时首次只收起 chrome、再点只进入 2.5s 二次确认；方案为拆独立回调 `reader-exit-to-shelf()` 直接调用 `reader_back_to_shelf`，系统返回/Esc 保留原多段与二次确认语义。截图 `win002_003_reader_icons_back.png`、`win002_shelf_sidebar_icons.png`、`win002_account_menu_icons.png`；详见 `01_issue_register.md`。本轮未改业务代码，状态“已登记·待统一修复”。
- **2026-12-28 Windows 真机测试问题登记续（WIN-004，仅登记，待统一修复）**：发现页左栏书源过多时无法滚动查看，超出条目被裁掉；代码核查 `DiscoverPanels.slint::DiscoverSourcesPanel` 在 `ScrollView` 内并列两个按 `compact-list` 条件切换的 `VerticalLayout` 兄弟内容，Slint `ScrollView` 未按唯一内容子项计算视口高度，外层左栏卡片 `clip: true` 裁掉超出部分。方案为收敛为单一无条件 `VerticalLayout` 内容容器（循环内按 `compact-list` 切换行组件）、校验左栏高度/滚动约束并宽窄屏复验 30+ 书源滚动与操作区；截图 `win004_discover_source_list_no_scroll.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-005，仅登记，待统一修复）**：发现页选真实书源后报「加载分类失败：发现源适配器尚未接入」；根因 `composition/bootstrap.rs` 的 `DefaultExploreRepository` 仍注入 `FixtureExploreSource`，后者只接受 `fixture://` 的 `explore_url`，真实 `http(s)` 源必报错；而新引擎 `xy-reader-source/src/pipeline/search.rs` 已实现 `explore_categories`/`explore_books`，缺桌面端 `NativeExploreSource` 适配器与 `SyncSource::explore_categories` 包装。方案：新增 `NativeExploreSource`（分类解析→稳定 `category_key`→索引映射→`explore_books`→`ExploreBook`，`detail_key_for` 编码详情键），按 `fixture://`/真实源分流注入，保留缓存/错误归属，补单测与本地 HTTP 源全链路及 Windows 真机复验；截图 `win005_explore_adapter_missing.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-006，仅登记，待统一修复）**：书架搜索只过滤本机书架、无法在线搜书；原型 `focusSearch()` 为跳转全局搜索页 `showView('search')`，当前 `BookshelfPage.slint` 搜索按钮展开内联 `search-row`，`bindings/bookshelf.rs::on_filter_shelf` 只调用 `BookshelfFeature::load_filter_with_query`，`feature.rs::set_filtered` 仅对本地 `name/author/source_name` 做包含匹配，书架只有 1 本示例书时输入「大明」必为空；全局搜索页/`NativeBookDiscovery` 已存在但书架入口未路由。方案：按原型将书架搜索按钮改为独立回调路由到全局搜索页并聚焦输入，移除书架内联筛选入口/空态分支，复用搜索→详情→加书架→返回刷新全链路，补入口/结果/返回回归与真机复验；截图 `win006_shelf_search_local_only.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-007，仅登记，待统一修复）**：导入书源弹窗只有 JSON 粘贴框，缺少原型的文件选择区/选择文件按钮及网络地址导入；`SourcePanels.slint` 文案自述“文件/网络导入暂未接入”，`bindings/source.rs::on_import_sources` 把输入原样交给 `parse_legado_json`，输入 URL/本地路径会按 JSON 解析报错；桌面壳未接文件对话框，`xy-reader-platform` 现有 `windows-sys` 未提供文件选择端口，`xy-reader-net` 请求能力未接导入。方案：按原型补文件区与选择文件按钮；平台层复用 `windows-sys` 实现原生文件选择/本地文件读取（大小/编码限制，不新增 crate）；`http(s)` 地址走 `xy-reader-net` 超时/大小上限抓取并解码后送同一 `parse_legado_json`；保留校验与成功/失败统计口径，补文件/网络/粘贴三路径测试与 Windows 真机复验；截图 `win007_import_source_no_file_url.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-008，仅登记，待统一修复）**：书源管理右栏「规则校验/校验书源」区块目前位于基本设置上方，用户要求移到下方；根因 `SourcePanels.slint::SourceDetailPane` 的 `VerticalLayout` 子项顺序为 标题→规则校验→基本设置→发现分类→操作按钮。方案为按 标题→基本设置→发现分类→重置/保存→规则校验 重排，保持绑定/回调/校验状态与样式不变，检查宽屏滚动与窄屏弹层可达、保存操作不被挤出；截图 `win008_source_check_order.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-009，仅登记，待统一修复）**：书源管理右栏缺少「基本/搜索/发现/详情/目录/正文」6 个页签及规则字段编辑表单；当前 `SourcePanels.slint::SourceDetailPane` 仅编辑名称/分组/地址/备注/发现分类开关，模型已有 `rule_search_json/rule_explore_json/rule_book_info_json/rule_toc_json/rule_content_json/header_json/extra_json/js_lib/concurrent_rate/book_url_pattern/variable_comment` 但 UI 未读写。方案：右栏增加 6 页签（切换字段区，默认基本），新建 `SourceRuleForm.slint` 控制行数；desktop binding 做字段投影/`serde_json::Value` 合并回写并保留未知键；缺失/未支持字段输入框显示 `---` 只读占位、不写库；基本/搜索/发现/目录/正文按用户字段清单映射，详情页签字段待用户补充（暂按 `ruleBookInfo` 常见字段占位）；保持保存/重置/切源/校验与滚动，补真机与回归；截图 `win009_source_rule_tabs_request.png`；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 Windows 真机测试问题登记续（WIN-010，仅登记，待统一修复）**：内置字体下载失败且原因不明；核查 `xy-reader-platform/src/fonts/spec.rs` 三款字体主地址与许可证均在 `github.com`/`raw.githubusercontent.com`，`mirrors` 为空，国内网络易不可达；`bindings/fonts.rs::fetch_and_install_builtin` 还单独依赖 raw 许可证下载，失败即整体失败；失败仅存 `FontStatus::Failed`/stderr，UI 仅显示「下载失败：<message>」，缺阶段/URL/HTTP 详情且主地址超时 120s。方案：配置并实测镜像列表、补应用内镜像源设置、许可证文本内置/回退、记录结构化失败阶段并在诊断页可见、中文安全文案、镜像哈希校验失败自动换源、保留重试/进度与 SHA-256 原子落盘；补超时/404/许可失败/哈希不匹配测试与 Windows 真机字体下载复验；不新增依赖/不改 `Cargo.lock`/schema；详见 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`，本轮未改业务代码。
- **2026-12-28 第十批（剩余 OBS 全量收口批）实施**：`task/ui-backend-fix-a3` 完成 OBS-014/019/022/023/025/031/036/040/042/043；补齐书签摘录恢复、TXT 坏正则保存校验与一次解码导入、发现批量分组/缓存写失败降级/追加去重/写后重载不谎报、缓存部分清理进度、备份保留最近10份与指纹缓存、维护页错误换行与外观布局、timeout 兼容说明与过滤偏移口径注记；方案见 `XY-PLAN-021 §17-§18`，证据 `host-a/tenth_batch_*`，提交 `949ccd6` 已合入 `main 7a364dd`（仅静态/离线验证，真实 UI/Windows 待复核）；原型差异注记项因 schema/文档约束保留待后续计划，不宣称关闭。
- **2026-12-28 第九批（P5-D 可确定 OBS 收口批）实施**：`task/ui-backend-fix-a2` 完成 GAP-002/003 与 OBS-006/007/009/010/015/016/018/020/021/026/030/033/034/038/039/047；修复发现页未消费属性与详情关闭代次、订阅前进快照恢复、首页时长/日期汇总错误/缺章显示、书签与规则失败清旧成功消息、替换规则编译缓存、置顶标记去重与分组滚动、诊断安全文本/原子导出、以及实现/契约注记；方案见 `XY-PLAN-021 §15-§16`，证据 `host-a/ninth_batch_*`，提交 `70cd2b0` 已合入 `main ee6ed78`（仅静态/离线验证，真实 UI/Windows 待复核）；OBS-019/022/023/025/031/036/040/042/043/014 及原型注记项保留待确认，不宣称关闭。
- **2026-12-28 第八批（P5-C 剩余缺口与 OBS 收口批）实施**：`task/ui-backend-fix-a` 完成 GAP-028/029、035/036/037/039、040、049/050/051/052/053、054、063/066/067、012/057/058/062 与 OBS-046/050；规则页头/术语/启停计数/字段可见标签、换源 4 项可用+真实逐条校验+清旧缓存、删书清缓存文件/索引、重导进度书签重定位/卷语义/路径查重/文学归组/添加页成功回书架、诊断 22 表+矩阵+最近错误、分组限长与信息全字段刷新/旧内置归一键、发现缓存指纹与状态清理、选区视口外隐藏操作条、日志统一 30 条；方案见 `XY-PLAN-021 §13-§14`，证据 `host-a/eighth_batch_*`，已合入 `main 90e693c`（仅静态/离线验证，真实 UI/Windows 待复核）；GAP-028/029 原型下拉/重置保留后续完善注记；真实 UI/Windows 产物待复核，不宣称关闭。

- 排查阶段只登记、不修改业务代码/UI/schema；修复优先级与批次由用户确认。
- **2026-12-28 第七批（P5-B1 规则正确性与阅读手动重净批）实施**：`task/ui-backend-fix-a` 完成 GAP-030/031/032/034；刷新/重试/手动重净统一使用目录原始章节避免作用域漂移；同 sort_order 替换规则按 created_at/id 稳定排序；运行期跳过历史空 pattern 并告警；阅读菜单新增替换净化项+真实启用数/成功 toast/0 条诚实提示/失败安全错误与日志；证据 `host-a/seventh_batch_*`、方案 `XY-PLAN-021 §12`；真实 UI 复核前不关闭。
- **2026-12-28 第六批（P5-A 订阅/首页/书签切片批）实施**：`task/ui-backend-fix-a` 完成 GAP-013/015/072/073、GAP-018/020/021、GAP-022；订阅已读进度不回退+显式标记已读保留 offset+舞台底栏固定；添加订阅成功选源清筛选关弹窗；首页记录按真实书籍存在性绑定/「查看书架」与系统返回拆分/今日一句改诚实空态/损坏目标不阻断且 stale 语义修正；书签按钮回书架与系统返回拆分；证据 `host-a/sixth_batch_*`、方案 `XY-PLAN-021 §11`；真实 UI 复核前不关闭。
- **2026-12-28 第五批（P4 UI 线程后台化/取消批）实施**：`task/ui-backend-fix-a` 完成 GAP-046/055/069/075/078 与 OBS-049/051；导入/维护缓存清理/诊断导出/阅读搜索走 `AsyncTasks`+代次+busy+提交失败安全错误回退，词典取消令牌贯通至执行器与 HTTP fetch 并补单测，AsyncTasks worker 失败/panic/提交失败不再静默，书架封面关闭不读盘+后台探测+缓存（解码仍 UI 线程每路径一次，已如实注明）；维护 Feature 拆分为 `maintenance.rs`+`maintenance_tasks.rs` 通过 G5；`app.slint=759`、schema v11、G5 保持；证据 `host-a/fifth_batch_*`、方案 `XY-PLAN-021 §10`；真实 UI/性能待大内存复核，均标“已实现，待大内存/真实 UI 复核”，不宣称关闭。
- **2026-12-28 第一批修复（P0）启动**：用户确认暂停项与全部修复批次一并推进；基线合并 `main`（含 VS-05 主机 B GAP-072/073）与 `task/stage3-audit-a @ c5664be`，修复分支 `task/ui-backend-fix-a` 从合并提交创建。第一批含 GAP-004、OBS-003、OBS-004②（含 OBS-005）及原型/设计注记；本机 2 vCPU/4 GiB/0 Swap，仅实施+轻量/静态验证，真实 UI 待大内存复核。
- **2026-12-28 第四批（P3 缓存/维护/小修批 + GAP-084）实施**：`task/ui-backend-fix-a` 完成 GAP-068/081/082、GAP-023/041/042/045/074 与 GAP-084；`CacheRepository::chapter_cached` 真实章节键查询、维护清理按钮空分类禁用与诊断卡高度、书签/书架搜索/置顶拖拽/分组空态/紧凑密度、搜索空态区分；`app.slint=756`、schema v11、G5 保持；证据 `host-a/fourth_batch_*`、方案 `XY-PLAN-021 §9`；真实 UI 待大内存复核，不宣称关闭。
- **2026-12-28 第三批（P2 弹层/返回/反馈槽批）实施**：`task/ui-backend-fix-a` 完成 GAP-027/044/059/060/064/065/077 与 GAP-033/017/048/056/061/070/071/076/080；`FilteredChapterText.warning`/`LoadChapterResult.filter_warning`/`ReaderState.filter_warning`/`ReaderUi.filter-warning` 增量透传，维护/发现/外观/缓存反馈槽清理与浮层拦截补齐；`app.slint=754`、schema v11、G5 未抬高；证据 `host-a/third_batch_*`（桌面壳 `cargo check` 通过并修复第二批遗留 3 处 `se(&String)` 编译错误）、方案 `XY-PLAN-021 §8`；真实点击/滚动/焦点验收待大内存复核，均不宣称关闭。
- **2026-12-28 第二批（P1 安全错误文案批）实施**：`task/ui-backend-fix-a` 在第一批后完成 GAP-014/016/019/024/025/026/038/043/047/079/083 的 Feature/Binder 安全中文映射与 GAP-025 SQLite UNIQUE 中文领域错误；`xy-reader-app --lib` 30/0、`xy-reader-store --lib` 20/0、根/桌面 fmt 0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11；证据 `docs/test/evidence/ui-backend-fix-20261228/host-a/second_batch_*`、方案 `XY-PLAN-021 §7`；本机未构建桌面壳/未跑真实 UI，全部标记「已实现，待大内存/真实 UI 复核」，不宣称关闭。
- 状态同步（2026-12-27）：阶段 0 原判保留作审计快照；GAP-001 已经用户确认由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。
- 判定：`D` 后端缺口/假闭环；`E` 文档/证据偏差；`C` 已知能力边界（不是缺陷）。阶段 0 登记 1 个 P2 行为缺口（GAP-001，已修复关闭）与 2 个 P2 文档/UI 卫生项；VS-03 阶段 2 新增 `GAP-004`（E-P2 文档旧路径/旧环境变量名）及 host-b 真实 UI 发现的 **GAP-005/006/007（P2）**；OBS-003/OBS-004 已按 host-b 实测更新。
- **2026-12-28 VS-19 初检编号避让**：`main`（VS-05 主机 B 复核 `d378c6a`）已占用 **GAP-072/073**；本分支 `task/vs19-audit-a`（基于 VS-18 审计链）新增从 **GAP-074 / OBS-043** 起。（VS-21 初检已占用 GAP-077～079/OBS-045～048；VS-06 主机 B 复核已使用 **GAP-080～082**；**阶段 3 主机 A 初检已使用 GAP-083～084/OBS-049～051**，后续主机 B 复核新问题统一从 **GAP-085 / OBS-052** 起。）
- **2026-12-28 VS-21 单轨轻量复核同步**：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ d6a69c8` 复核 VS-21（`21_vs21_audit.md §9`、`host-a/vs21_single_*`）：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`app lib` 30/0、`rule dictionary` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 **GAP-077（`ReaderDictionarySheet` 面板无拦截 `TouchArea`，面板空白/文本点击穿透遮罩关闭）、GAP-078（`dispatch_dictionary_task` 无取消句柄、执行器 `SourceCancel::new()`、代次只丢 UI 结果不中止 HTTP/worker 占用）、GAP-079（`format_lookup_error` 非 `RuleFailed` 直拼 `ReadingError` Display，泄漏 `storage error:`/`invalid input:`/SQLite 细节）** 与 OBS-045～048（含 OBS-048 更正：`AsyncTasks::spawn` 队列满溢出一次性线程，仅池关闭/线程创建失败返回 false 被忽略致永久 loading）仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-21 暂不判 A，真实 UI/桌面壳/全量待大内存集中补证；未改业务代码/UI/schema/依赖。
- **2026-12-28 VS-21 初检编号同步**：本分支 `task/vs21-audit-a`（基于 `task/vs19-audit-a @ 8e679fd`）在 VS-19 已占 GAP-074～076/OBS-043～044 后新增 **GAP-077～079 / OBS-045～048**；VS-06 主机 B 复核使用 **GAP-080～082**（原 N1/N2 与升级 OBS-013）；后续主机 B VS-21 复核新增当时从 **GAP-083 / OBS-049** 起（`main` VS-05 B 已占 GAP-072/073）；阶段 3 初检后现自 **GAP-085 / OBS-052** 起。
- **2026-12-27 规划状态同步（历史）**：GAP-005/006/007 已整理修复方案、规范约束与主机 A/B 资源分工，见 `docs/plan/XY-PLAN-018_VS03书源缺口GAP-005至007修复方案_v1.0.md`；该规划阶段未改业务代码。
- **2026-12-27 当前状态同步（修复完成）**：GAP-005/006/007 修复已由 `XY-IMPL-059` 完成，主机 A 实施+轻量验证（`task/vs03-gap-fix-a` @ `9f9ad46`，含桌面壳格式修正）、主机 B 全量/真实 UI 复核（`task/vs03-gap-fix-b` @ `d35cab4`，桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项、`nobody` 7/7 有效 411/0、25 张截图全部通过）、独立干净集成工作树复验并合入 `main`；三项已关闭，VS-03 审升级为 A；OBS-003/OBS-004②/GAP-004 经用户确认三项一起暂停（2026-12-27，保留登记、不纳入当前范围），下一片按 `XY-PLAN-017` 推进 VS-04 找书加书架。
- **2026-12-27 VS-04 初检同步**：`XY-PLAN-017` 阶段 2 下一片 VS-04 找书加书架（基线 `main 797b3e8`）主机 A 静态/轻量完成；新增 **GAP-008（D-P1）** 与 **GAP-009～012（均 P2）**，详见 `06_vs04_audit.md`；初检阶段不判 A。
- **2026-12-27 VS-04 主机 B 复核同步（文档回填）**：主机 B 基于 `task/vs04-audit-a` @ `7dc118d` 完成 `task/vs04-audit-b` @ `844fdca`（仅新增 `remote-vs04-b*` 证据：37 张真实 UI 截图、日志、DB 快照），自动化全绿（桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项经 `nobody` 复验 7/7 有效 411/0、`b_find_and_add_book` 1/0、`u_p3_real_source_host` 2/0、fmt/两门禁 0/0）且真实 UI 主链路/重启通过；**GAP-008～012 全部经真实 UI 确认**（无新增 D 级缺口），补充 OBS-008（真实源全失败与空结果占位并存）；**VS-04 暂不判 A**；主机 A 已在独立干净集成工作树复核并快进合入 `main`。2026-12-27 后续用户决定见本文件顶部「VS-04 修复方案落库」：GAP-012 移交 VS-16，GAP-008/009/010/011 + OBS-008 方案 `XY-PLAN-019` 待确认启动。
- **2026-12-27 VS-04 修复方案落库（仅规划，不改业务代码）**：用户确认 **GAP-012 归 VS-16**，不纳入 VS-04 本批；GAP-008/009/010/011 与随行的 OBS-008 已整理问题事实、根因、修复设计、规范/原型约束、主机 A/B 分工与资源估算、验收最小集及可直接转发提示词，见 `docs/plan/XY-PLAN-019_VS04找书加书架缺口GAP-008至011修复方案_v1.0.md`；当前状态为**方案已整理·待确认启动**，本轮未修改业务代码/UI/schema/依赖，VS-04 仍暂不判 A。
- **2026-12-27 VS-04 最终状态同步（修复关闭·VS-04 判 A）**：`XY-IMPL-060` 已完成。主机 A `task/vs04-gap-fix-a @ 94c810f` 实现 GAP-008（写前分组校验）、GAP-009（详情消息纯助手）、GAP-010 + OBS-008（搜索空词/状态投影/错误态隐藏空占位）、GAP-011（`safe_error_text` 安全中文）及主机 B 复核新增 N1（搜索错误态透明弹性占位）/N3（空词清输入框）/N2（发现空源态提示/chips 非拉伸 + 透明占位）；主机 B 首轮 `task/vs04-gap-fix-b @ bf26521`（37 张截图）复核 GAP-008～011 + OBS-008 生效并发现 N1～N3；主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图）复核 N1～N3 均通过、GAP 快速回归通过。自动化全绿：桌面壳 34 passed/0 failed/2 ignored、根 workspace 418 passed/1 failed（既有 root 权限项经 `nobody` 同二进制 7/0 有效 419/0，不宣称 root 全绿）、`vs04_gap_fixes` 3/0、app lib 30/0、`xy-doctor` 7/0、fmt/两门禁 0/0。独立干净集成工作树合并 `b4d840a`、`f6de6f0` 并推送 `main`；**GAP-008/009/010/011 + OBS-008 + N1/N2/N3 全部关闭，VS-04 判定为 A**；GAP-012 仍移交 VS-16，OBS-003/OBS-004②/GAP-004 暂停，OBS-005/006/007 不纳入。
- **2026-12-27 VS-05 初检同步（主机 A 静态/轻量，待 host-b 复核）**：阶段 2 下一片 VS-05 订阅阅读（基线 `main 2091113`，分支 `task/vs05-audit-a`）新增 **GAP-013（D-P1 文章手动标记已读无效/单页不可达且虚假成功）**、**GAP-014（D/E-P2 订阅错误文案英文前缀/内部细节并持久化）**、**GAP-015（D/UI-P2 添加订阅成功不关闭弹窗/不选中新源/筛选可能隐藏新源，待 host-b 确认）**，以及 OBS-009（添加弹窗文案与能力不符）、OBS-010（Alt+Right 前进恢复资源/舞台丢 article_id）、OBS-011（源行 state 仅可访问标签，失败原因重进后不可见）；详见 `07_vs05_audit.md` 与 `host-a/vs05_probe.txt`；初检不判 A，未改业务代码/UI/schema/依赖，待主机 B 真实 UI/自动化复核与用户确认修复批次。
- **2026-12-27 VS-11 初检同步（主机 A 静态/轻量，待 host-b 复核）**：阶段 2 第十片 VS-11 换源（基线 `task/vs10-audit-a @ 5009d83`，分支 `task/vs11-audit-a`）完成只读初检（`j_book_switch` 2/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11）；新增 **GAP-035（D/UI-P2 换源选项 8 项仅会话状态不传后端、toast 假生效）**、**GAP-036（D/UI+E-P2 顶部菜单校验作者/加载详情 no-op、菜单/选项切换不写阅读日志）**、**GAP-037（D-P2 逐条校验纯本地 520ms 计时按初始 chapter_count 枚举、无后端校验）**、**GAP-038（D/E-P2 换源错误文案直出英文前缀/detail_key）**、**GAP-039（B/D-P2 换源后旧章节缓存孤儿且删除已下载章节无后端）** 与 OBS-027（详情失败候选静默丢弃/目录失败记 0 无原因）、OBS-028（切换失败旧正在切换消息与错误并存）；详见 `13_vs11_audit.md`、`host-a/vs11_probe.txt`；初检不判 A，未改业务代码/UI/schema/依赖，待主机 B 复核与用户确认修复批次。


- **2026-12-28 VS-17 单轨轻量复核同步**：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ 8c9b915` 复核 VS-17（`18_vs17_audit.md §9`、`host-a/vs17_single_*`）：`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 **GAP-063（独立 S10/「默认」vs 原型模态/「未分组」、无 maxlength）、GAP-064（移动/书籍信息弹层缺遮罩/面板拦截）、GAP-065（Esc 先退选择致移动弹层残留且错误被遮罩挡）、GAP-066（换源成功后信息仅刷新来源字段）、GAP-067（0011 未归一 `is_builtin/group_code`，影子组/移动被拒）** 与 OBS-037～039 均仍存在；既有 GAP-040～045 沿用 VS-12 复核结论、本片未动；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-17 暂不判 A，真实 UI/桌面壳/全量待大内存集中补证；未改业务代码/UI/schema/依赖。
- **2026-12-28 VS-19 单轨轻量复核同步**：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ f4ba64e` 复核 VS-19（`20_vs19_audit.md §9`、`host-a/vs19_single_*`）：`r_appearance` 5/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、`model settings` 14/0、`platform system_theme` 2/0、`store lib` 20/0、fmt/两门禁 0/0、schema v11；源码复核 **GAP-074（`compact` 仅声明/传参、布局无引用，舒适/紧凑无效）、GAP-075（本地封面在 `shelf_items_with_query` 同步逐本 `Image::load_from_path`、不检查 `show_covers`、无缓存/代次，`refresh_shelf_view` 大量 UI 回调同步调用）、GAP-076（`run_appearance_action` 失败仅 stderr+维护页 `maintenance-appearance-error`，侧栏/底栏切换失败当前页无反馈）** 及 OBS-043～044、VS-06 GAP-016 同口径仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-19 暂不判 A，真实 UI/桌面壳/全量待大内存集中补证；未改业务代码/UI/schema/依赖。
- **2026-12-28 VS-16 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 下一片 VS-16 发现页（基线 `task/vs15-audit-a @ bbd1ded`，分支 `task/vs16-audit-a`；`17_vs16_audit.md`、`host-a/vs16_*`）完成只读初检（`o_explore` 6/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-057（D+UI-P2 `refresh_source` 分类成功+书单失败被吞并虚假报成功）**、**GAP-058（D+UI-P2 来源改组后分组筛选滞留空白）**、**GAP-059（D+UI-P2 编辑来源弹层缺遮罩拦截、固定高 396 风险）**、**GAP-060（D+UI-P2 放弃编辑确认不续原意图且无脏改动也弹确认）**、**GAP-061（D+UI-P2 成功 message/stale 投影未接 UI、旧成功消息不清理）**、**GAP-062（D+B+E-P2 书源更新 explore_url/导入后发现缓存不失效）** 与 OBS-034～036；**GAP-012（移交 VS-16）探针确认仍存在**，不重复编号；初检不判 A，待主机 B 复核与用户确认修复批次。
- **2026-12-28 VS-18 单轨轻量复核同步**：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ 50b350f` 复核 VS-18（`19_vs18_audit.md §9`、`host-a/vs18_single_*`）：`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、fmt/两门禁 0/0、schema v11；源码复核 **GAP-068（当前章状态仍按 `content.cached && chapter_cache_entries > 0` 推断、无按章 key 存在性查询）、GAP-069（维护页/阅读页概览与清理均同步 UI 线程，无 AsyncTasks/忙态/请求代次）、GAP-070（刷新/重载失败保留旧 `cache_message` 与错误同屏）、GAP-071（阅读页浮层清理失败只写全局 `error_text`，不投影浮层错误/剩余概览，全局条 y=height-220 绘制在浮层之后）** 及 OBS-040～042、VS-06 GAP-016/017 仍存在；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；VS-18 暂不判 A，真实 UI/桌面壳/全量待大内存集中补证；未改业务代码/UI/schema/依赖。
- **2026-12-28 VS-18 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 下一片 VS-18 缓存查看与维护补全（基线 `task/vs17-audit-a @ e9e8a70`，分支 `task/vs18-audit-a`；`19_vs18_audit.md`、`host-a/vs18_*`）完成只读初检（`q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`app lib` 30/0、探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-068（D+B+UI-P2 当前章已缓存状态按本次命中+总条目推断，首次加载/他章残留误报）**、**GAP-069（D+E-P2 缓存概览/清理 UI 线程同步执行，未走 AsyncTasks）**、**GAP-070（D+UI-P2 刷新/重载失败保留旧成功消息与错误同屏）**、**GAP-071（D+UI-P2 阅读页浮层清理失败不投影浮层错误/概览，全局错误条与浮层重叠待 host-b）** 与 OBS-040～042；VS-06 GAP-016/017、OBS-012～014 及 VS-12 GAP-040/VS-11 GAP-039 沿原编号不重复；初检不判 A，待主机 B 复核与用户确认修复批次。
- **2026-12-28 VS-17 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 下一片 VS-17 书架分组与编辑态（基线 `task/vs16-audit-a @ 14c1c3c`，分支 `task/vs17-audit-a`；`18_vs17_audit.md`、`host-a/vs17_*`）完成只读初检（`p_bookshelf_groups` 5/0、`k_bookshelf_management` 2/0、`app lib` 30/0、迁移探针 1/0 后删源码、fmt/两门禁 0/0、schema v11）；新增 **GAP-063（D+UI+E-P2 分组管理独立页/删除去向与最新原型模态冲突、无 maxlength）**、**GAP-064（D+UI-P2 移动分组/书籍信息弹层缺遮罩与面板拦截）**、**GAP-065（D+UI-P2 移动弹层打开时 Esc/返回先退选择且弹层残留）**、**GAP-066（D+UI-P2 书架换源成功后信息弹层仅刷新来源字段）**、**GAP-067（D+E-P2 0011 未归一遗留真实内置行出现只读影子组且移动被拒）** 与 OBS-037～039；与 VS-12 GAP-040～045 同族不重复编号；初检不判 A，待主机 B 复核与用户确认修复批次。
- **2026-12-27 VS-12 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 第十二片 VS-12 书架管理（基线 `task/vs11-audit-a @ 34d93f0`，分支 `task/vs12-audit-a`，叠加核对当前书架页 VS-17 分组/编辑态/拖拽/信息/书架换源与 `XY-IMPL-046` Phase 2 视觉）完成只读初检（`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11）；新增 **GAP-040（D+UI+E-P2 最新原型“移出保留进度缓存”与硬删级联进度书签冲突 + 删除后章节缓存孤儿）**、**GAP-041（D+UI-P2 搜索 query 非空时「收起」无效）**、**GAP-042（D+UI-P2 置顶卡仍可拖拽/落点并报 `invalid input:`）**、**GAP-043（D+E-P2 书架错误文案直出英文前缀/内部 ID）**、**GAP-044（D+UI-P2 删除二次确认遮罩缺少拦截可穿透）**、**GAP-045（D+UI-P2 空自定义分组误套书架全局空态文案）** 与 OBS-029（原型菜单/管理弹层差异，部分已登记边界）、OBS-030（置顶标记重复/实现记录滞后）；详见 `14_vs12_audit.md`、`host-a/vs12_*`；初检不判 A，未改业务代码/UI/schema/依赖，待主机 B 复核与用户确认修复批次。

- **2026-12-27 VS-13 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 第十三片 VS-13 本地导入与添加 URL（基线 `task/vs12-audit-a @ 8305bac`，分支 `task/vs13-audit-a`；`15_vs13_audit.md`、`host-a/vs13_*`）完成只读初检：`l_local_import` 6/0、`xy-reader-local --lib` 0/0、`app lib` 30/0、临时探针 1/0（源码已删）、fmt/`ui_gate` 742 0/0/`engine_gate` v1.6 0/0、schema v11。新增 **GAP-046（D+E-P1 UI 线程同步执行导入与 URL 网络抓取）**、**GAP-047（D+E-P2 导入错误文案直出英文前缀/OS 错误/示例 URL）**、**GAP-048（D+UI-P2 成功提示残留与错误条并存）**、**GAP-049（D+B-P2 URL 重导更新目录后进度/书签 chapter_id 被置空）**、**GAP-050（D+B+UI-P2 卷规则卷条被当正文打开空白页/章数不一致）**、**GAP-051（D+B-P2 同文件路径变体重复建书）**、**GAP-052（D+UI+E-P2 独立页「导入 / URL」与最新原型「添加本地书籍」模态不一致）**、**GAP-053（D+B+UI-P2 未按原型归入「文学」优先分组）**，观察 OBS-031～032；VS-13 暂不判 A，待主机 B 复核与用户确认修复口径；暂停项与 GAP-012 未动。
- **2026-12-28 VS-15 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机仍不可用）**：阶段 2 下一片 VS-15 导出与诊断（基线 `task/vs13-audit-a @ 91ad38d`，分支 `task/vs15-audit-a`；VS-14 已随 VS-07 综合初检完成故跳过）完成只读初检（`n_export_diagnostics` 3/0、`app lib` 30/0、探针 1/0、fmt/两门禁 0/0、schema v11）；新增 **GAP-054（D+E-P2 报告仅 11/22 张表计数且缺平台能力矩阵/最近错误摘要，未对齐 `XY-ARCH-011 §5.2` 与 `XY-IMPL-016 §3`）**、**GAP-055（D+E-P2 UI 回调同步执行诊断导出/DB 计数/全量备份解析/写文件，未走 AsyncTasks）**、**GAP-056（D+UI-P2 导出失败后旧成功消息+绝对路径残留并与错误同屏）** 与 **OBS-033（报告最近备份失败行直出原始英文/JSON 错误与内部 backup id；同毫秒覆盖同名文件、直接 `fs::write` 非原子；`XY-IMPL-016` 旧 schema/路径滞后）**；VS-06 已登记 GAP-016/017、OBS-012～014 不重复编号；详见 `16_vs15_audit.md` 与 `host-a/vs15_*`；初检不判 A，未改业务代码/UI/schema/依赖；VS-05～VS-13 host-b 复核待另一台主机恢复后执行。

- **2026-12-27 VS-06 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机暂不可用）**：阶段 2 下一片 VS-06 基础维护（基础 `task/vs05-audit-a @ 5fa9943`，分支 `task/vs06-audit-a`，覆盖 `XY-IMPL-007/016/023/024` 与最新原型维护页/账户菜单入口）新增 **GAP-016（D/E-P2 维护页错误文案直出英文前缀/OS 错误/缓存 key/绝对路径）**、**GAP-017（D/UI-P2 关闭维护页重进备份区虚假显示「已取消恢复」）** 与 OBS-012（诊断成功消息绝对路径）、OBS-013（诊断卡高度偏紧待 host-b 真实 UI 确认）、OBS-014（备份无清理、进页同步解析全部备份）；详见 `08_vs06_audit.md` 与 `host-a/vs06_probe.txt`；`e_basic_maintenance` 7/0、`q_cache_maintenance` 3/0、`r_appearance` 5/0、`n_export_diagnostics` 3/0、`app lib` 30/0；初检不判 A，未改业务代码/UI/schema/依赖；VS-05 host-b 复核仍待另一台主机恢复后执行。
- **2026-12-27 VS-07 初检同步（主机 A 静态/轻量，待 host-b 复核；另一台主机暂不可用）**：阶段 2 下一片 VS-07 统计与首页续读（基线 `task/vs06-audit-a @ daed518`，分支 `task/vs07-audit-a`，合并核对 VS-14 首页补全、VS-20 首页补缺、`XY-IMPL-042/045` 与 `XY-PLAN-016` Phase 1 首页校准、最新整合原型首页）新增 **GAP-018（D/UI-P2 首页阅读记录行/全部记录错绑 recent 下标致错书或无响应、维护页入口「查看书架」回维护页）**、**GAP-019（D/E-P2 首页错误文案直出英文前缀/源失败内部 stage·message/令牌细节/缺章 UUID）**、**GAP-020（D/E-P2 今日一句写死原型引文与《山河入卷》第二章，空白库仍展示，背离 `XY-PLAN-016`/`XY-IMPL-052 §5`）**、**GAP-021（D/UI-P2 单条损坏 `reading.goal` 阻断整个首页本地聚合、清除后不自动重载、本地失败+推荐成功 stale 误清）**，及 OBS-015（取消目标编辑残留校验错误）、OBS-016（本地日期汇总失败仅 stderr/标记读错被吞与 `XY-IMPL-025 §4` 偏差）、OBS-017（推荐 `SearchBooks("")` 真源空词/部分源失败边界）、OBS-018（记录时长秒数/第 0 章/默认文案小口径）；详见 `09_vs07_audit.md`、`host-a/vs07_probe.txt`；`f_home_statistics` 4/0、`m_home_completion` 3/0、`s_vs20_home_goal` 7/0、`app lib` 30/0、fmt/两门禁 0/0，临时探针 1/0（源码已删）；初检不判 A（VS-14/VS-20 随此综合初检暂不判 A），未改业务代码/UI/schema/依赖，待主机 B 真实 UI/自动化复核与用户确认修复批次。

- **2026-12-28 阶段 3 单轨轻量复核同步**：按 `XY-PLAN-017 §6` 单轨策略在 `task/stage3-audit-a @ 3ee8ac9` 复核阶段 3（`22_stage3_audit.md §10`、`23_ui_increment_trace_matrix.md §7`、`host-a/stage3_single_*`）：`app lib` 30/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0、`q_cache_maintenance` 3/0、fmt/两门禁 0/0、schema v11；源码复核 **GAP-083（保存进度/结束会话/搜索跳转/刷新失败直拼 `{error}`，`reader_open_error` 取原 `last_error`，`user_message` 仅 SourceFailed 映射）、GAP-084（`has-query = query != ""`，空白与正文未加载误显「没有找到匹配内容」、文案未对齐「没有找到相关内容」）、OBS-049（逐键同步整章扫描无防抖/后台/上限）、OBS-050（原型 80/20 vs 规范/实现 30、XY-IMPL-050 滚动注记滞后）、OBS-051（AsyncTasks 溢出事实更正）** 仍存在；Phase 6 三浮层面板拦截/Overlay 优先级/页面直读 global 0 静态通过；UI 专项项结论维持；无新增 GAP/OBS（后续自 GAP-085/OBS-052 起）；阶段 3 整体暂不判 A，真实 UI/异常路径/慢章压测/UI 专项项点击待大内存集中补证；未改业务代码/UI/schema/依赖。
- **2026-12-28 阶段 3 UI 增量矩阵补充**：`23_ui_increment_trace_matrix.md` 补齐 `XY-PLAN-016 Phase 0–7` 逐项映射与 4 个 UI 专项项（`UI-P1-01` 根壳/账户菜单9项/共享控件、`UI-P4-01` 订阅资源详情/舞台 Route16/17、`UI-P6-01` 阅读回归浮层、`UI-P7-01` Phase7 未逐项重放清单）；静态无新增 GAP/OBS、不占编号，后续新问题仍自 **GAP-085 / OBS-052** 起；host-b 阶段 3 复核清单已同步到 `22_stage3_audit.md §7`。
- **2026-12-28 阶段 3 主机 A 初检同步**：`task/stage3-audit-a`（基于 `task/vs21-audit-a @ 01472e3`）完成 Phase 0–7 增量专项只读初检（`22_stage3_audit.md`、`host-a/stage3_*`）；新增 **GAP-083（D+E-P2 搜索跳转/刷新/保存进度/日志错误直出）**、**GAP-084（D+UI-P2 搜索空白输入/正文未加载误判无结果）**、**OBS-049（搜索逐键同步扫描性能）**、**OBS-050（原型日志上限 80/20 与规范 30 及 XY-IMPL-050 滚动记录滞后）**、**OBS-051（OBS-048 AsyncTasks 溢出事实更正）**；阶段 3 暂不判定整体 A，后续新编号自 **GAP-085 / OBS-052** 起。
- **2026-12-28 VS-06 主机 B 复核同步**：`task/vs06-audit-b @ c16ddf8`（基于 `daed518`）完成真实 UI/自动化复核（36 张截图/15 份日志/DB 快照，桌面壳 34/0/2 ignored、根 418/1 既有 root 权限项经 `nobody` 7/0 有效 419/0、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0、schema v11）；**GAP-016/GAP-017 与 OBS-012/OBS-013/OBS-014 全部确认复现**；新增 **GAP-080（D+UI-P2 原 N1：维护页错误条位于滚动首行不吸顶/底部操作失败不可见，且成功外观操作后旧错误残留）**、**GAP-081（D+UI-P3 原 N2：0 条缓存分类行「清理」按钮未禁用）**，原 **OBS-013** 按初检定级条件升级为 **GAP-082（D+UI-P3 诊断卡固定 104px 致按钮约 30px 压缩/贴底）**；其余 VS-06 结论暂不判 A，待用户确认修复批次；未改业务代码/UI/schema/依赖，暂停项与 GAP-012 未动；详 `08_vs06_audit.md §8`、`remote-vs06-b.md`。

## GAP-001（D/E，P2，已修复，host-b 复核通过并合入 main）：阅读设置保存成功后重排失败，持久化/current/字体 active 未回滚，与提示“已回滚阅读设置”不一致

**关联切片/UI**：VS-02 基础阅读设置；`ReaderSettingsSheet` 所有设置回调与字体切换入口。

**文档声明**：
- `XY-IMPL-002 §3.1`：设置「若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变」。
- 当前 UI 错误文案（`apps/reader-desktop/src/bindings/settings.rs:56-58`）：`排版失败，已回滚阅读设置`。

**实际链路（当前基线）**：
1. `ReaderSettingsFeature::update`（`crates/xy-reader-app/src/features/settings/mod.rs:52-67`）先 `self.save.execute(candidate)` 持久化；成功即 `self.current = saved` 并清空 `last_error`，随后才通知重排。
2. `ReaderSliceHost::sync_reader_settings`（`crates/xy-reader-app/src/host.rs:210-212`）调用 `ReaderFeature::apply_settings`（`features/reader/feature.rs:353`）；失败时只回滚 `ReaderFeature.settings`，`ReaderSettingsFeature.current` 与 `app_settings("reader.settings")` 保持新值。
3. `bindings/settings.rs:48 commit_settings` 在 `sync_reader_settings()` 返回 false 时仍用 `host.settings().current()`（新值）投影到窗口，并用其重建页面，最后提示「已回滚阅读设置」。
4. `run_settings_action`（`settings.rs:90-111`）只要设置保存成功就返回 `true`，不返回布局是否应用成功；`bindings/fonts.rs:96-112 apply_font_by_id` 因此不会在重排失败时回滚 `font_provider` 的 active 字体。
5. 重启后仓储重新加载新设置，可能再次进入失败态；用户看到提示“已回滚”但设置控件/数据库并非旧值。

**影响**：仅当设置持久化成功、随后阅读排版失败时触发；正常路径无影响。属于失败原子性/错误文案与真实状态不一致（假“已回滚”），非主链路阻断。

**现有测试缺口**：
- `c_reading_resume::reading_settings_apply_immediately_and_persist_across_restart` 只覆盖成功路径（本轮 12/12 通过）。
- 无“保存成功 + 排版失败”的失败注入/回滚测试；`fonts.rs` 回滚分支无覆盖。

**建议修复方向（历史；GAP-001 后续已按 `XY-IMPL-058` 修复关闭）**：
- 方案 A（优先）：把重排纳入同一事务式提交——先计算/应用排版的候选态或暂存设置，排版成功后再提交 `ReaderSettingsFeature.current` + 仓储；失败则全部保持旧值并回滚字体 active、恢复旧投影。若排版日志/重建依赖已持久化值，可在 `save` 前备份旧值并在 `commit_settings` 失败时调用仓储恢复旧值（需要接口支持；避免只改内存）。
- 方案 B（文档降级，不推荐优先）：若产品接受“设置已保存但排版未生效”，则修正文档与文案，明确提示“已保存，排版失败，重启后仍生效/需改回”，并同步修正字体 active 状态，不再声称已回滚。需用户确认语义选择。
- 补测试：失败注入覆盖「持久化成功、`apply_settings` 返回 false」的路径，断言 `ReaderSettingsFeature.current`、DB、字体 active、UI 投影与文案一致，并验证重启后不落入失败新值。

**状态（2026-12-27 复核合入）**：用户已确认「现在修复」，修复方案与文档约束见 `docs/engineering/XY-IMPL-058_GAP-001阅读设置失败回滚修复实施记录_v1.0.md`，代码提交 `de83f83`、文档/主机 A 证据 `abb2c04`；host-b 复核分支 `task/gap001-audit-b` @ `c0b3edb` 仅新增证据文件。host-b（8 GiB）实测：app lib 25/0、c_reading_resume 12/0、c_reading_settings_rollback 1/0、桌面壳 27 passed / 2 ignored、xy-doctor 7/0、根 workspace 406 passed / 1 failed（root 权限既有项，`nobody` 复验 7/7，有效 407/0）、fmt 与 ui_gate/engine_gate 0/0、桌面 build exit 0；真实 UI（Xvfb+openbox，22 张截图）VS-02 正常路径全部通过并重启保持，无回归。失败/回滚态真实 UI 未自然触发、未注入，由自动化测试覆盖；Android NDK 与 fixture 200 源环境受限未执行。主机 A 已在独立干净集成工作树合入 `main`，证据 `docs/test/evidence/gap001-rollback-20261227/remote-gap001-b.md`。

## GAP-002（E，P2）：VS-01/VS-02 实现记录部分路径与表述已落后但未标历史

- `XY-IMPL-001 v1.2` 使用旧 `crates/xy-reader-core`、`xy-reader-feature`、`xy-reader-host`、`xy-reader-data`、`xy-reader-platform` 的 `TextChapterLayout`、`apps/reader-slice` 路径，并写“UI 层不接触内容/渲染内部结构”。当前实现为 `xy-reader-app` + `xy-reader-store` + `xy-reader-text` + `xy-reader-desktop`；阅读页由壳层 `reader_render.rs`/`reader_page.rs` 调 `xy-reader-render`/`xy-reader-text` 投影到 `ReaderUi`，符合 `XY-ARCH-007 v2.0 §2.8` 的组合根/平台视图渲染职责，不是功能缺口。
- `XY-IMPL-002 v1.0` 仍使用旧字体族字面量/旧主题名与旧目录路径；当前是逻辑字体 ID（`system`/`serif`/`imported:*`）与 `ReadingTheme`（米白/墨夜/豆沙等）。
- 建议：最终文档收口时给 `XY-IMPL-001/002` 顶部加 `历史路径/当前映射见 XY-ARCH-005 §8.1 与 XY-IMPL-055/057` 注记，不改历史验收结论；无需改代码。

## GAP-003（E，P2，非用户可见）：未使用的 `HomeUi.open_home_discover` 声明未绑定

- `ui_callback_inventory` 显示 `HomeUi.open_home_discover` 无 Rust handler。
- 核对：`HomePage.slint` 发现入口经页面局部 callback 在 `app.slint:420` 直接调用已绑定的 `ExploreUi.navigate-discover()`；该 global 声明当前未被页面使用，不造成按钮无响应。
- 建议：阶段 3 做 UI 清理时删除或用注释标注保留原因；不列为 D。

## VS-03 阶段 2 主机 A 记录（2026-12-27）

- 基线 `main bb9ba88`；详表 `05_vs03_audit.md`、证据日志 `host-a/vs03_*.txt`、夹具 `host-a/vs03_source_*_fixture.json`。
- 静态五层链路（UI → Binder → Feature/用例 → Port/Adapter/Repository → SQLite/doctor）完整；`a_source_ready` **2 passed**（新增磁盘重启持久化与单对象/包装/幂等覆盖）、`xy-reader-app --lib` **25 passed**、`xy-doctor` **7 passed**、fmt/`ui_gate`/`engine_gate` 通过；未发现 D 级后端缺口，也无新业务修复候选。
- 合法边界（C，不判 D）：规则校验仅表示已保存配置完整性、不联网；文件/网络导入未接入且弹窗底部有说明；更多按钮提示无可用操作（`XY-IMPL-049 §5`）。
- 主机 A 未在 4 GiB 环境执行桌面壳完整测试/根全量；host-b 初检已回传（`remote-vs03-b.md`）：自动化全绿、真实 UI 49 张截图主链路通过但发现 GAP-005/006/007；初检阶段暂不关闭为 A，修复方案整理为 `XY-PLAN-018`（**后已由 `XY-IMPL-059` 修复并复核关闭，见 GAP-005/006/007 状态**）。

## GAP-004（E，P2，文档）：VS-03 实现/UI 记录仍使用旧目录与旧环境变量名

- `XY-IMPL-003 v1.0`（及 `XY-IMPL-049 v1.0`）写于旧壳阶段：旧 `apps/reader-slice`、旧 `crates/xy-reader-*` 路径与 `XINGYUE_SLICE_SEED_SOURCES_DEMO`；当前对应 `apps/reader-desktop`、`xy-reader-app/store/model` 与 `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`（`apps/reader-desktop/src/composition/bootstrap.rs:365`）。
- 不影响当前功能/测试；建议阶段 5 文档收口统一加旧→新映射注记，不改历史验收结论。与 GAP-002 同类，可合并处理。
- **状态（2026-12-28，第一批修复）**：已在 `XY-IMPL-003/004/049` 顶部加旧→新路径、crate、测试命令与环境变量映射注记；不改历史验收结论。

## GAP-005（D，P2，已修复关闭）：宽屏保存/再导入后陈旧列表 index 导致详情与 toast 错指另一条书源（host-b F1）

- **关联切片/UI**：VS-03；宽屏 `SourcePage`/`SourceDetailPane` 保存与导入成功路径。
- **现象**：编辑 A（保存前 index=1）保存后 DB 正确更新，但列表按 `updated_at DESC` 把 A 移到顶部；Binder 仍用旧 index 重选，右侧详情切到 B，toast 显示「已保存『VS03测试书源乙』」。再导入同样按旧 `current_edit` 重选，详情错指 B。窄屏保存后关闭模态不触发。
- **根因**：`crates/xy-reader-store/src/database/stores/source_store.rs:13` 排序为 `manual_order ASC, updated_at DESC, name ASC`；`apps/reader-desktop/src/bindings/source.rs:659-718`（保存）与 `:530-543`（导入）在 `apply_source_snapshot` 后用保存前列表下标重选，toast 用 `window.get_edit_name()`（可能已被重选后的另一书源覆盖）；`apply_source_snapshot` 对可见编辑项会 `apply_source_select(current_edit)` 重载基准。数据库本身正确、无脏写。
- **证据**：`remote-vs03-b.md §5 F1`、截图 `remote-vs03-b-21_a_saved_5checks.png`、`remote-vs03-b-33_reexport_success_toast.png`。
- **建议**：更新前记录稳定 `source_id`，快照后用 `source_id` 定位并重选；toast 使用提交的 `edit.name.trim()`；导入成功按原 `source_id` 恢复选中或明确清空；**行内启停同样推进 `updated_at`，须一并按当前编辑项 `source_id` 重定位**；补「删除/更新导致排序变化」的 Binder/UI 回归测试。**建议在 VS-03 产品验收前修复**（方案见 `XY-PLAN-018`，后已按 `XY-IMPL-059` 修复关闭）。

**规划（2026-12-27，历史）**：修复设计、测试和主机分工见 `XY-PLAN-018 §3.1`；主机 A 实施并做应用层/Binder 单测，主机 B 真实 UI 复核（保存/再导入/行内启停重排）。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` / `XY-PLAN-018` 已实施：新增 `source_selection.rs`（稳定 `source_id` 定位与单测）、`source_projection.rs`；保存/导入/行内启停写后先按 id 对齐再投影，toast 用写前捕获名称；`source.rs` 737→677 行。主机 A `a_source_ready` 3 passed（含重排稳定 id 测试）；主机 B 真实 UI 复核保存重排、再导入重排、行内启停+脏态确认均未串源并重启保持（`docs/test/evidence/vs03-gap-fix-20261227/remote-b.md` 截图 06～09、23～24），无新增 D/E。

## GAP-006（D/E，P2，已修复关闭）：保存校验/唯一键错误暴露内部前缀与 SQLite 信息，且重置/筛选后旧错误重现（host-b F2）

- **现象**：空名称保存显示 `invalid input: 书源名称不能为空`；重复 URL 显示 `storage error: UNIQUE constraint failed: book_sources.source_url`。随后点「重置」横幅消失，但切换筛选/搜索时旧错误横幅再次出现。
- **根因**：`BookSourceFeature::update_source` 直接存 `error.user_message()`（`crates/xy-reader-app/src/features/source/mod.rs:121-139`），`ReadingError::user_message()` 对 `InvalidInput`/`Storage` 直接 `to_string()`（`crates/xy-reader-model/src/error.rs:13-37`）；导入路径 Binder 已剥离前缀但保存路径未处理。重置仅清窗口错误，未调 `SourcesFeature::clear_error()`；筛选/搜索 `snapshot()` 会重新投影 Feature 的 `last_error`。
- **证据**：`remote-vs03-b.md §5 F2`、截图 `24_save_empty_name_error`、`25_duplicate_url_error`、`26_filter_enabled`、`27_filter_disabled_detail_closed`、`47_recheck_clears_error`。
- **建议**：Data/Store 边界把唯一键冲突翻译为领域可读原因（如「书源地址已存在，请更换后重试」），Feature 按动作映射安全中文文案，SQLite/解析技术细节仅写日志；重置/搜索/筛选/切换/关闭导入统一 `clear_error()`；补错误文案与重置/筛选回归测试。

**规划（2026-12-27，历史）**：精确映射、日志与测试见 `XY-PLAN-018 §3.2`；保持 `ui/**` 错误条布局与文案样式不变，不改全局 `ReadingError::user_message()`。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` 已在 Store 边界映射唯一约束/不存在原因到安全中文，导入适配器非法 JSON 固定中文，Feature 按加载/保存/导入映射安全文案、技术细节只进日志，Binder 在重置/搜索/筛选/选择/开闭关导入/重新校验统一清错。主机 A `a_source_error_messages` 2/0；主机 B 真实 UI 复核空名称/重复 URL 仅中文且无 SQL 细节、DB 原值不变、重置/筛选/搜索/切换/重开导入/重新校验后旧错不重现、非法 JSON 固定中文（`remote-b.md` 截图 02～04、10～17）。

## GAP-007（D/体验，P2，已修复关闭）：720×520 窄屏 toast 覆盖详情模态底部「重置/保存修改」并吞掉首次点击（host-b F3）

- **现象**：窄屏详情模态底部操作按钮 y≈466，toast 固定 `height-54px` 覆盖按钮；点「重置」后立即点「保存修改」只触发 toast 关闭，需再点一次才保存。
- **证据**：`remote-vs03-b.md §5 F3`、截图 `44_narrow_reset_toast.png`、`45_narrow_after_save.png`；`apps/reader-desktop/ui/pages/SourcePage.slint:238-241`。
- **建议**：模态打开时按安全区避让底部「重置/保存修改」操作行，并恢复整合原型 `.toast{pointer-events:none}` 的非拦截语义；补窄屏交互回归测试；已随 GAP-007 修复关闭。

**规划（2026-12-27，历史）**：只改 `SourcePage.slint` 的 toast 几何与命中区，保留原视觉 token/4s Timer；详细公式、约束与主机 B 验收步骤见 `XY-PLAN-018 §3.3`、`§5.4`。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` 在 `SourcePage.slint` 按模态/宽屏右栏操作行避让并移除 toast `TouchArea`（对齐整合原型 `pointer-events:none`），保留 4s Timer 与既有 token；`SourcePage.slint=276`、`app.slint=741` 未动。主机 B 真实 UI 复核 720×520 toast 位于操作行上方（约 y=410–443）、显示期间单击一次「保存修改」即成功、4s 自动消失、宽屏不遮挡（`remote-b.md` 截图 06、18～20、25）。

## VS-03 观察项（host-b 实测后更新）

- **OBS-003（已确认，非阻断，文案/可访问性）**：`SourcePage.slint` 返回图标 `description` 写「返回发现」，实际从书架/账户菜单进入返回书架（`03`→`04`）；导入弹窗占位提到「或输入书源文件 / 网络地址」，底部明确「文件/网络导入暂未接入」。建议阶段 3/5 文案清理同步，不判 D。
- **状态（2026-12-28，第一批修复）**：`SourcePage.slint` 返回图标 `description` 已改为「返回」；待真实 UI/静态门禁复核。
- **OBS-004（host-b 更正）**：①静态担心的“保存失败清空表单”**真实 UI 未复现**，校验/唯一键失败后输入均保留，撤销该观察；②未保存编辑时打开导入无「放弃修改？」确认，导入成功未保存文本被直接丢弃（DB 无脏写，`32b`/`33`）**已确认**，建议与 GAP-005 一并决定是否复用「放弃修改？」确认，不判 D。
- **状态（2026-12-28，第一批修复）**：`SourceNavAction::OpenImport` 复用 `PendingConfirm::DiscardSource`；有未保存书源编辑时打开导入先弹「放弃修改？」，取消不打开、确认才打开导入弹窗；代码改动已落盘，待真实 UI 复核。
- 非阻断小观察：分组保存后展示按数据库/字符排序；移除分组后 `book_source_groups` 保留无成员旧分组（列表/详情不可见）；可在阶段 3/5 评估清理，不影响功能。

## host-b 复核补充（2026-12-27）

- host-b 在 Xvfb+openbox 真实桌面壳中完成 VS-01/VS-02 交互与持久化复核（41 张截图）：VS-01 全流程通过；VS-02 设置即时重排与重启保持通过，对齐/页边距/自动翻页确认不写 DB 且有界面说明。
- **GAP-001**：host-b 未自然触发设置重排失败，按要求未注入失败；阶段 0 保留 P2 登记。后续用户已确认修复，`XY-IMPL-058` 实施并由 host-b 复核通过（自动化覆盖失败回滚，真实 UI 正常路径无回归），已合入 `main 6c6eac7`。
- **OBS-001（非缺陷/口径观察）**：顶栏返回箭头与返回键共用 `reader_back`；chrome 可见时单击先收起 chrome（箭头随之隐藏），之后需要 Esc/返回键再按一次回书架。符合 `XY-ARCH-008` §返回语义第 5 条「阅读页先关工具栏，再按再按一次返回书架规则处理」；`apps/reader-desktop/src/bindings/reader.rs:1353-1385`。若希望桌面端箭头单击直接回书架，属产品交互口径调整，需另行确认，本轮不改。
- **OBS-002（已登记边界，非缺陷）**：滚动模式滚轮/拖动按 400ms 节流保存，最后停住后若不再触发滚动/拖动结束/滚动条释放/切章/退出，最后一次偏移可能未立即落盘；退出阅读前会立即保存。符合 `XY-IMPL-053` 进度章节「滚轮/拖动按 400ms 节流保存，滚动条释放、翻屏/切章前、退出阅读前立即保存」；host-b 重启前最后滚动已落盘（offset 981）。可列为后续 trailing save 体验优化，不作为本轮缺口。
- **B3/B4 受限**：host-b 无 Android NDK 与 `aarch64-linux-android` 目标，B3 11 crate check 未执行；无 `corpus/private/unique.json`，fixture 200 源未执行（`--check` exit 2）。均已如实登记，不冒充通过。

## VS-04 阶段 2 初检与主机 B 复核（2026-12-27，基线 `main 797b3e8`）

- 详表：`06_vs04_audit.md`；主机 A 证据 `host-a/vs04_*`，主机 B 报告 `remote-vs04-b.md` + `remote-vs04-b-*` 日志/37 张截图/DB 快照；主链路与真实源 Host 测试通过，临时探测测试证实 GAP-008/010/012 基线行为（测试运行后已删除，不入库）。
- 复核结论：主链路（搜索 → 详情 → 加入书架 → 更新目录 → 开始阅读/书架分组与搜索 → 重启保持）静态、轻量测试与真实 UI 均可用；**GAP-008（P1）与 GAP-009～012（P2）经主机 B 真实 UI 全部确认**，无新增 D 级缺口；初检时暂不判 A；后续 2026-12-27 已按 `XY-PLAN-019`/`XY-PLAN-020` 修复关闭 GAP-008～011 + OBS-008 + N1～N3，**VS-04 判定为 A**（GAP-012 移交 VS-16，见顶部最终状态同步与 `XY-IMPL-060`）。

## GAP-008（D，P1，已修复关闭·主机 B 首轮复核通过；`XY-IMPL-060`）：加入书架分组名校验失败发生在书籍/目录写入之后，返回失败但书架已新增

**关联切片/UI**：VS-04 找书加书架；`BookDetailPage` 分组输入框 + 「加入书架」按钮（`bindings/book_detail.rs on_add_to_shelf`）。

**文档声明**：
- `XY-IMPL-004` 验收：加入书架由 `AddBookToShelf` 单一 UseCase 组合写入书籍与初始章节、可选分组，失败不产生脏数据（保存后重启保持）。
- `XY-ARCH-005 v1.2 §7.B`：加入书架由单一 UseCase 组合写入；失败应保持书架权威数据一致。
- `XY-DESIGN-004 v1.2` / 原型：详情加入书架失败应明确提示且不伪装成功。

**实际链路（当前基线）**：
1. `AddBookToShelf::execute_with_group`（`crates/xy-reader-app/src/library/usecases/add_book_to_shelf.rs:43-96`）先查重/组装 `Book`，随后 `self.books.replace_book_with_chapters(&book, &chapters, None, &[], None, now_ms)`（单事务写 `books` + `chapters`）；**之后**才调用 `groups.ensure_group(group_name, now_ms)` 与 `groups.assign_book(...)`。
2. `ensure_book_group`（`crates/xy-reader-store/src/database/stores/book_group_store.rs:97-98`）先 `validate_group_name`：拒绝空名、超 12 字（`MAX_BOOK_GROUP_NAME_CHARS=12`）与保留名「全部」「默认」（`crates/xy-reader-model/src/library/group_name.rs`）。
3. 用户输入「全部」或 13 字分组名点击加入书架：书+目录已落库，`ensure_group` 返回 `Err(InvalidInput(...))`；`BookDetailFeature::add_to_shelf_in_group`（`features/book_detail/mod.rs:125-139`）把行动作置 `Error(error.user_message())`，Binder `detail_book_id` 仅在 `Added` 时设置（`bindings/book_detail.rs:258-264`），因此 `detail_added=false`、`detail_book_id=None`；页面提示「操作失败：invalid input: …」（英文前缀见 GAP-011），点「更新目录」「开始阅读」仍提示「请先加入书架」，同时 `refresh_shelf_view` 已让书架出现该书。
4. 主机 A 临时探测实测：`add_invalid_group_action=Error("invalid input: 「全部」「默认」为内置分组名，不能使用")`；`shelf_after_failed_add=Ready([BookSummary{name:"苍穹剑录", total_chapter_count:4}])`；`chapters_after_failed_add=4`（`host-a/vs04_probe.txt`）。

**主机 B 真实 UI 确认（2026-12-27）**：输入「全部」提示 `操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用`（截图 09），DB `books` 已新增《苍穹剑录》、`chapters` 4 条、`book_groups`/`book_group_members` 为空（`remote-vs04-b-db-after-invalid-group.txt`），切回书架已出现该书（截图 10）；再输 13 字分组名提示 `操作失败：invalid input: 分组名称不能超过 12 个字`（11，不建组，书因前次已存在）；再输合法分组「玄幻」提示「书籍已在书架，已刷新目录 · 已写入 4 章」，新建组并关联、更新目录/开始阅读/重启保持通过（12～16、36）。**影响**：普通用户误输保留名/超长分组名即可复现；失败操作已写权威书架（半写入），页面状态与真实书架不一致，违反失败原子性要求；无数据丢失、重复加入会幂等，但用户会误判加入失败并可能重复操作。

**建议修复方向**：
- 方案 A（优先，保持单一用例边界）：在 `AddBookToShelf::execute_with_group` 写任何数据前先 `validate_book_group_name`（或提前 `ensure_group` 读取/创建；若不希望失败创建空组，则先仅校验名称，写书+目录成功后 `ensure_group`/`assign_book` 仍在同一用例内收口）；如要彻底事务性，可扩展仓储组合写或失败补偿，确保分组写入失败不留下无分组新书且返回 `Added`；
- 方案 B：将分组名错误在 Binder/Feature 预校验为一致中文提示并确保写前失败（本质同 A）。
- 必须补测试：非法分组名（「全部」「默认」、13 字）返回错误且 `books`/`chapters`/`book_group_members` 均无新增；合法分组仍成功且可筛选；已存在书重新加入失败不破坏原记录/目录/进度。修复时必须遵守 `XY-ARCH-005/007/008/009`、`XY-SPEC-003`、`XY-DESIGN-004/006` 与最新整合原型。

## GAP-009（D/UI，P2，已修复关闭·主机 B 首轮复核通过；`XY-IMPL-060`）：详情加载成功后仍残留「正在加载详情…」消息条

**关联切片/UI**：VS-04 搜索/发现 → 书籍详情；`BookDetailPage` 底部 `message` 消息条（`apps/reader-desktop/ui/pages/BookDetailPage.slint:196-210`）。

**实际链路**：
1. `load_detail_key`（`bindings/book_detail.rs:36`）在发起后台详情加载前写 `window.set_detail_message("正在加载详情…")`。
2. 成功回调调用 `apply_detail_state`（`bindings/book_detail.rs:90-129`）：`BookDetailState::Ready` 分支只写 `detail_title/subtitle/intro/chapters`，**未清空 `detail_message`**；全仓 `set_detail_message` 写入仅清空视图/加载中/错误/动作成功/读失败等（grep 确认），加载成功无清空。
3. 因此在线详情成功加载后页面内容已显示，但底部消息条持续显示「正在加载详情…」，直到下一次动作（加入/更新/读失败/切换详情）才被覆盖；`load_detail_for_book`（书架/首页进入）不受影响（清空视图后直接投影 Ready）。

**主机 B 真实 UI 确认（2026-12-27）**：宽屏右栏详情成功显示书名/简介/目录后仍显示「正在加载详情…」（截图 07）；窄屏 720×520 详情路由同样出现（33），后续点更新目录才被「目录已更新」覆盖。**影响**：普通找书详情成功路径必现的误导状态（非数据错误）。建议成功分支清空 `detail_message`（加载失败仍保留错误文案+重试态），并确认重试/加入书架后的消息生命周期。

## GAP-010（D/E，P2，已修复关闭·主机 B 首轮复核通过；`XY-IMPL-060`）：搜索页空关键词未校验——夹具返回全部 3 本示例书，真实源走搜索失败；发现页空搜索静默

**关联切片/UI**：VS-04 搜索页（`SearchPage` 搜索按钮/回车）、VS-16 发现页搜索框（`DiscoverSearchBox` 回车）。

**实际链路**：
1. `SearchPage.slint:61/64` `run-search()` → `bindings/search.rs:173-179 on_run_search` 直接 `execute_search(&query)`，无 trim/空值校验；`BookSearchFeature::prepare_search`（`features/search/mod.rs:47-53`）也不校验。
2. 库内无真实源时 `CompositeBookDiscovery` 走 `FixtureBookDiscovery::search_books`（`crates/xy-reader-store/src/search/discovery_fixture.rs:102-104`）：`keyword.is_empty()` 直接返回全部 3 本示例书（主机 A 实测 `empty_query_ready_count=3`）。
3. 库内有真实源时 `xy-reader-source/src/pipeline/search.rs:149-151` 对空关键词返回 `SourceFailure(rule_failure(... "搜索词为空"))`；因 `SourceFailure::user_message()` 对 `Rule` 类失败统一显示「书源规则未匹配」，真实 UI 显示「全部源失败：VS04在线测试源：书源规则未匹配」（不是「搜索词为空」底层原因，也不是输入校验提示）。
4. 发现页 `ExploreFeature::open_search`（`features/explore/feature.rs:263-270`）对空/空白 `None` 静默返回，`open_search_from_discover` 直接 `return`，界面无任何反馈。

**主机 B 真实 UI 确认（2026-12-27）**：发现页搜索框空回车无反应/无提示/不跳转（截图 04）；搜索页空词夹具路径返回全部 3 条示例书并提示「找到 3 条结果」（06）；启用 `.test` 在线源后空词返回错误条「全部源失败：VS04在线测试源：书源规则未匹配」（26），同源非空词 `测试` 返回「网络连接失败」（25）。补充：真实源错误横幅同时显示空结果占位「换个关键词再试试」+ 示例源说明，见 OBS-008。**影响**：空搜索产生误导性结果/错误摘要；建议在 Binder/Feature 层统一 trim 并提示「请输入搜索关键词」，不发起搜索，并同步处理空结果占位与错误横幅并存；发现页同步给空搜索提示（或在 UI 层做输入约束），并补夹具/真实源一致测试。

## GAP-011（D/E，P2，已修复关闭·主机 B 首轮复核通过；`XY-IMPL-060`）：搜索/详情/发现错误文案直出 `ReadingError` 英文前缀或内部细节

**关联切片/UI**：VS-04 搜索失败/详情失败与动作失败；发现页错误横幅。

**实际链路**：
1. `BookSearchFeature::apply_search_result`（`features/search/mod.rs:77-79`）`Err(error) => Error(format!("搜索失败：{}", error.user_message()))`；`BookDetailFeature::apply_load_result`/`add_to_shelf_in_group`/`apply_update_catalog_result`（`features/book_detail/mod.rs:99/137/157`）直接存 `error.user_message()`；`bindings/book_detail.rs:125/153` 再加「加载详情失败：」「操作失败：」。
2. `ReadingError::user_message()`（`crates/xy-reader-model/src/error.rs`）仅 `SourceFailed` 返回中文 `SourceFailure::user_message()`，其余变体返回 `Display` 的英文前缀：`invalid input: `、`book not found: `、`storage error: `、`content source error: `、`chapter content unavailable: ` 等；`Storage` 变体可能带 SQLite 错误文本。
3. 实测日志：`add_invalid_group_action=Error("invalid input: 「全部」「默认」为内置分组名，不能使用")`；发现坏源 `state.error=Some("chapter content unavailable: 发现源适配器尚未接入")`（`host-a/vs04_probe.txt`）；若源被禁用后点旧详情 `find_source_by_id` 失败显示 `加载详情失败：book not found: 书源不存在：…`；若目录为空 `操作失败：invalid input: 目录为空，已保留现有目录`。
4. 书架 Binder 已实现 `clean_error_text`（`bindings/bookshelf.rs:12-28`）剥前缀，GAP-006 确立了口径：动作级安全中文、技术细节仅日志、不暴露 SQL；搜索/详情/发现未复用。

**主机 B 真实 UI 确认（2026-12-27）**：非法分组显示 `操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用` / `操作失败：invalid input: 分组名称不能超过 12 个字`（09/11）；发现坏源显示 `加载分类失败：chapter content unavailable: 发现源适配器尚未接入`（21）；真实源 `SourceFailed` 路径为中文「全部源失败：VS04在线测试源：网络连接失败」（25），无英文前缀/底层响应内容；禁用源详情与空目录更新离线 UI 未能自然触发，静态核对与 host-a 探针一致（`book not found:`、`invalid input: 目录为空…`、`storage error:`）。**建议修复方向**：在 Feature/Binder 统一动作级安全中文映射（搜索/详情/更新目录/加入书架/发现各动作固定中文 + 可保留的中文原因），保留 `SourceFailure::user_message()`；英文前缀与 `Storage` 细节只写 stderr/日志；新增错误文案测试（含非法分组、空目录、禁用源详情、存储错误注入/模拟），并确保不修改全局 `ReadingError::user_message()`（避免破坏既有测试口径）。

## GAP-012（D，P2，已由主机 B 真实 UI 确认；**2026-12-27 用户确认移交 VS-16；2026-12-28 VS-16 主机 A 初检确认仍未修复**）：发现页切换源后旧错误未清除

**关联切片/UI**：VS-16 发现页（`DiscoverPage`/`DiscoverPanels` 顶部 `entries-error` 横幅）；VS-04 通过发现页找书入口触发。

**实际链路**：
1. `ExploreFeature::load_categories_for`（`features/explore/feature.rs:354-390`）失败写 `self.state.error = Some(error.user_message())`；成功分支（363-375）不清理 `state.error`；`select_source`（104-123）切换源也不清理。
2. Binder `apply_models_to_ui`（`bindings/explore.rs:105-106`）把共享 `snapshot.error` 投影为 `entries_error`；`category_message` 也取同一 `snapshot.error`。因此先选坏源（如非夹具 URL）报「发现源适配器尚未接入」，再切到正常夹具源（分类已 Ready）时顶部横幅仍显示坏源的旧错误，直到 `load()`/`refresh_source` 成功/书单加载成功才清。
3. 主机 A 实测：`explore_after_bad_error=Some("chapter content unavailable: 发现源适配器尚未接入")`；切正常源后 `explore_after_good_selected_error` 相同，且 `good_categories_status=Some(Ready)`（`host-a/vs04_probe.txt`）。

**主机 B 真实 UI 确认（2026-12-27）**：坏源右栏 `加载分类失败：chapter content unavailable: 发现源适配器尚未接入` + 左栏错误横幅（截图 21）→ 切到正常源 `星阅示例源` 分类 Ready 列出「热门推荐/最新上架/完结精选」，左栏顶部旧错误横幅仍残留（22）→ 点选「热门推荐」加载 3 本书单成功后才清除（23）；窄屏 720×520 为源卡片内「加载分类失败，请重试」通用文案、未见顶部横幅残留（30/35）。**建议修复方向**：错误按源归属（`categories_error_by_source`/当前操作上下文）或在 `select_source` 切源、`load_categories_for` 成功时清理当前错误；Binder 只投影当前源/当前操作错误，并避免旧错误通过 `entries_error` 重现（同类 GAP-006 规范），统一宽窄屏表现；补“坏源→好源”切换回归测试。若按切片归属，建议放入 VS-16 排查/修复批次；VS-04 可仅保留观察引用。

- **VS-16 主机 A 复核（2026-12-28，探针 `host-a/vs16_probe.txt`）**：在当前基线 `task/vs15-audit-a @ bbd1ded` 复现——坏源 `explore_url=""` 选中失败 `error=Some("该源未配置发现入口")`，切正常夹具源后 `categories_status=Some(Ready)` 但 `error` 仍为 `Some("该源未配置发现入口")`、`stale=true`；同时 `load_categories_for` 成功不清理 `error/stale`，共享单值还导致刷新源成功清掉其它源错误。修复方向补充：按源/分类作用域保存错误与 stale，至少当前作用域成功时清理旧错并复位 stale，Binder 只投影当前作用域；并入 VS-16 修复批次（含 GAP-057～062 统一状态清理回归）。

## 已登记为 C 级（不判缺口，阶段 3 继续核对是否有诚实说明）

- 阅读设置中的**对齐方式、页边距、自动翻页**仅为本地预览：`XY-PLAN-016 Phase 6A`/`XY-IMPL-050` 已登记，界面底部有说明（对齐/页边距不改实际排版；自动翻页未接真实翻页）。后续观察项：对齐/页边距点击时是否也需要即时 toast（当前仅静态说明，不单独列 D）。
- Phase 6B 阅读浮层边界：搜索仅当前章原文、缓存仅只读汇总+当前章状态、日志仅会话内不落库；按 `XY-ARCH-008`/`XY-IMPL-051` 已登记能力边界。
- 滚动模式：旧 `XY-IMPL-050` 的 toast 口径是历史；`XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已实现并接入，不按旧记录判缺失。
- VS-04/找书加书架已登记 C 边界：真实在线发现源未接入（`XY-IMPL-021` 仅 `FixtureExploreSource`，界面如实报「发现源适配器尚未接入」）；无真实源时走夹具演示（`XY-PLAN-008 §5.5`/`composite_discovery.rs` 注释，SearchPage 明示示例源）；封面仅占位/简介纯文本（`XY-IMPL-004 §5`）；分组重命名/删除/拖拽归 VS-17。

## VS-04 观察项（主机 A 初检）

- **OBS-005（E-P2，与 GAP-004 同批暂停）**：`XY-IMPL-004` 仍使用旧 `apps/reader-slice`、旧 `xy-reader-{core,data,feature,host}` 路径与旧测试命令；按用户 2026-12-27 三项暂停决定不纳入当前范围，待 GAP-004 恢复时统一加旧→新映射注记。
- **状态（2026-12-28，第一批修复）**：已随 GAP-004 在 `XY-IMPL-004` 顶部加旧路径/旧 crate/旧测试命令映射注记。
- **OBS-006（非阻断，卫生项）**：`ExploreUi.search-back-label` 仍在 `bindings/mod.rs` 投影、`explore_ui.slint` 声明，但当前 `SearchPage.slint` 仅用返回图标未消费；无用户可见断链，清理归阶段 3 UI 卫生。
- **OBS-007（非阻断，低风险）**：窄屏（`layout_class<2`）`close_detail` 分支（`bindings/book_detail.rs:195-203`）关闭详情时未递增 `detail_load`/`detail_catalog` 代次也未清 `detail_key`；未完成的详情/目录任务完成后可能写入隐藏投影并触发 `refresh_shelf_view`，当前不跨书污染；建议后续修复时统一递增代次并清理。
- **OBS-008（已修复关闭·主机 B 两轮复核通过，随 GAP-010/011 + N1 修复范围）**：主机 B 首轮真实 UI 发现真实源全失败时，搜索页在错误横幅同时显示空结果占位「换个关键词再试试」+ 说明「搜索需要已启用的在线书源；当前示例书源仅用于本地阅读验证。」（旧截图 26），与实际失败态略矛盾；`XY-PLAN-019` 增加搜索状态投影、错误态隐藏空结果 `PaperPanel` 与示例源说明，`XY-PLAN-020` N1 补错误态透明弹性占位；主机 B 二轮真实 UI 截图 12/17/54/56 确认错误态不再并存空占位，正常空结果（26）保留占位。

## VS-04 复核新增问题 N1～N3（2026-12-27，主机 B 复核发现；主机 A 修复，主机 B 二轮复核关闭）

> 状态同步：`XY-PLAN-019` 的 GAP-008～011 + OBS-008 与 `XY-PLAN-020` 的 N1～N3 均已完成并经主机 B 复核通过，已合入 `main`；`XY-IMPL-060` 记录最终结果，**VS-04 判定为 A**。以下保留问题事实/根因/修复设计，状态均为**已修复关闭**。

- **N1（P2，搜索错误态 UI 布局回归，已修复关闭，修复方案 `XY-PLAN-020 §2.1`）**：主机 B 首轮在 `SearchPage` 真实源全失败错误态（宽 1280×800 截图 28、窄 720×520 截图 38）发现，GAP-010/OBS-008 隐藏空结果 `PaperPanel` 后 `VerticalLayout` 失去 `vertical-stretch` 子项，错误横幅与「重试」被推到底部（宽屏 y≈635、窄屏 y≈483）；错误文案与隐藏空占位本身正确。修复：`SearchPage.slint` 在 `results.length == 0 && state == "error"` 时增加透明 `vertical-stretch: 1` 占位，恢复横幅紧跟搜索说明、保持空占位与示例源说明隐藏；不改 Binder/Feature/视觉 token。主机 B 二轮真实 UI：宽屏 56/12/17、窄屏 54 横幅均在搜索说明下方，26 正常空结果回归通过。
- **N3（P3，空白关键词输入框未清空，已修复关闭，修复方案 `XY-PLAN-020 §2.2`）**：主机 B 首轮实测搜索页输入纯空格回车行为正确（提示「请输入搜索关键词」、不搜索，截图 25），但输入框仍保留空格；根因 `bindings/search.rs` 空词分支未调用 `set_search_query("")`，不符合 `XY-PLAN-019 §3.3`「空词时归一化为空串/提示」。修复：空词分支补 `window.set_search_query("".into())` 与注释，其余清代次/清详情/清结果/提示/`prompt` 状态顺序不变；主机 B 二轮真实 UI 20/27/55 确认输入框清空、旧结果/详情/错误横幅清理，21/22 确认非空关键词 trim 写回后正常检索。
- **N2（P3，宽屏发现页空源态提示后分组 chips 下坠，已修复关闭，修复方案 `XY-PLAN-020 §2.3`）**：主机 B 首轮在宽屏 1280×800 发现页空源态（`entries-status="empty"`、`entries.length == 0`）空回车显示 `discover-search-error` 提示后，分组 chips 被推到中部（截图 03，提示与 chips 约 150px 空白），无提示空态正常（截图 02），有书源提示态正常（截图 40），窄屏有源态正常（截图 32）；不影响功能。根因：`DiscoverPanels.slint` 的 `DiscoverSourcesPanel` 空源态无 `vertical-stretch` 子项，新增提示 Text 后 `FlexboxLayout` 参与剩余高度分配。修复：提示 Text 与分组 `FlexboxLayout` 显式 `vertical-stretch: 0`，空源态增加透明弹性占位；不改提示文案/token/Binder/不碰 GAP-012。主机 B 二轮真实 UI 03/02/05/10/11 确认宽屏空源提示后 chips 紧跟提示、无提示/有源/窄屏均不回退。
- 证据：`docs/test/evidence/vs04-gap-fix-20261227/remote-b.md`（首轮 37 张截图）、`remote-b-n1n3n2.md`（二轮 22 张截图）、`host-a/host-a-validation.md`（含 §5）与 `docs/engineering/XY-IMPL-060_VS04找书加书架缺口GAP-008至011修复实施记录_v1.0.md`。

## VS-05 新增缺口与观察项（主机 A 初检，2026-12-27）

### GAP-013（D，P1，主机 A 探针确认；待 host-b 真实 UI 复核）：文章内容舞台「标记已读」无效且虚假成功；单页文章无法通过 UI 转为已读

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：已实现 `mark_article_read_now` 保留当前 offset 显式写已读、失败不改状态/不报成功，Binder 标记已读改走该方法；待真实 UI 单页文章复核。

- **关联切片/UI**：VS-05 订阅阅读 → `SubscriptionStagePage` 文章态「标记已读」/「下一页」；`bindings/subscription.rs on_sub_reader_mark_read`、`crates/xy-reader-app/src/features/subscription/feature.rs`。
- **现象与证据**：
  - 主机 A 临时探针（源码已删）打开未读文章，调用手动标记已读对应 Feature 路径：`save_ok=true`、`is_read_after=false`、`progress_after=0`；Binder 在 `ArticleReady` 分支无论如何都设置消息条「已标记已读」。
  - 单页文章 `page_count=1` 时 `next_article_page` 返回 `false`，无法通过翻到末页触发自动已读；再调用手动保存同样 `is_read_after=false`（`host-a/vs05_probe.txt`）。
- **根因**：`on_sub_reader_mark_read` 仅调用 `SubscriptionFeature::save_article_progress_now(now)`，后者使用当前 `view.article.is_read`（未读为 false）构造保存命令，**从不把 `is_read` 置为 true，也不更新 `reader_state.article.is_read`**；文章末页自动已读仅在 `next_article_page` 内做，单页文章无下一页可点。
- **修复方向（未实施）**：在 `SubscriptionFeature` 增加显式文章「标记已读」方法（保留当前 offset、以 `is_read=true` 保存，成功同步更新阅读态 `article.is_read` 与数据库；失败返回错误且不改状态/不提示成功）；`bindings/subscription.rs` 文章分支改为调用该方法；保存/翻页/标记已读消息分别反映真实结果；补多页未读手动标记已读、单页未读手动标记已读、已读不回退及 Binder 投影测试。不得只改 UI 文案，也不改全局 `ReadingError::user_message()`。

### GAP-014（D/E，P2，主机 A 探针 + Phase 4 既有截图确认；待 host-b 真实 UI 复核）：订阅错误文案直出英文前缀/内部细节，失败原因持久化技术串

- **关联切片/UI**：VS-05 添加源空 URL、刷新失败、源/资源/文章不存在或存储失败；`SubscriptionFeature` 各方法、`RefreshSubscription`、`bindings/subscription.rs` 消息拼接、`shared/error_text.rs`。
- **现象与证据**：
  - 探针：空 URL 添加返回 `invalid input: 订阅地址不能为空`；`fixture://feed/fail.xml` 刷新失败返回并持久化 `chapter content unavailable: 模拟订阅抓取失败: fixture://feed/fail.xml`（`refresh_failure_error == refresh_failure_stored_error`）。
  - 既有真实 UI 截图 `docs/test/evidence/ui-redesign-20261226/phase4-subscription/refresh-failed-1280x800.png` 已显示 `chapter content unavailable: ... fixture://subscription-demo/fail`；Binder 再拼「刷新失败（已保留上次条目）：」/「添加失败：」/「打开内容失败：」/「加载资源失败：」。
  - 静态同类路径：`SubscriptionFeature::{add_source,apply_refresh_source_result,load_sources,load_articles,open_article}` 存 `error.user_message()`；`RefreshSubscription::execute` 把 `error.user_message()` 写入 `last_update_error`；`storage error:` 可能带 SQLite 细节。
- **修复方向（未实施）**：复用 `crates/xy-reader-app/src/shared/error_text.rs::safe_error_text`（GAP-011 已落地口径）在 Feature/Binder 做动作级安全中文映射：空输入保留中文原因「订阅地址不能为空」→「添加失败：订阅地址不能为空」；解析/抓取失败落到动作级「刷新失败，已保留上次条目，请稍后重试」/「添加失败，请稍后重试」等；含 `://`、英文前缀或疑似存储细节统一回落安全文案，原错误仅写日志。`RefreshSubscription` 写 `last_update_error` 前同步映射安全中文（可保留短中文原因，不含 URL/英文前缀/SQL）。补空 URL、失败刷新旧条目保留与持久化文案、源/文章不存在、存储失败模拟等测试。不要修改全局 `ReadingError::user_message()` 投影（避免破坏既有测试口径）。

### GAP-015（D/UI，P2，主机 A 静态发现，待 host-b 真实 UI 确认）：添加订阅成功后弹窗不关闭、不选中新源、不重置筛选，偏离最新整合原型

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：已实现 `subscription_add.rs` 成功关闭弹窗、清空输入、筛选归 0、按 URL 选真实 source_id 并按宽/窄屏加载条目/给成功提示；待真实 UI 复核。

- **关联切片/UI**：`SubscriptionAddDialog.slint`、`SubscriptionWorkspace.slint`、`bindings/subscription.rs on_add_subscription`、`project_subscription_sources`、最新整合原型 `submitAddSubscription()`。
- **现象与根因**：原型添加成功流程为 `closeModal()`、`state.subFilter='全部'`、选中新源、toast；当前 `on_add_subscription` 成功分支仅清空 URL/名称/分组、重新加载源列表、写入 `sub_message`（「订阅源已添加/已更新」），**未置 `sub-add-open=false`、未选中新源、未将 `sub_source_filter` 复位为 0**。因此：弹窗停留需再点取消；当前若停留在「失败」筛选，新添加的正常源不会出现在列表（需手动切「全部」）；成功提示与弹窗错误复用 `sub_message`，关闭后主页面仍可能残留提示条。
- **修复方向（未实施）**：添加成功且重新加载源列表后，按规范化订阅 URL（`draft.source_url.trim()` 在 `sources_state`/仓储返回的稳定 `source_id` 查找，不依赖列表显示下标）设置当前选中源、按宽/窄屏规则加载其条目；将 `sub_source_filter` 置 0（全部）；关闭弹窗（`sub-add-open=false`）；主页面成功提示按原型显示（toast 或 `sub_message` 一次性提示，后续切源/打开页面时清理）；失败（校验/存储）保持弹窗打开并保留输入，不写成功提示。补 Binder 成功/失败分支与筛选=失败时添加回归测试；不改 schema/依赖，沿用纸墨 token 与原型结构。

### VS-05 观察项

- **OBS-009（E-P3，文案）**：`SubscriptionAddDialog.slint` 名称占位「留空则使用站点标题」与实现不符（空名实际回落订阅 URL）；底部「支持 RSS / Atom / 媒体页」与 `RealFeedFetch` 能力不符（仅 http(s) 的 RSS 2.0/Atom 1.0/RDF；任意媒体 HTML 页解析失败；OPML 仅库内解析/生成无 UI）。建议改为「留空则使用订阅地址」「支持 RSS / Atom 订阅地址」，不单独判 D。
- **OBS-010（非阻断，键盘前进恢复边界）**：`shell/window.rs::navigate_forward` 对 `Route::SubscriptionResource | SubscriptionStage` 先调用 `invoke_open_subscriptions()`（会清空 `sub_active_article_id`），之后才读取 `sub_active_article_id` 尝试恢复，导致 Alt+Right 前进只回到订阅首页；正常逐级返回与重启恢复（`bindings/restore.rs` 用 `SavedNavigation::sub_article_id`）不受影响。后续可先捕获保存的 article_id 或复用恢复助手。
- **OBS-011（非阻断，UI/可访问性信息可见性）**：`SubscriptionSourceRow` 仅显示首字/名称/徽标，`SubscriptionSourceItem.state`（类型·启用·最近刷新成功/失败原因）只写入 `accessible-label`，屏幕不展示；刷新失败提示条只在操作后可见，切页/重启后用户仅见「失败」徽标，无法在界面查看 `last_update_error`。`XY-IMPL-005 §3.1` 旧描述与 `XY-IMPL-048 §4.1` 原型口径不一致，建议阶段 3/5 明确是否提供可见详情入口或修正历史描述，当前不判 D。
- **C 边界（不判 D）**：跨源未读总数/未读筛选禁用（显示「未读 —」）、媒体舞台占位（无真实播放/漫画图片渲染/图片加载）、源编辑/停用/删除/置顶、搜索源/条目、收藏/阅读记录、OPML 导入导出、规则订阅/登录、真实外网抓取（主机 A 仅本地回环）、Android NDK/fixture 200 源/托管 CI 受限。

## VS-05 主机 B 复核新增缺口（2026-12-28）

### GAP-072（D+UI，P2，主机 B 真实 UI 确认，原 N1）：订阅舞台消息条出现后底部操作按钮被推出视口

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：`StageActions` 移出滚动区固定在舞台底栏，消息条/内容滚动不再挤出视口；待 1280×800 与 720×520 真实 UI 复核。

- **关联切片/UI**：VS-05 订阅阅读 → `SubscriptionStagePage` 文章/音频/视频/漫画/图片舞台；消息条/父容器布局。
- **现象与复现（`remote-vs05-b.md §5`、`remote-vs05-b-screenshots/16,17,21,51`）**：任意舞台点击「标记已读」「保存进度」「下一页」等产生消息条后，舞台卡片被向下推挤，底部四个操作按钮（上一页/下一页/保存进度/标记已读）落到 1280×800 视口之外；720×520 同样出现（`51_narrow_image_stage_buttons_below_fold.png`）。用户需手动滚动/拖动才能再次点击。刷新/添加成功消息也会令顶部按钮下移约 46px。
- **根因初判**：消息条占用垂直布局高度，舞台父容器未为消息条预留空间，也未在消息出现后保持底部操作区可见/自动滚动。
- **修复方向（未实施）**：按最新整合原型与 `XY-DESIGN-006` 纸墨 token 调整 `SubscriptionStagePage` 布局：消息条不参与推挤底部操作区（固定/覆盖/预留高度/分区滚动等方案由实施前确认），保证 1280×800 与 720×520 操作按钮始终可见且不遮挡正文；不改 `app.slint` 行数棘轮（≤760），优先改页面局部/组件；补 Binder/UI 回归与宽窄屏真实 UI 截图。
- **验证约束**：不得以隐藏消息条或缩窄按钮触控区规避；错误/成功消息仍须完整可读；与 GAP-070/OBS-040 等消息条布局问题可同批评估。

### GAP-073（D+E，P2，主机 B 真实 UI 确认，原 N2）：已读文章「保存进度」可把阅读进度覆盖回 0

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：Store SQL 已读记录 `MAX(read_progress, 新值)`，Feature 本地状态同步不回退，新增 `article_mark_read_and_save_keep_read_progress_non_regressing` 覆盖未读/已读/手动标记场景；待真实 UI 复核。

- **关联切片/UI**：VS-05 订阅阅读 → 文章舞台「上一页/保存进度/末页自动已读」；`SubscriptionFeature::save_article_progress`、`SaveArticleProgress`、`xy-reader-store` 订阅进度写入 SQL。
- **现象与复现（`remote-vs05-b.md §3/§5`、截图 `59/60`、`remote-vs05-b-db-gap013-evidence.txt`）**：多页文章翻到末页自动已读后 DB 为 `is_read=1, read_progress=937`；点「上一页」回到偏移 0，再点「保存进度」后 `read_progress` 变为 0（`is_read` 保持 1），重启/重进舞台回到第 1 页而非已读末页。
- **根因初判**：`SaveArticleProgress` 直接写当前页字符偏移；SQL `is_read = CASE WHEN is_read = 1 THEN 1 ELSE ?3 END` 仅保护已读标志，未保护已读/更高阅读进度的不回退语义（文章自动已读与手动保存共用同一保存路径）。
- **修复方向（未实施）**：在 Feature/Store 层明确进度语义：对已读文章保存时保留最大/原已读进度（或在未明确回退操作前不回写更低 offset），并同步 `XY-IMPL-005`/相关 UI 说明口径；覆盖「自动已读到末页→上一页→保存→重启」「未读文章正常向前/向后保存」「手动标记已读后保存」测试；不改全局 `ReadingError::user_message()`。需与 GAP-013 的文章标记已读修复同批设计，避免两处进度语义分叉。
- **验证约束**：schema 仍 v11、不改依赖；真实 UI 验收需重启确认舞台页码/进度与 DB 一致。

## VS-06 新增缺口与观察项（主机 A 初检 + 主机 B 复核，2026-12-27/28）

### GAP-016（D/E，P2，主机 A 探针 + VS-18 既有截图确认 + 主机 B 真实 UI 确认）：维护页错误文案直出英文前缀、底层 OS 错误、缓存 key 与本地绝对路径

- **关联切片/UI**：VS-06 基础维护（叠加 VS-15 诊断导出、VS-18 缓存清理、VS-19 应用外观）→ `MaintenancePage.slint` 缓存错误行/状态条与外观错误行、`bindings/maintenance.rs`（`on_export_backup`/`on_export_diagnostics`/`apply_maintenance_snapshot`/`on_clear_cache`）与 `bindings/appearance.rs`、`crates/xy-reader-app/src/features/settings/{maintenance.rs,appearance.rs}`、`crates/xy-reader-app/src/shared/error_text.rs`。
- **主机 B 复核确认（2026-12-28）**：截图 10/17/18/19/20/32 与 DB 快照在真实 UI 复现清缓存失败、诊断目录冲突、恢复版本不兼容/损坏 JSON/未知列、外观损坏 JSON 原文案；拒绝场景原数据均保留（详见 `08_vs06_audit.md §8`、`remote-vs06-b.md`）。
- **现象与证据（探针 `host-a/vs06_probe.txt`，临时只读探针源码已删）**：
  - 备份恢复版本不兼容：`backup_message` 为 `invalid input: 备份格式版本不兼容: 99（当前支持 1）`；
  - 备份导出目标冲突：`Error::Display` 与 `user_message` 均为 `chapter content unavailable: Not a directory (os error 20)`，`snapshot.last_error` 同串；Binder `on_export_backup` 在 `apply_maintenance_snapshot` 后又执行 `set_maintenance_error(error.to_string())` 覆盖已投影错误；
  - 诊断导出目录被占用：`storage error: 创建诊断目录失败：File exists (os error 17)`，`snapshot.last_error` 同串；`on_export_diagnostics` 同样以 `error.to_string()` 覆盖；
  - 缓存清理失败：`clear_cache` 返回 `storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：remove /tmp/.tmpDJWOff/cache/cache-blobs/blocked failed: Is a directory (os error 21)`；Binder 再包「清理音频缓存失败：…」；既有 VS-18 真实截图 `docs/test/evidence/vs-18/13_clear_audio_failed_720.png` 已可见 `清理音频缓存失败：storage error: 清理缓存失败（删除缓存文件阶段，key=audio:blocked）：…`；
  - 静态同类：`MaintenanceFeature::{load,refresh_cache_overview,clear_cache,export_backup,request_restore,confirm_restore,export_diagnostics}` 用 `error.user_message()`/`{error}` 存 `last_error`/`cache_error`/`backup_message`/`diagnostics_message`；`DefaultCacheRepository::overview/clear` 错误串含 `storage error:`、`stage`、`key`、绝对路径与 OS 错误；`AppearanceFeature` 经 `clean_error_text` 仅剥英文前缀仍保留可能解析细节；Binder 另有多处直接拼 `{error}`（如 `已离开阅读页，但{error}`、`清理缓存失败：{error}`）。
- **根因**：未复用 GAP-011/014 已建立的 `shared::error_text::safe_error_text` 动作级安全中文口径；`ReadingError::user_message()` 对 `Storage`/`ContentUnavailable`/`InvalidInput` 仍返回带英文前缀的 Display；Binder 导出回调错误地用 `error.to_string()` 覆盖 Feature 的投影。
- **修复方向（未实施）**：在 `MaintenanceFeature`（以及 `AppearanceFeature` 的错误投影）按动作调用 `safe_error_text`（或等价动作级映射）：例如备份导出失败「导出备份失败，请检查本地存储后重试」、恢复失败「恢复备份失败，数据未改动」、诊断导出失败「导出诊断报告失败，请稍后重试」、缓存概览/清理失败「读取缓存概览失败/清理缓存失败，请稍后重试」、外观保存失败「保存外观设置失败，请稍后重试」；仅允许短中文业务原因（如「备份格式版本不兼容」）保留，过滤英文前缀、`key=`、`os error`、绝对路径与 SQL；内部 `Display` 只写日志。Binder 不再覆盖安全投影（或同样走映射）；「清理音频缓存失败」类前缀只保留中文原因。补失败注入文案断言：探针/测试覆盖不兼容版本、备份/诊断目录被占用、缓存 Blob 路径为目录、损坏设置；断言输出不含 `storage error:`/`invalid input:`/`chapter content unavailable:`/`os error`/`key=`/本地绝对路径；不改全局 `ReadingError::user_message()`，不改 schema/依赖。

### GAP-017（D/UI，P2，主机 A 探针确认 + 主机 B 真实 UI 确认）：关闭维护页后再次进入，备份区虚假显示「已取消恢复」，瞬态提示跨进页残留

- **关联切片/UI**：VS-06 基础维护 → `bindings/maintenance.rs on_close_maintenance`、`crates/xy-reader-app/src/features/settings/maintenance.rs`（`cancel_restore`/`load`/成功与取消提示）、`MaintenancePage.slint` 备份卡消息/诊断卡消息/缓存消息/功能入口提示。
- **主机 B 复核确认（2026-12-28）**：取消恢复后关闭重进（截图 15）与成功恢复后关闭重进（截图 25）均显示「已取消恢复」；上次成功提示不跨进页保留；进程重启后更干净（33）。
- **现象与证据**：
  - 探针：初始 `backup_message=None` → 调用 `cancel_restore()`（模拟关闭维护页）→ `load()`（模拟再次进入）→ `backup_message=Some("已取消恢复")`。
  - 静态：`on_close_maintenance` 每次关闭都调用 `maintenance_mut().cancel_restore()`；`cancel_restore()` 无论 `pending_restore` 是否存在都执行 `self.backup_message = Some("已取消恢复".into())`；`load()` 只刷新最近备份/概览，不清 `backup_message`；`toast` 无显示。成功导出/诊断/恢复/缓存清理/入口提示也未被 `load()` 清空，是否保留到下次进入需一并界定。
- **影响**：用户只是正常进出「设置与维护」页，未发起恢复操作，再次进入即在备份卡看到绿色强调色的「已取消恢复」；长期残留此前一次操作的成功提示，误导当前页面状态。
- **修复方向（未实施）**：`cancel_restore()` 仅在 `pending_restore.take().is_some()` 时写入取消提示（或新增静默丢弃方法给关闭页使用，不写消息）；进入/`load()` 时清理一次性的 `backup_message`/`cache_message`/`diagnostics_message`/`entry_notice`，保留 `last_error`/`cache_error` 真实错误与 `latest_backup` 摘要；恢复成功后的降级缓存清理警告仍应在当次可见，并在下次进入清理。补 Feature 生命周期测试（无 pending 关闭→重开不显示取消；有 pending 取消→显示取消；成功恢复提示下次进入不残留）与 Binder/UI 回归。

### GAP-080（D+UI，P2，主机 B 真实 UI 确认，原 N1）：维护页错误条位于滚动内容首行，底部操作失败看不到，且成功操作后旧错误残留

- **发现**：VS-06 基础维护（`XY-IMPL-007/016/023/024` 叠加；主机 B `task/vs06-audit-b @ c16ddf8`，N1；主机 B 初判 E/UX-P3，汇总按同类反馈槽/布局根因归 D+UI-P2）。
- **现象与证据**：`remote-vs06-b.md` N1；`MaintenancePage.slint` 中 `root.error` 位于 `ScrollView` 内容首行，非吸顶；用户在页面底部执行恢复/缓存清理等操作失败后错误条在当前视口外，必须手动滚到顶部才能看到；随后进行外观等成功操作，旧维护错误仍持续残留，与当前成功状态冲突；主机 B 实测窄屏/长页底部失败场景复现。
- **根因**：错误条位置依赖滚动内容首行而非固定可视区；`MaintenanceFeature.last_error` 仅在维护页自身成功路径清理，`AppearanceFeature` 保存成功不清理维护页错误槽（跨功能反馈槽残留，与 GAP-061/070 同类）。
- **文档约束**：遵循 `XY-PLAN-017` 只读边界（本轮不修，用户确认批次后另起修复任务）；修复时遵守 `XY-ARCH-005`（UI 仅消费投影、不在 Slint 伪造状态）、`XY-ARCH-007/008`（页面/反馈槽边界）、`XY-DESIGN-006` 纸墨 token 与最新整合原型维护页布局、`XY-SPEC-004` VS-06 验收、`XY-IMPL-007/023/024` 同步；`app.slint` 行数 ≤760、`ui_gate`/`engine_gate` 0/0、schema v11 不变，不改全局 `ReadingError::user_message()`。
- **修复方向（未实施，待确认批次）**：将错误条移出 `ScrollView` 内容流，放到标题/说明下方或固定吸顶反馈区（保留 8px/12px token，窄屏与 115% 不遮挡正文/不溢出）；确保底部任何操作失败后错误立即可见；成功操作（含外观保存成功）清理页面级过期错误/统一页面反馈槽，同时保留最新真实错误；补 Feature/Binder 投影测试与主机 B 1280×800/720×520 底部失败 + 成功清除真实 UI 复验，并同步实现记录。
- **范围/优先级**：非阻断但影响错误发现与状态可信度，建议与 GAP-017、VS-18 反馈槽缺口同批；修正后主机 B 复验通过再关闭。

### GAP-081（D+UI，P3，主机 B 真实 UI 确认，原 N2）：0 条缓存分类行仍显示可点击「清理」按钮

- **发现**：VS-06 基础维护 / VS-18 缓存区（`XY-IMPL-007/023`；主机 B `task/vs06-audit-b @ c16ddf8`，N2，主机 B 初判 E/UI-P3）。
- **现象与证据**：截图 09 实测「文章 | 0 条 | 0 B | 从未访问」行右侧「清理」按钮仍可点击（`MaintenancePage.slint` `CacheKindRow` 结构只含 `key/label/count_text/size_text/accessed_text/clearable`，`clearable` 仅区分 Others；Slint `PaperButton` 未绑定禁用态）。
- **根因**：`CacheKindRow` 投影缺少启用态/条目数，UI 仅以 kind 判断是否可清理，未按 `entry_count > 0` 禁用。
- **文档约束**：遵循 `XY-PLAN-017` 只读边界；修复遵守 `XY-ARCH-005`（禁用态来自投影）、`XY-DESIGN-006` 纸墨控件禁用态/最新整合原型维护页缓存区、`XY-SPEC-004` VS-06 验收、`XY-IMPL-023 §5` 同步；不新增页面/路由，schema v11，保持 Other「仅展示」。
- **修复方向（未实施，待确认批次）**：为 `CacheKindRow` 增加 `enabled` 或 `entry_count` 投影，绑定 `clearable && count > 0` 到 `PaperButton.enabled`；空行保持数据展示但按钮禁用/无 hover/不触发确认弹窗；补 UI model/Binder 投影单测与主机 B 真实 UI 对照；全量清空后所有分类按钮均禁用。
- **范围/优先级**：非阻断体验一致性，可与 GAP-080/082 维护页布局批次一起修。

### GAP-082（D+UI，P3，主机 B 真实 UI 确认，原 OBS-013 升级）：诊断卡固定 104px 导致「导出诊断」按钮压缩贴底

- **发现**：VS-06 基础维护 / VS-15 诊断（`XY-IMPL-007/016`；主机 B `task/vs06-audit-b @ c16ddf8` 确认原 OBS-013；按初检“确认压扁/再定级”升级）。
- **现象与证据**：截图 04/11/23/29 在 1280×800/960×700/720×520 均见诊断卡固定 104px（有成功消息 130px）下「导出诊断」按钮约 30px 高（低于 `PaperButton` preferred 38px）、下缘距卡底约 8–12px；暗色模式下卡片顶部随滚动贴顶属滚动视口；功能入口卡 264px 未见明显压缩；外观错误态卡片自动 +30px 无裁切。
- **根因**：`diagnostics-card` 固定高度未随 `PaperButton` preferred/min-height + `Theme.space-md/sm` 内容自适应；Slint 压缩子元素高度。
- **文档约束**：遵循 `XY-PLAN-017` 只读边界；修复遵守 `XY-DESIGN-006` 纸墨间距/按钮 token 与最新整合原型诊断区、`XY-SPEC-004` VS-06 验收、`XY-IMPL-016` 同步；不改变诊断导出协议/报告格式，schema v11。
- **修复方向（未实施，待确认批次）**：诊断卡改为内容自适应最小高度（或按带消息/无消息显式预留），保证按钮保持 38px preferred 且底部留 12px；同步核对恢复确认态/外观错误态/115%；主机 B 三视口复验后关闭。
- **范围/优先级**：非阻断视觉一致性，建议与 GAP-080 维护页布局批次同修。

### VS-06 观察项

- **OBS-012（E-P3，文案/路径口径，主机 B 2026-12-28 真实 UI 确认；待确认设计取舍）**：诊断导出成功消息直出本地绝对路径且跨关闭重进残留（截图 16/23 实测 `诊断报告已导出：/tmp/vs06-ui-data/cache/diagnostics/xingyue-diagnostic-1798415496178.txt`）；探针 `diagnostics_message=诊断报告已导出：/tmp/.tmpDJWOff/cache/diagnostics/xingyue-diagnostic-2000.txt`、`diagnostics_message_contains_abs_path=true`；UI 单行 `overflow: elide; text-overflow: ellipsis`，长路径易截断且暴露本地目录结构，与 `XY-IMPL-007 §3` 备份不向调用方暴露路径口径不一致。建议成功提示只显示文件名/「诊断报告已导出到诊断目录」，或提供打开目录入口；不单独判 D。
- **OBS-013（已升级 GAP-082；保留原始观察记录，不重复计数）**：`MaintenancePage.slint` 诊断卡固定 `height: 104px + (diagnostics_message != "" ? 26px : 0px)`；主机 B 2026-12-28 在 1280×800/960×700/720×520 真实 UI 确认「导出诊断」按钮约 30px（低于 `PaperButton` preferred 38px）、下缘距卡底约 8–12px；外观错误态自动 +30px 无裁切；功能入口卡 264px 未见明显压缩；按本项初检「确认压扁/再定级」条件，已升级为 **GAP-082（D+UI，P3）**，见下文。
- **OBS-014（性能/UX 边界，不判 D；主机 B 2026-12-28 确认）**：`MaintenanceFeature::load()` 每次进维护页同步调 `latest_backup` → `FileBackupArchive` 列出并逐份读取解析全部 `backup-*.json`；当前无备份删除/清理 UI，长期使用备份文件累积会拖慢进页与恢复确认，兼有磁盘增长（主机 B 实测两次追加导出后 `backups/` 累积 3 份 `.json`，截图 34）；属 `XY-IMPL-007 §6` 多份管理未落地延伸边界，按 `XY-IMPL-016 §1`/`XY-DESIGN-004 v1.2 §1.2` P2 不判 D，建议后续备份管理任务处理（保留最近 N 份/索引最新 manifest）。
- **C 边界（不判 D）**：完整书架导出/导入、WebDAV、日志中心（`XY-IMPL-016 §5` P2）；备份文件选择/删除/多份管理/导入文件选择 UI（`XY-IMPL-007 §6` P1）；`cache_entries`（Explore KV）不统计/不清理、无配额/LRU/TTL/离线整书下载（`XY-IMPL-023 §7`）；当前生产仅写章节缓存（其余类型为预留/测试）；Android NDK/fixture 200 源私有语料/托管 CI/真实外网受限；`XY-IMPL-007/016/023/024` 旧路径、旧 12 数据集清单、旧“功能入口仅提示保留”描述属历史文档漂移，归 GAP-004 暂停类，待统一收口补注，不重复登记缺口。

## VS-07 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机暂不可用）

### GAP-018（D/UI，P2，主机 A 探针+静态确认；待 host-b 真实 UI 复核）：首页阅读记录行错绑最近阅读索引（错书/无响应）、“全部记录”错绑 recent[0]、维护页入口「查看书架」回维护页

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：`record_book_ids` 校验书籍存在性并绑定记录行/全部记录（已删书提示不可打开）；`home_actions.rs` 拆分「查看书架」按钮 `clear_to(Shelf)` 与系统返回保留来源栈；待真实 UI 复核。

- **关联切片/UI**：VS-07 统计与首页续读（合并 VS-14/Phase 1 首页增量）→ `apps/reader-desktop/ui/pages/HomePage.slint` 阅读记录行/「全部记录 ›」/继续阅读卡与空态「查看书架」、`bindings/home.rs`（`apply_home_snapshot` 构建 `home_book_ids`、`on_open_home_book_detail`、`on_close_home`、`open_home_view`）、`bindings/maintenance.rs:407-420`（`open_maintenance_entry(1)` → `open_home_view`）、`crates/xy-reader-app/src/features/home/feature.rs`（`records` 投影）。
- **现象与证据**：
  - 运行探针（`host-a/vs07_probe.txt`，临时只读探针源码已删）：3 本书、4 次会话（同书 A 两次）→ `recent=["书A","书B","书C"]`、`records=["书A","书A","书B","书C"]`、`binder_maps_record_idx_to_recent=["书A","书B","书C","<无响应>"]`；`record1_is_bookA_but_binder_maps_to=Some("书B")`、`record3_is_bookC_but_binder_maps_to=None`。即第 2 条阅读记录（书A）打开书B 详情，第 4 条（书C）越界无响应。
  - 静态：`HomeRecordItem` 投影只传显示字段，丢弃 `session.book_id`；`home_book_ids` 仅由 `snapshot.recent`（上限 3 本且 INNER JOIN 过滤已删书）构建；`HomePage.slint:485` 记录行 `open-home-book-detail(item.index)`，Binder 用该下标查 `home_book_ids.get(index)`。已删书的阅读记录仍由 `records` 返回，因 recent 已剔除该下标会错位/失效。
  - `HomePage.slint:452`「全部记录 ›」调用 `open-home-book-detail(0)`；`XY-IMPL-042 §4.5` 已登记“暂映射，待有独立记录页后替换”，但实现按 `home_book_ids[0]` 打开 `recent[0]` 而非 `records[0]`；当最近阅读为空（相关书全删）点击无响应，`records[0]` 与 `recent[0]` 不一致时打错书。
  - 从维护页「功能入口 → 阅读记录」进入：`bindings/maintenance.rs:407-420` 调 `open_home_view`；该函数因当前 `Route::Maintenance` 不 `clear_to(Shelf)`（保留返回维护页），路由栈为 `[Shelf, Maintenance, Home]`；继续阅读卡/空态「查看书架」发 `close-home`，`bindings/home.rs on_close_home` 在 `Home` 上 `routes.back()` → 回到维护页而非书架；从侧栏进首页栈为 `[Shelf, Home]` 时才回书架。
- **影响**：首页阅读记录核心交互打开错书/点不动，且“全部记录”与“查看书架”承诺的导航去向错误，误导用户；不破坏数据但属可复现行为缺口。
- **修复方向（未实施）**：`HomeRecordItem` 或并行投影保留每条记录真实 `book_id`（`Option`），记录行按自身 `book_id` 加载详情；`None`（已删书）时禁用点击或给出中文提示（如「书籍已删除」），不得回退到下标或最近阅读；`全部记录` 若维持临时映射则改取 `records[0].book_id`（空/已删禁用）或尽快替换为独立记录页；将「查看书架」显式动作与返回键拆分：继续卡/空态「查看书架」调专用回调 `clear_to(Route::Shelf)` 并刷新首页返回后的书架/统计，Esc/系统返回仍 `routes.back()` 保留来源页语义（若产品确认维护页入口“查看书架”应按返回处理，则修改按钮文案/文档，不得留错误文案）。补多书多会话、同书多会话、已删书记录、`recent` 与 `records` 首项不一致、从维护页进入点「查看书架」的 Binder/UI 回归。保持纸墨 `Theme.*` token 与最新整合原型，`app.slint` 742≤760、`bindings/home.rs` 413 行既有文件不继续膨胀（修复优先新增/拆分 ≤400 行模块）。

### GAP-019（D/E，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：首页错误文案直出英文前缀、源失败内部 `stage/message` 与令牌细节、书源错误 UUID，未走安全中文映射

- **关联切片/UI**：VS-07（合并 VS-14/VS-20/Phase 1 首页）→ `HomePage.slint` 顶部错误条（`StatusBanner`）、`bindings/home.rs`（`refresh_home_async`/`on_open_home_book`/`set_home_error`）、`crates/xy-reader-app/src/features/home/feature.rs`（`prepare_refresh`、`HomeRecommendationTask::run`、`save_reading_goal`/`clear_reading_goal`）、`crates/xy-reader-app/src/reader/usecases/load_reading_home.rs`、`crates/xy-reader-app/src/features/reader/feature.rs`（`last_error`）、`shared/error_text.rs`。
- **现象与证据（探针 `host-a/vs07_probe.txt`，临时只读探针源码已删；静态路径）+ 具体字段**：
  - 推荐刷新端口错误：错误条 `storage error: network down`（`HomeRecommendationTask::run` 对 `Err` 用 `error.user_message()`；`apply_refresh_result` join 进 `state.error`）；
  - 全源失败：错误条 `测试源（search）：搜索词为空 token=secret`（`HomeRecommendationTask::run` 对 `SearchBooksResult.failures` 直接 `failure.to_string()` 拼接 `SourceFailure::Display`，含阶段 `search` 与原始 message；`contains_stage=true contains_secret=true`）；
  - 本地聚合读取：损坏目标 `invalid input: 阅读目标 JSON 无效：expected ident at line 1 column 2`（`HomeFeature::prepare_refresh` 用 `error.user_message()`）；
  - 首页打开缺章/取文失败书：`ReaderFeature.last_error=chapter content unavailable: content source error: simulated failure for chapter 01a2b7be-...`；Binder `on_open_home_book` 拼 `打开书籍失败：{error}` 进 `home_error`；
  - 静态同类：`HomeFeature::save_reading_goal/clear_reading_goal` 用 `error.user_message()`；`refresh_home_async` 对 `ensure_local_date_summaries()` 错误仅 `eprintln`；该写法与 GAP-011/014/016 同属未使用 `shared::error_text::safe_error_text` 动作级安全中文口径。
- **影响**：普通用户看到英文错误前缀、内部阶段/书源规则细节、请求令牌与本地存储异常摘要，观感与安全边界不一致；与 `XY-ARCH-008/009` 的错误投影/安全文案规范和 GAP-011/014/016 修复口径冲突。
- **修复方向（未实施）**：在 `HomeFeature`（本地聚合/目标保存与清除/推荐刷新）与 Binder 打开失败回调统一调用 `safe_error_text` 做动作级安全中文映射：例如「加载阅读统计失败，请稍后重试」「保存阅读目标失败，请稍后重试」「清除阅读目标失败，请稍后重试」「加载推荐内容失败，请稍后重试」「打开书籍失败，请稍后重试」；源失败只保留结构化安全短中文原因（不直接 `Display`，过滤阶段英文、规则表达式、URL、token、UUID、OS/存储细节）；内部原始错误只写日志；`on_open_home_book` 不直接拼英文 `last_error`，改为统一映射；探针/测试断言输出不含 `storage error:`/`invalid input:`/`chapter content unavailable:`/`content source error:`/`（search）`/`os error`/UUID/token/`secret`；不改全局 `ReadingError::user_message()`，不改 schema/依赖。可拆出首页错误文案小模块（≤400 行）避免继续膨胀 `feature.rs`/`bindings/home.rs`。

### GAP-020（D/E，P2，主机 A 既有截图+静态确认；待 host-b 真实 UI 复核）：首页“今日一句”在空白数据目录写死原型引文与《山河入卷》第二章

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：移除虚构引文与书名章节，改“暂无摘录 / 读书摘录将在这里出现”诚实空态并注释待真实数据源；待真实 UI 复核。

- **关联切片/UI**：VS-07 首页（UI Phase 1 校准）→ `apps/reader-desktop/ui/pages/HomePage.slint:544-559` 今日一句卡、既有真实 UI 截图 `docs/test/evidence/ui-redesign-20261226/phase1-shell/home-1280x800.png`；文档 `XY-PLAN-016 §1.2`/`§3`、`XY-IMPL-042`、`XY-IMPL-052 §5`。
- **现象与证据**：
  - `HomePage.slint:557-558` 静态写死：`text: "“书页翻过去的声音，像小雨落在旧瓦上。”";` 与 `"《山河入卷》第二章"`，无任何 `HomeUi` 属性、Feature 字段、Store/书签/摘录数据来源；无论用户书架与阅读数据如何均展示。
  - 既有空数据目录截图 `phase1-shell/home-1280x800.png`：本地读者卡「已读 0 本 / 0 本 最近 / 0 本 推荐」，左侧统计/最近全空，右列仍显示该引文与《山河入卷》第二章，属于向用户展示其库中不存在的书名与原文书摘。
  - 文档冲突：`XY-PLAN-016 §1.2/§3` 要求生产态不得写死原型演示数据、填充态验收只用测试夹具；`XY-IMPL-052 §5` 声称“Production 默认路径无写死原型样例（示例书/示例源来自显式或既有内置夹具）”，实际存在本处写死样例且不受夹具/数据目录控制。
- **影响**：伪造内容/假数据进入生产界面，用户无法从自己的书签/摘录/阅读记录得到该句，也违反最新 UI 文档原则，属 D/E 内容闭环缺口。
- **修复方向（未实施，需用户/产品确认口径）**：优先在真实摘录数据源落地前隐藏该卡或展示诚实空态（如「暂无摘录」/「读书摘录将在这里出现」），不得继续展示伪造书名/章节；若保留「今日一句」功能，应接入用户本地真实数据（从本地书签/摘录或最近阅读段落读取，全局书签仓储已有 `list_bookmarks(None)`，摘录正文能力需确认），无数据时诚实空态；若产品坚持固定编辑文案，则改为不含虚构书名/章节署名的通用文案或明确标注示例，并同步修订 `XY-PLAN-016`/`XY-IMPL-042`/`XY-IMPL-052 §5` 记录，撤回“生产无写死原型样例”的不实声明。补空数据目录/有书签数据时卡片状态测试与真实 UI 截图；保持纸墨 `Theme.*` token 与最新整合原型结构，不改 schema/依赖。

### GAP-021（D/UI，P2，主机 A 探针+静态确认；待 host-b 真实 UI 复核）：单条损坏 `reading.goal` 阻断整个首页本地聚合，且推荐成功无条件清 `stale` 掩盖本地失败

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：目标损坏降级无目标+固定安全中文错误不阻断统计/最近/记录；刷新按 `had_local`/推荐结果修正 stale，首次失败保持空态+错误；清除目标成功触发异步刷新；新增 `v_p5_home_goal` 回归；待真实 UI 复核。

- **关联切片/UI**：VS-07（合并 VS-20 目标/本地日期）→ `crates/xy-reader-app/src/reader/usecases/load_reading_home.rs`（顺序 `?` 读取 overview/today/goal/recent/books/progress/records）、`crates/xy-reader-app/src/settings/usecases/load_reading_goal.rs`、`crates/xy-reader-app/src/features/home/feature.rs::{prepare_refresh,apply_refresh_result}`、`HomePage.slint:302` 错误条 stale 后缀。
- **现象与证据**：
  - 探针新库+1 本可读书+1 次会话+`app_settings.reading.goal="not-json"` 首次加载：`fresh_corrupt_goal_load error=Some("invalid input: 阅读目标 JSON 无效：expected ident at line 1 column 2") total_books=0 today_read_ms=0 recent_len=0 records_len=0 recommendations=3`；即目标解析失败让 overview/today/recent/records 全部丢失，仅推荐内容仍显示。
  - 已有旧状态时探针 `corrupt_goal_load` 保留旧 `total_books=3/recent_len=3/records_len=4` 但只记错误；随后 `clear_reading_goal` 成功（探针 `after_clear_corrupt_goal_without_refresh: error=None ...`）不触发重新加载，首页仍显示旧/空数据直到用户手动刷新；新库清除目标后同样 require 手动刷新。
  - 静态：`LoadReadingHome::execute` 中 `let goal = self.settings.load_reading_goal()?;` 在 overview/today 之后、recent/records/yesterday 查询之前，单点错误直接 `Err`；`HomeFeature::apply_refresh_result` 推荐 `Ok` 分支无条件 `self.state.stale = false;`（line 137）且 `any_ok = true`（line 125），随后 `if any_ok { self.state.loaded = true; }`（line 148），即使 `context.any_ok == false`（本地聚合失败）也清 stale 并标 loaded；`HomePage.slint:302` 仅当 `root.stale` 为真才追加「（显示的是上次成功内容）」，因此本地失败但推荐成功时旧统计/最近无 stale 提示，错误仅含本地错误原文（见 GAP-019）。
- **影响**：单个可选 `reading.goal` 损坏导致首页核心统计/最近/记录空白或长期保留旧值；错误恢复路径不清、刷新语义不一致，用户无法判断当前数字是否过期。
- **修复方向（未实施）**：将目标读取与统计/最近/记录解耦：`LoadReadingHome` 或 Feature 独立 `load_reading_goal`，目标损坏时回退无目标并附一条目标错误（中文安全文案，见 GAP-019）但继续返回 overview/today/recent/records；`HomeFeature` 区分本地聚合成功与推荐成功：`apply_refresh_result` 仅在本地 `context.any_ok == true` 时清 `stale`，本地失败且已有旧本地内容时置 `stale=true`（首次失败保持诚实空态+错误）；`loaded` 按本地聚合成功判定或独立投影；保存/清除目标成功后若之前本地聚合因目标错误失败可自动重载或保持旧数据时显示刷新提示；补损坏 goal 下统计/最近/记录仍加载、本地失败+推荐成功 stale=true、清除目标恢复的 Feature/Binder 测试；保持 schema v11 无 `0012+`。

### VS-07 观察项

- **OBS-015（D/UI-P3，探针确认）**：目标编辑输入非法后点「取消」，`cancel_goal_editor()` 只退出编辑态不清校验错误（探针 `goal_cancel_after_invalid: editing=false error_still=Some("每日阅读时长请输入 1～上限范围内的整数")`）；首页错误条挂在页顶（`HomePage.slint:300-310`），离开编辑后仍显示输入提示，易误以为当前仍有错误。建议取消/重新打开编辑时清理目标校验错误（不误清加载/推荐错误）或为表单单独投影字段错误；非阻断。
- **OBS-016（E/D-P3，静态观察，待 host-b 可注入时确认）**：首页刷新/打开时 `refresh_home_async` 对 `ensure_local_date_summaries()` 错误仅 `eprintln`（`bindings/home.rs:155-157`），首页继续用旧 `reading_daily_stats` 展示今日统计且不标 stale/不提示；启动 `assemble.rs:253-255` 同样仅日志；`Host::ensure_local_date_summaries`（`host.rs:247-251`）以 `self.store.load_setting(...).ok().flatten()` 读取 `stats.local_date_offset_min`，吞掉存储读错，而 `XY-IMPL-025 §4` 要求“标记读取的存储错误不吞、失败保留旧标记并下次重试”。建议区分标记缺失/非法值与 IO 读错（读错向上返回），首页对重建失败显示安全错误或标 stale，保留旧数据；补失败注入测试。
- **OBS-017（C 边界+实现观察）**：首页编辑推荐以 `SearchBooks::execute("")` 承载；`CompositeBookDiscovery` 存在启用在线源时只走真实适配器，真实书源搜索管道拒绝空关键词（VS-04 GAP-010/`XY-IMPL-025 §8` 第 7 项 C：推荐当前仍为夹具/示例源，真实发现/推荐源后续接入）。另 `HomeRecommendationTask::run` 在 `Ok(items)` 时忽略 `failures`，部分源失败完全静默。后续统一空词校验时避免一刀切破坏首页夹具推荐，应新建专用推荐/发现端口或按适配器能力区分；修 GAP-019 时对部分源失败可给中文提示/数量但不暴露内部串。本轮不另判 D。
- **OBS-018（P3，UI 文案小口径，待 host-b 观察）**：`bindings/home.rs:81-85` 阅读记录时长用 `(end_at-start_at)/1000` 拼「N 秒」，未统一 `format_duration`（≥60 秒仍显示「125 秒」），`chapter_index=None` 显示「第 0 章」；`ui/page_ui.slint:422` `HomeUi.home-today` 默认值 `"今日阅读 0 秒 · 0 字"` 与页面标题「今日阅读」重复（页面已另有标题，Binder 投影为 `"0 秒 · 0 字"`，仅首帧/未投影潜在重复）。可随首页修复统一时长格式与默认值。
- **C 边界（不判 D）**：首页 P1 可隐藏/默认书架首屏、不含订阅文章会话、`word_count` 同章偏移/跨章整章估算、按 `reading_sessions.start_at` 归日、不监听运行中时区/午夜事件（`XY-IMPL-008`/`XY-IMPL-025 §8`）；首页书签区块与本周阅读/累计读完/连续天数/进度百分比不在 `XY-PLAN-016` Phase 1 首页范围（只回归六区块；`XY-IMPL-042 §4.3` 已列后续数据切片；全局书签仓储虽存在但首页书签块属后续 UI 范围）；独立阅读记录页待后续替换（`XY-IMPL-042 §4.5`，当前错绑见 GAP-018）；真实发现/编辑推荐源接入归 VS-16/`XY-IMPL-025 §8`；Android/Windows 实机、真实外网、fixture 200 源私有语料、托管 CI 受限；OBS-003/OBS-004②/GAP-004 暂停保留、OBS-005/006/007 未纳入、GAP-012 移交 VS-16 均不变。

## VS-08 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机暂不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ 624a54e`，`10_vs08_audit.md §8`）：GAP-022（按「← 书架」回维护页）、GAP-023（排序说明与实际最近更新相反）、GAP-024（错误直出英文/UUID）及 OBS-019/OBS-020 源码/现有探针口径仍存在；无新增 GAP/OBS；均待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-022（D/UI，P2，主机 A 源码+旧构建辅助 UI 确认；待 host-b 真实 UI 复核）：独立书签页左上「← 书架」实际返回设置与维护页

- **修复状态（2026-12-28，第六批 P5-A，`XY-PLAN-021 §11`）**：页面按钮显式回书架并刷新，系统返回走 `back_bookmarks_view` 保留来源页；待真实 UI 复核。

- **关联切片/UI**：VS-08 → `apps/reader-desktop/ui/pages/BookmarksPage.slint:44`（`PaperButton { kind: 2; label: "← 书架"; clicked => close-bookmarks(); }`）、`bindings/bookmark.rs:39-52`（`open_bookmarks_view` 注释“保留当前返回栈（返回回到维护页）”、`routes.push(Route::Bookmarks)`）、`:105-123`（`on_close_bookmarks` 执行 `routes.back()`，仅前一页为 Shelf 时刷新书架）、`bindings/maintenance.rs:412-413`（唯一业务入口）、`bindings/restore.rs:334`（启动恢复 `Route::Bookmarks`）、`navigation.rs`（`Bookmarks` 归 `TopDestination::Settings`）；既有 GAP-018(c) 同类。
- **现象与证据**：
  - 独立书签页当前唯一业务入口为「设置与维护 → 功能入口 → 书签」：`open_home/...` 不涉及；`on_open_maintenance_entry(0)` → `open_bookmarks_view`，路由栈为 `[Shelf, Maintenance, Bookmarks]`；点击页面左上「← 书架」→ `close-bookmarks` → `routes.back()` → `Route::Maintenance`（回到「设置与维护」页，不是书架）。
  - 旧构建辅助 UI 预观察（非正式复核）：`host-a/vs08_prescreen_maintenance_entry.png` 维护页功能入口行→书签进入独立页，点击「← 书架」后截图 `host-a/vs08_prescreen_back_returns_maintenance.png` 落在「设置与维护」顶部；当前源码 `routes.back()` 与 `open_bookmarks_view` 注释“返回回到维护页”一致，且 `git diff 413ba71 31c9407` 确认书签页仅样式变化未改路由文案。
  - 仅应用启动恢复停在 `Route::Bookmarks` 时栈为 `[Shelf, Bookmarks]`（`restore.rs:334` → `invoke_open_bookmarks` 入栈），此时返回才落到书架；与页面文案固定承诺“书架”矛盾。
- **影响**：用户从唯一业务入口进入书签页后点击“← 书架”被带回维护页，必须再操作一次才能回书架；页面注释、按钮文案与实际返回栈行为三者不一致，属可点击导航误导（与 GAP-018(c) 同族）。
- **修复方向（未实施，需产品口径确认）**：二选一并在文档固化：① 保留“返回上一页”语义（推荐，符合 `open_bookmarks_view` 注释与 Settings 路由归属）：按钮文案改为按来源动态显示（由维护进入「← 设置与维护」，由恢复/书架进入「← 书架」）或统一「← 返回」，`XY-DESIGN-006 §2.1` 同步；② 若产品明确要“回书架”固定动作：`on_close_bookmarks` 显式 `clear_to(Route::Shelf)` + `refresh_shelf_view`（启动恢复同样落书架），Esc/窗口返回仍保留 `routes.back()`；补两条入口路径（维护页进入、启动恢复）的按钮去向回归与真实 UI 截图；保持 `app.slint` 742 行（≤760）与现有 `BookmarksPage.slint` 规模，不改 schema/依赖。

### GAP-023（D/UI，P2，主机 A 探针+源码+实现记录确认；待 host-b 真实 UI 复核）：独立书签页说明“按书籍与阅读位置排序”与实际全局排序（最近更新）相反

- **关联切片/UI**：VS-08 → `BookmarksPage.slint:58` 说明文案“全部书签按书籍与阅读位置排序；点击条目跳转到对应章节与偏移，删除后不可恢复。”；`crates/xy-reader-store/src/database/stores/bookmark_store.rs:107` `list_bookmarks(None)` `ORDER BY updated_at DESC, created_at DESC`；`crates/xy-reader-model/src/library/ports/bookmark_repository.rs:16` 注释“`book_id` 为空时返回全局书签（按最近更新排序）”；`docs/engineering/XY-IMPL-009_VS-08书签实现记录_v1.0.md:12` “书签列表页展示全部书签（按最近更新排序）”。
- **现象与证据**：
  - 探针（`host-a/vs08_probe.txt`）插入三张书签（书A ch0 off10 t1000、书B ch0 off5 t2000、书A ch1 off20 t3000）后，`BookmarkFeature::load_all()` 实际顺序：`global_order=["书A|ch1|off20|t3000|u3000", "书B|ch0|off5|t2000|u2000", "书A|ch0|off10|t1000|u1000"]`，`global_matches_recent_update_order=true`；即按最近更新降序、不同书交错，而不是按书名/章/偏移聚合。
  - 同源按书查询 `list_bookmarks(Some(book))` 为 `chapter_index ASC, chapter_offset ASC, created_at ASC`（探针 `per_book_order=["书A|ch0|off10", "书A|ch1|off20"]`），该顺序用于阅读页抽屉而非独立页全局列表。
  - `XY-IMPL-009` 明确“全部书签（按最近更新排序）”；UI 文案却声称“按书籍与阅读位置排序”，两处口径相反；旧构建辅助截图 `host-a/vs08_prescreen_bookmarks_list.png` 可确认当前页面文案与代码一致。
- **影响**：用户被错误说明误导，预期列表按书/章聚合，实际跨书按时间交错；独立页说明与实现记录/端口契约不一致，属 D/E 文案合同偏差（排序本身按 `XY-IMPL-009` 是正确行为）。
- **修复方向（未实施，二选一并统一文档）**：优先改 UI 文案为真实排序（如“全部书签按最近更新排序；点击条目跳转到对应章节与阅读位置，删除后不可恢复。”，与 `XY-IMPL-009`/端口注释一致；是否把“偏移”保留按 `XY-IMPL-020 §7.2` 口径处理）；若产品希望按书籍与位置排序，则改 `list_bookmarks(None)` 排序/载荷为按 `book_name, chapter_index, chapter_offset` 或按书分组，并同步 `XY-IMPL-009`/端口注释/测试（探针转回归测试确认顺序）；建议与 GAP-022 同批做书签页文案/路由修正；保持 `BookmarksPage.slint` ≤既有 202 行与 `app.slint` 742 行。

### GAP-024（D/E，P2，主机 A 探针+静态确认；待 host-b 真实 UI 复核）：书签功能/页面/抽屉错误文案直出英文前缀、内部细节与 UUID，未走安全中文映射

- **关联切片/UI**：VS-08 → `crates/xy-reader-app/src/features/bookmark/feature.rs:50/63/83/101/119`（`load_for_book`/`load_all`/`refresh_current`/`toggle`/`remove` 全部 `error.user_message()`）、`apps/reader-desktop/src/bindings/bookmark.rs:83`（`删除书签失败：{error}`）/`:156`（`跳转书签失败：{error}`）/`:255`（toggle 失败 `error.to_string()`）、`apps/reader-desktop/src/bindings/reader.rs:1882`（抽屉跳转 `跳转书签失败：{error}`）/`:1918`（抽屉删除 `error.to_string()`）；已有 `crates/xy-reader-app/src/shared/error_text.rs::safe_error_text`（GAP-011/014/016/019 口径）。
- **现象与证据**：
  - 探针（`host-a/vs08_probe.txt`）注入存储 `SQLITE_BUSY` 与章节取文失败后实际输出：`load_all_error=Some("storage error: SQLITE_BUSY: database is locked")`、`load_all_error_is_user_message=true`；`toggle_error_display=Some("storage error: SQLITE_BUSY: database is locked")`，Binder 文本 `toggle_error_text=storage error: SQLITE_BUSY: database is locked`；`remove_error_display=Some("storage error: SQLITE_BUSY: database is locked")`，Binder 文本 `删除书签失败：storage error: SQLITE_BUSY: database is locked`；跳转失败 `jump_status=Error`、`jump_last_error=Some("chapter content unavailable: content source error: simulated failure for chapter 01a2b7d8-8a8e-7135-9c01-9ad44d5d871f")`，Binder 文本 `跳转书签失败：chapter content unavailable: content source error: simulated failure for chapter 01a2b7d8-8a8e-7135-9c01-9ad44d5d871f`。
  - 静态：`ReadingError::user_message()` 仅 `SourceFailed` 返回用户提示，其余（Storage/InvalidInput/ContentUnavailable）仍 `to_string()` 带英文前缀；书签 Feature 5 个错误入口全部使用它，Binder/阅读抽屉再次直出或 `format!` 包裹，复现 GAP-019/016/014 同族问题。
- **影响**：用户看到英文错误前缀、内部 SQLite/内容源消息、章节 UUID 与技术细节，违反安全错误映射规范；属未登记 D/E 缺口。
- **修复方向（未实施）**：在 `BookmarkFeature` 与 Binder/阅读抽屉统一复用 `shared::error_text::safe_error_text` 做动作级中文兜底：加载书签失败「加载书签失败，请稍后重试」、切换书签失败「更新书签失败，请稍后重试」、删除书签失败「删除书签失败，请稍后重试」、跳转书签失败「无法打开该书签位置，请稍后重试」（可按场景保留短中文原因，不拼接原始 error）；内部原始错误只写日志/诊断，不进 UI；补失败注入测试断言文案不含 `storage error:`/`invalid input:`/`chapter content unavailable:`/`content source error:`/`sqlite`/`UUID`；不改全局 `ReadingError::user_message()`；建议与 GAP-014/016/019 合并为“安全错误文案”统一批次，避免跨切片重复遗漏。

### VS-08 观察项

- **OBS-019（D/E-P3，静态观察，待 host-b 可注入时确认）**：`XY-SPEC-001 v0.7 §3` 要求书签/高亮附 `excerpt`，锚点失效时先按偏移命中、失败则在 ±200 字窗口按 excerpt 模糊恢复，仍失败落章节开头并提示；当前 `ReaderFeature::open_at(ReaderOpenTarget::Anchor)` 仅将 `chapter_offset` clamp 到章节内容长度后定位（`bindings/bookmark.rs:130-150` → `open_reading_async(Anchor)`），未用 `excerpt` 匹配、偏移越界/正文变化时也无提示；本地 TXT 重导入按章节重定位只保证 chapter_index，不保证新正文同长度。正常 UI 无编辑正文入口、触发概率低，属边缘可靠性/规范偏差；建议后续在 `ReaderFeature` 锚点打开层补 excerpt 模糊匹配并在回退时提示，或明确修订 `XY-SPEC-001`/`XY-IMPL-009` 边界。
- **OBS-020（D/UI-P3，静态观察）**：`open_bookmarks_view` 仅 `window.set_bookmark_message("")` 清空界面成功条，不清 `BookmarkFeature.message`；若用户先阅读页切换书签（Feature.message 置「已加入书签」），从维护页进入独立书签页（界面清空），随后删除书签失败时 `apply_bookmark_snapshot` 会把旧 `snapshot.message`（「已加入书签」）重新投影到成功条，与「删除书签失败：…」同屏并存，误导用户以为有成功操作。建议 Feature 每次动作开始/外部进入时重置 message，或提供 `clear_message()` 由 `open_bookmarks_view` 调用；仅失败路径可见，不单独判 P2。
- **C 边界（不判 D）**：`book_marks` 高亮/笔记、`note` 字段编辑入口、书签搜索、云同步属 `XY-IMPL-009` 范围外；独立页/抽屉“偏移 N/按章节与偏移排序”而非 `XY-DESIGN-006`/最新原型“第 N 屏/按章节与屏排序”，已在 `XY-IMPL-020 §7.2` 明确登记为“无跨章节页号映射、暂按偏移展示、不伪造第 N 屏”的阶段性口径（滚动/重排/繁简切换仍按原文偏移定位，`XY-DESIGN-006` 补充 7、`XY-IMPL-053`），保留待后续页号映射或规范口径统一，不重复判 D；抽屉右侧删除无二次确认符合 `XY-DESIGN-006 §2.1`；锚点唯一性仅用例层保证（无 DB UNIQUE/事务，单线程 UI 不触发）；`book_id=None`“对应书籍已删除，无法跳转”因 FK CASCADE 正常业务不可达；首页书签区块属 VS-07 已登记后续数据切片（`XY-PLAN-016 Phase 1`/`XY-IMPL-042 §4.3`），不重复登记；Android/Windows 实机、真实外网、私有语料、托管 CI 受限；OBS-003/OBS-004②/GAP-004 暂停保留、OBS-005/006/007 未纳入、GAP-012 移交 VS-16 均不变。

## VS-09 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ d6c6ee8`，`11_vs09_audit.md §9`）：GAP-025（编辑重名直出 SQLite UNIQUE）、GAP-026（错误文案直出英文/正则解析/内部 ID 与 Binder `to_string()` 覆盖）、GAP-027（取消编辑退整页）、GAP-028（规则中心三分类/卡片/术语/说明与最新原型结构差异）、GAP-029（字段主要靠 placeholder，超时/排序预填裸值无持久标签）及 OBS-021/022/023 仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-025（B/D，P2，主机 A 探针+源码确认；待 host-b 真实 UI 复核）：词典规则编辑重命名撞名直出 SQLite UNIQUE 错误，未返回明确中文错误

- **关联切片/UI**：VS-09 → `crates/xy-reader-store/src/database/stores/rule_store.rs` `save_dict_rule`（INSERT 分支捕获 `UNIQUE` 转 `DataError::Invalid(format!("词典规则名称已存在: {}", input.name))`；UPDATE 分支走 `db_err(error)` 未映射）、`crates/xy-reader-store/src/database/migrations/0008_create_rules.sql`（`dict_rules.name TEXT NOT NULL UNIQUE`）、`crates/xy-reader-app/src/features/rule/feature.rs` `save_dict`、`bindings/rule.rs on_save_rule`。
- **现象与证据**：
  - 探针（`host-a/vs09_probe.txt`）新建「词典甲」「词典乙」后，把「词典乙」编辑重命名为「词典甲」并保存：`dict_dup_update_display=Err("storage error: UNIQUE constraint failed: dict_rules.name")`、`dict_dup_update_snapshot_error=Some("storage error: UNIQUE constraint failed: dict_rules.name")`；新增重复名称才有 `invalid input: 词典规则名称已存在: 词典甲`。
  - 数据未被写入重复行（唯一约束生效），属于「错误被拒绝但错误文案与契约不符」；`h_rules` 仅断言非法输入 `is_err()`，未覆盖错误文案。
- **影响**：违反 `XY-IMPL-010 §1`「词典名称唯一、重复保存返回明确错误」；用户看到 SQLite 表/约束名，无法直接知道改什么；与 GAP-026 同批在 UI 层放大。
- **修复方向（未实施）**：`save_dict_rule` UPDATE 分支同样识别 UNIQUE 约束错误并返回领域级中文错误（建议「词典规则名称已存在，请更换名称」，不回显 SQL/表名/原始错误）；错误明细只进日志；补集成测试覆盖新增重名、编辑重名两条路径均返回中文明确错误且旧记录不变；不改 schema v11/依赖。

### GAP-026（D/E，P2，主机 A 探针+静态确认；待 host-b 真实 UI 复核）：规则管理错误文案直出英文前缀、正则多行解析细节、内部 ID 与 SQLite 细节，未走安全中文映射

- **关联切片/UI**：VS-09 → `crates/xy-reader-app/src/features/rule/feature.rs`（`delete`/`toggle_enabled`/`save_rule`/`reload` 失败均 `last_error = error.user_message()`）；`apps/reader-desktop/src/bindings/rule.rs:345-360`（`on_delete_rule_confirmed` 失败 `set_rule_error(error.to_string())`）、`:362-372`（`on_toggle_rule` 失败 `error.to_string()`）；`on_save_rule` 仅展示快照错误；已有 `crates/xy-reader-app/src/shared/error_text.rs::safe_error_text`（GAP-011/014/016/019 口径）。
- **现象与证据**：
  - 探针（`host-a/vs09_probe.txt`）实测：`save_empty_display=Err("invalid input: 规则名称不能为空")`；`bad_regex_display=Err("invalid input: 正则表达式无法编译: regex parse error:\n    (\n    ^\nerror: unclosed group")`；`dict_dup_create_display=Err("invalid input: 词典规则名称已存在: 词典甲")`；`dict_dup_update_display=Err("storage error: UNIQUE constraint failed: dict_rules.name")`；`missing_update_display=Err("invalid input: replace rule not found: missing-rule-id")`。
  - 旧构建辅助截屏 `host-a/vs09_prescreen_save_error.png` 显示表单留空保存顶部错误条直接呈现 `invalid input: 规则名称不能为空`；当前源码未改变错误路径。
  - `ReadingError::user_message()` 对 InvalidInput/Storage 仍返回 `to_string()`；Binder 删除/启停失败在 `apply_rule_snapshot` 后用 `error.to_string()` 再次覆盖，连动作级中文兜底也被绕过。
- **影响**：用户看到英文前缀、内部规则 ID、正则引擎多行英文解析或 SQLite 约束名，违反统一安全错误映射规范；与 VS-05/06/07/08 同族，属未登记 D/E 缺口。
- **修复方向（未实施）**：`RuleFeature` 与 Binder 统一复用 `shared::error_text::safe_error_text` 做动作级中文兜底（保存失败「保存规则失败，请检查输入后重试」、删除失败「删除规则失败，请稍后重试」、启停失败「更新规则状态失败，请稍后重试」、加载失败「加载规则失败，请稍后重试」等）；校验错误可在领域/用例层映射为中文可读原因（正则错误可给「正则表达式无法编译，请检查括号与转义」，不直出英文 parse 详情）；GAP-025 的 SQLite 错误在 Store 层先映射；Binder 删除/启停不得用 `to_string()` 覆盖安全投影；技术细节只进日志/诊断；补失败注入测试断言 UI 文案不含 `invalid input:`/`storage error:`/`regex parse error`/`dict_rules`/内部 UUID；不改全局 `ReadingError::user_message()`；建议与 GAP-014/016/019/024 合并为安全错误文案统一批次。

### GAP-027（D/UI，P2，主机 A 源码+旧构建辅助 UI 确认；待 host-b 真实 UI 复核）：规则编辑「取消」/Esc/Alt+Left 误关闭整个规则页，而非退出编辑

- **关联切片/UI**：VS-09 → `bindings/rule.rs:276-290` `on_cancel_rule_edit` 调 `apply_rule_nav_action(RuleNavAction::Close, false)`；`:117-170` `RuleNavAction::Close` 清 baseline→`cancel_edit`→若 `routes.current()==Rules` 执行 `routes.back()`，否则 `clear_to(Shelf)`；`bindings/confirm.rs` 规则 dirty 确认 `DiscardRule`；`apps/reader-desktop/src/shell/window.rs:490-503`（Esc/Alt+Left 若 `rules.show_rule_editor` → `invoke_cancel_rule_edit`）；`ui/pages/RulePage.slint` 编辑面板「保存规则/取消」按钮；`XY-IMPL-020 §10`：Esc 在书源/规则编辑右栏取消编辑。
- **现象与证据**：
  - 宽屏 `RulePage` 为左列表+右编辑器；点击右栏「取消」在非 dirty 时直接触发整页关闭：从维护页入口进入 `[Shelf,Maintenance,Rules]` 返回维护页；从账户菜单进入 `[Shelf,Rules]` 则回书架。窄屏（`layout-class<2`）列表/编辑单页切换下点取消也直接离开规则页，无法回到规则列表。
  - 旧构建辅助截图 `host-a/vs09_prescreen_after_cancel.png`：从维护页进入规则页→新建规则→点「取消」→截图落在「设置与维护」页；当前源码路径 `on_cancel_rule_edit → Close` 未改。
  - Esc/Alt+Left 在编辑态同样走 `cancel_rule_edit`，与 `XY-IMPL-020 §10` 已登记的「在规则编辑右栏取消编辑」相反；只有关闭编辑器后 Esc/返回才应关闭规则页。
- **影响**：用户只想放弃当前编辑返回规则列表/空态，却被退出整个规则中心，需重新从维护页/账户菜单进入；违反已有 Esc 口径与左列表+右表单交互直觉。
- **修复方向（未实施）**：拆分「取消编辑」与「关闭规则页」：`on_cancel_rule_edit` 在编辑态仅清 baseline/`cancel_edit`/`show_rule_editor=false`/清空表单（宽屏停留规则页回到空态或保留列表，窄屏回列表）；无编辑态时 Esc/返回才关闭规则页；dirty 时仍弹 `DiscardRule` 确认，确认后仅退出编辑（或按产品口径确认是否带关闭意图，建议仅退编辑）；顶部返回/关闭图标保持整页关闭；更新 `bindings/confirm.rs` 对应动作与文案如有需要；补 Binder 路由断言与 host-b 宽/窄屏真实 UI 复核（取消、Esc、Alt+Left、dirty 确认、关闭图标）。

### GAP-028（D/UI，P2，主机 A 源码+原型对照+旧构建辅助 UI 确认；待 host-b 真实 UI 复核）：规则管理页结构、文案与交互偏离最新整合原型，且未登记对齐验收

- **关联切片/UI**：VS-09 → `apps/reader-desktop/ui/pages/RulePage.slint`（539 行 `RuleListPanel`/`RuleEditorPanel`/`RulePage`）；`docs/design/ui-prototype-paper-ink-integrated-v1.html` 规则管理段落（约 2451-2469 行 HTML、3218-3226 行 `ruleOrder`/账户菜单、4885-4960 行 `ruleData`/`renderRuleList`/`renderRuleEditor`）；`docs/engineering/XY-IMPL-020 §7.3`（三页签实现记录 430-458、507/529/534/581 行）；`docs/plan/XY-PLAN-016` Phase 7 页面清单含规则但未登记规则页专门对齐验收，回归说明“规则/备份/诊断等账户菜单子页最终构建未逐项重放交互”。
- **现象与证据（原型 vs 当前实现）**：
  1. **页头**：原型标题「规则」+ 副标题 `N 条规则 · 已启用 M`；现状标题「规则中心」+ 固定说明“按分类维护替换净化、TXT 目录与词典规则；修改规则会立即保存并在后续阅读与解析中生效。”（说明称立即保存，实际需显式点「保存规则」；TXT 目录规则仅新导入生效、替换净化需重新加载章节生效）。
  2. **列表**：原型单列表按「替换净化 / 字典规则 / TXT 目录规则」分组、组头显示条数/启用数、行含名称+摘要+类型标签+右侧开关、无编辑/启停/删除三连；现状三分类页签 + 左侧「规则列表 · N 条」卡片，每卡 3 行文本 + 编辑/停用启用/删除三按钮 + 状态文字，无分组合览与右侧开关。
  3. **编辑器**：原型右栏头部名称/提示/启用 pill，字段为名称、规则类型下拉、作用范围下拉、匹配模式下拉（正则/字面量）、查找内容多行文本、替换为多行文本，底部「重置/保存规则」，无选中时空态「新建一条规则」；现状按当前分类页签直接出对应表单，无「规则类型」选择、无「重置」、底部「保存规则/取消」（取消语义见 GAP-027），Replace 额外有分组/正则开关/标题正文范围/作用域/排除范围/超时/启用/排序按钮行，TXT 有章节/卷名/示例，词典有 URL/显示规则，字段仅靠 placeholder（GAP-029）。
  4. **术语**：现状页签/维护入口「词典」「TXT 目录」与原型/账户菜单「字典规则」「TXT 目录规则」混用；账户菜单已是「字典规则」。
  5. **证据**：旧构建辅助截图 `vs09_prescreen_rules_empty.png`/`vs09_prescreen_rules_new.png` 呈现标题「规则中心」、三分类页签、卡片/空态与当前编辑器；源码未变化；`XY-IMPL-020` 仅记录既有三页签实现，不构成产品对最新原型的豁免。
- **影响**：不符合用户“遵守最新 UI 原型界面”的改造口径；当前规则页是功能完整但信息架构与视觉交互未对齐原型；同时原始原型只演示替换类字段，未细化词典 URL/TXT 章节等真实字段，直接照搬会丢功能。
- **修复方向（未实施，建议作为后续 UI 对齐批次并由用户确认优先级）**：按最新整合原型重排规则页信息架构（标题/计数副标题、三分组单列表+右侧启用开关、右栏编辑器含规则类型/作用域/匹配模式与重置/保存、空态与新建入口），同时**保留真实后端字段**：词典 URL/显示规则、TXT 章节/卷名/示例、替换分组/范围/超时/排序等以分组/高级区/二级面板承载，不为对齐原型删字段；统一术语为「字典规则/TXT 目录规则」并同步页签、维护入口、`XY-IMPL-020`/设计文档；修正说明文案；先出原型/交互稿与 `XY-DESIGN` 更新再改 Slint；保持纸墨 `Theme.*` token、`app.slint`≤760（当前 742），优先拆新组件 ≤400 行而非扩充 `RulePage.slint`；在 1280×800 与 720×520 真实 UI 回归分组计数/启用开关/保存/重置/高级字段可达。

### GAP-029（D/UI，P2，主机 A 源码+旧构建辅助 UI 确认；待 host-b 真实 UI 复核）：规则编辑器字段无持久可见标签，超时/排序预填值仅裸数字，占位词「匹配模式」有歧义

- **关联切片/UI**：VS-09 → `apps/reader-desktop/ui/pages/RulePage.slint` `RuleEditorPanel` 编辑字段（Lines 146-314）；`bindings/rule.rs` `reset_rule_form` 默认 `timeout=3000`、`sort_order=0`；旧构建辅助截图 `host-a/vs09_prescreen_rules_new.png`。
- **现象与证据**：
  - Replace 编辑器输入字段仅用 placeholder：「规则名称」「分组（可选）」「匹配模式」（实为正则/表达式输入，旁有独立「正则：开」按钮，名称易误认为选择器）、「替换为」、作用域、排除范围；LineEdit 布局未配可见 labels。TXT/词典表单同样仅 placeholder。
  - 超时 `3000` 与排序 `0` 为预填值，LineEdit 无 placeholder/无可见标签；辅助截图显示编辑器中两处裸数字 `3000`、`0`，用户无法区分哪个是超时、哪个是排序。已填写的名称/分组/范围输入同样会隐藏 placeholder 导致字段含义消失。
  - 正则/标题范围/正文范围/启用按钮显示「正则：开」「标题范围：开」「正文范围：开」「启用：开」，仅按钮文本，无字段级说明；窄屏/宽屏均如此。
- **影响**：表单可理解性差，误填/误改风险高，不符合可用性与原型右栏字段可读要求；与 GAP-028 同页，但修复点独立（即使结构暂不重排也应加标签）。
- **修复方向（未实施）**：给每个字段增加持久可见中文标签与单位（如「名称」「分组（可选）」「匹配模式/表达式」「查找内容」「替换为」「适用标题」「适用正文」「作用域（正则，可留空）」「排除范围（正则，可留空）」「超时（毫秒，>0）」「排序（越小越靠前）」「启用」）；表达式/替换改多行文本域并给出简短帮助（字面量/正则）；单独控件承载开关并带标签；与 GAP-028 同批设计，先在 1280×800 / 720×520 校验表单高度、滚动与底部按钮可达；避免仅 placeholder 充当标签（可访问性/持久性）。

### VS-09 观察项

- **OBS-021（D/UI-P3，探针+源码确认）**：`RuleFeature` 成功动作写 `message`，失败动作仅写 `last_error` 不清旧 `message`；同一次进入规则页内先成功后再失败，`snapshot.message` 与 `snapshot.error` 同时存在，`apply_rule_snapshot` 将绿成功条与红错误条同时投影。探针：`save_ok_message=Some("已保存替换净化规则")` 后留空名保存失败 `save_empty_message_still=Some("已保存替换净化规则")`、`save_empty_both_present=true`；toggle 成功后再保存坏正则同样旧 `已停用规则「正常规则」` 残留。`open_rules_view`/`select_kind` 会清 `message`，仅同页连续操作出现。建议失败动作清旧 `message`（与 GAP-026 同批修复），不单独判 P2。
- **OBS-022（字段语义观察，静态确认）**：`timeout_ms` 在模型/表单/校验/存储均存在且要求 >0，但替换过滤执行 `ReplaceRuleTextFilter` 未接收该参数，Rust `regex` 线性时间；当前为「可编辑但不生效」字段。需产品/设计确认移除展示、标注仅 Legado 兼容，或后续接执行器超时；不属 VS-09 管理 CRUD 缺陷，先登记不扩改。
- **OBS-023（校验一致性观察，探针确认）**：TXT 目录规则章节/卷名正则在保存时不做静态校验，探针 `txt_bad_regex_saved=true`（保存章节规则 `(` 成功）；导入 `parse_with_rules` 对非法规则跳过回退默认解析，不破坏导入但用户无保存期提示；最新原型提示「支持字面量与正则；保存时会静态校验」。建议后续确认是否补保存校验与中文提示，不混入本轮只读修复。
- **C 边界（不判 D）**：规则导入导出、规则调试/正则测试器、高亮标签规则、规则订阅属 `XY-IMPL-010` 范围外；`XY-DESIGN-004` 215 行「P0 不实现列表/编辑 UI」为历史阶段口径；规则执行/TXT 解析/词典查词归 VS-10/VS-13/VS-21，本片仅核对下游接线与回归，不将下游完备性计入 VS-09；`XY-IMPL-020 §7.3` 记录的三页签实现是既有实现事实，不对最新整合原型差异构成豁免（差异见 GAP-028）；旧构建辅助截图已注明非正式复核，最终以 host-b 当前基线构建截图为准；Android/Windows 实机、真实外网词典源、私有语料、托管 CI 受限；暂停项与移交项不变。

## VS-10 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ ef4a702`，`12_vs10_audit.md §9`）：GAP-030（`begin_retry_current` 复用过滤后标题，作用域重判）、GAP-031（`updated_at DESC` 次排序 + 启停刷新 `updated_at` 致顺序漂移）、GAP-032（历史空 pattern 运行期膨胀）、GAP-033（规则读取失败静默降级）、GAP-034（阅读页菜单缺「替换净化」手动重净入口）及 OBS-025（过滤后偏移续读漂移）、OBS-026（每次加载重编译正则）仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-030（D+B，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：刷新/重试当前章复用已过滤章节对象，作用域按过滤后标题重判导致净化结果漂移

- **修复状态（2026-12-28，第七批 P5-B1，`XY-PLAN-021 §12`）**：`current_catalog_chapter` 取目录原始章节，`begin_retry_current`/`begin_reapply_replace_filter` 均以原始章节过滤，`reapply.rs` 拆分守行数基线；`w_p5_rule_closure` 覆盖标题净化+包含作用域首次/刷新/重净一致；待真实 UI 复核。

- **关联切片/实现**：VS-10 → `crates/xy-reader-app/src/features/reader/feature.rs:522-525` `begin_retry_current`（取 `self.chapter.clone()`）；`crates/xy-reader-app/src/reader/usecases/load_chapter.rs:114-122`（`display_chapter.title = filtered.title` 返回给 Feature 成为 `self.chapter`）；`crates/xy-reader-store/src/reader/replace_filter.rs:56,90-104` `scope_matches(rule, &chapter.title)`；`apps/reader-desktop/src/bindings/reader.rs:1925-1997` `on_refresh_current_chapter`；契约 `XY-IMPL-011 §3`（包含/排除范围按章节标题判断、规则变更后重开按当前规则重算）。
- **现象与证据（探针 `host-a/vs10_probe.txt`）**：构造标题净化规则 `^第一章`→`第1章`（仅标题）+ 包含范围 `第一章` 的正文规则 `X`→`Z`。首次 `open_at` 输出 `first_open title=Some("第1章 保留") text="Z"`；随后调用 `retry_current()`（与 UI「刷新」共用 `begin_retry_current`）输出 `retry_current ok=true title=Some("第1章 保留") text="X"`。同一章节、同一规则集、同一源文本，仅因刷新/重试复用已过滤标题 `第1章 保留` 重判作用域，正文规则失效/漂移；标题本身仍正确（`LoadChapter` 用 `content.title` 原文重过滤标题）。若规则为排除范围则可能反向误命中；无标题净化时暂不触发。
- **影响**：用户在阅读页点「刷新」一次即看到净化文本回退/变化，且标题净化 + 作用域范围是常用组合（按章名净化正文）；违背 `XY-IMPL-011` 作用域语义与可重复性，P2 主路径行为缺陷。
- **修复方向（未实施）**：Feature/Host 保留目录原始 `Chapter`（未过滤）作为加载/刷新/重试输入，`display_chapter` 仅作展示/进度/标题投影；`begin_retry_current` 用原始章节对象调用 `make_chapter_task`（或 `LoadChapter` 接受独立 `scope_title` 参数始终取原始 catalog 标题）；统一首次/刷新/重试的过滤输入；新增「标题净化 + 包含/排除作用域」首次/刷新/重试输出一致集成测试；若 `self.chapter` 还需保留过滤标题给 UI，拆成 `chapter`（原始）与 `display_title` 或记录原始标题字段，避免多处误用。

### GAP-031（D+B，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：同 `sort_order` 替换规则启停/编辑改变 `updated_at`，导致生效顺序与输出改变

- **修复状态（2026-12-28，第七批 P5-B1，`XY-PLAN-021 §12`）**：`rule_store.rs` 替换规则查询改为 `sort_order ASC, created_at ASC, id ASC`；启停/编辑后顺序与链式输出不变，回归测试覆盖；待真实 UI 复核。

- **关联切片/实现**：VS-10 → `crates/xy-reader-store/src/database/stores/rule_store.rs:83-87`（`list_rules(Replace)`：`ORDER BY sort_order ASC, updated_at DESC, name ASC`）、`:305-317` `set_rule_enabled` 更新 `updated_at`、`:121-149` 更新保存刷新 `updated_at`；`apps/reader-desktop/src/bindings/rule.rs:74-99` 表单默认/重置 `sort_order=0`；`XY-IMPL-011 §3` 记录该排序；最新整合原型规则页未提供明显排序调整入口/顺序提示（另见 VS-09 GAP-028/029）。
- **现象与证据（探针 `host-a/vs10_probe.txt`）**：同一 `sort_order=0` 创建两条链式规则「甲变乙」（t=1000）、「乙变丙」（t=2000），源 `甲乙`；初始 `order_before names=["乙变丙", "甲变乙"] text="乙丙"`。仅停用再启用「甲变乙」（按刷新后真实列表重新定位，最终两条均启用）后：`order_mid_disabled names=["甲变乙", "乙变丙"]` → `order_after names=["甲变乙", "乙变丙"] enabled=[("甲变乙", true), ("乙变丙", true)] text="丙丙"`。最终启用集合相同，正文渲染从 `乙丙` 变为 `丙丙`；仅一次启停或编辑保存即可能改变链式净化结果，用户无顺序提示/无法从界面稳定预知。
- **影响**：替换净化规则常为串行链（去广告→替换→清理），默认排序全为 0 时执行顺序由入场/编辑/启停时间决定；启停本应只控制开关却改变已启用规则结果，属于功能性行为缺陷（P2）。
- **修复方向（未实施）**：改用稳定次级排序（建议 `sort_order ASC, created_at ASC, id ASC`，或产品确认的纯 `sort_order ASC, name ASC`），不使用可变 `updated_at` 参与执行顺序；列表与执行共用同一 query；启停仅更新 `is_enabled`（不改变次序），编辑保存仅在用户修改 `sort_order` 时改变顺序；如需「最近编辑优先」列表展示与执行顺序解耦；补「同 sort_order 启停/编辑输出不变」与链式规则回归测试；旧库无需迁移（仅 ORDER BY 变更），若产品需保留现有顺序展示需在发布说明注明。

### GAP-032（B+D，P2，主机 A 探针确认；旧审计 10-2 复核；待 host-b 确认）：历史/外部空 `pattern` 运行期无防护，正文逐字符插入膨胀

- **修复状态（2026-12-28，第七批 P5-B1，`XY-PLAN-021 §12`）**：`replace_filter.rs` 运行期跳过空 pattern 计入 invalid 告警并保持原文，新增空字面量/空正则不膨胀测试；写入校验不变，schema 不变；待复核。

- **关联切片/实现**：VS-10 → `crates/xy-reader-store/src/reader/replace_filter.rs:59-81`（字面量 `output_text.replace(&rule.pattern, &rule.replacement)` / `Regex::new` 空模式）；`crates/xy-reader-store/src/database/migrations/0008_create_rules.sql`（`replace_rules.pattern` 无 CHECK 约束）；`crates/xy-reader-app/src/source/usecases/save_rule.rs` 仅新写入校验 `pattern.trim().is_empty()`；`XY-AUDIT-001` 10-2。
- **现象与证据（探针 `host-a/vs10_probe.txt`）**：经 `store().save_replace_rule` 写入历史/外部空字面量 `pattern=""`（绕过 SaveRule 校验），源 `甲乙` 打开输出 `empty_literal_text="X甲X乙X" chars=5`（2 字变 5 字）；空正则 `pattern="" is_regex=true` 与空字面量共同作用输出 `literal_and_empty_regex_text="YXYAYXYBYXY"`。空字面量/空正则在每个字符边界（含首尾）插入替换串，长度约 `2N+1` 扩张；空模式若进入备份恢复/旧数据/外部导入即触发，且运行期静默无跳过/告警。
- **影响**：长章节可被膨胀数倍导致分页/内存/渲染异常，且用户数据看似合法但结果乱码；新写入路径有校验，但历史/备份数据防护缺口，P2 数据健壮性。
- **修复方向（未实施）**：`apply_replace_rules` 运行期对空 `pattern` 跳过并记录可观测告警（字面量纯空格是否允许需产品确认，建议字面量 `pattern.is_empty()` 拒绝、空白字符串保留其字面量语义或按现校验 `trim().is_empty()` 一并拒绝需统一）；`save_rule`/仓库继续拒绝空模式；若需 DB 约束按规范另立 schema 迁移计划（本轮不改 schema）；补「历史空字面量/空正则不膨胀、返回原文 + 告警」测试；备份恢复/规则导入清洗路径后续补校验（跨片另议）。

### GAP-033（D+E，P2，主机 A 静态确认；旧审计 10-1 复核；待 host-b 确认）：替换规则读取失败静默降级返回未净化正文，无日志/无状态/无错误通道

- **关联切片/实现**：VS-10 → `crates/xy-reader-store/src/reader/replace_filter.rs:30-35`（`let Ok(rules) = self.rules.list_rules(RuleKind::Replace) else { return FilteredChapterText { title: title.to_string(), text: text.to_string() }; };`）；`crates/xy-reader-model/src/reader/ports/chapter_text_filter_port.rs`（19 行，返回非 `Result`）；`XY-ENG-001 §7.3`（禁止吞异常/空 catch/继续执行无翻译）；`XY-AUDIT-001` 10-1。
- **现象与证据**：过滤读取规则表失败（DB 锁/IO/损坏行映射错误）时直接返回原文，`LoadChapter::execute` 无法知晓失败，`ReaderFeature` 无告警字段，`ReaderUi` 无提示，日志无记录；用户以为替换规则生效，实际静默未净化；与 `XY-ENG-001 §7.3` 要求（技术异常翻译/禁止吞异常）不符。静态可确认；主机 A 未做真实 DB 锁注入 UI，主机 B 可在只读前提下以代码/隔离测试复核，禁止业务改码。
- **影响**：故障不可观测/不可诊断，净化规则无声失效；与 GAP-026 错误文案安全化不同，是错误通道缺失（需架构端口小改），P2。
- **修复方向（未实施）**：`ChapterTextFilterPort::filter_chapter` 返回 `Result<FilteredChapterText, FilterError>` 或 `FilteredChapterText { warnings: Vec<FilterWarning> }`；`LoadChapter` 采用「阅读可读性降级 + 明确告警」策略（如 `filter_warning` 进入 `LoadChapterResult`/`ReaderSnapshot`，UI 显示非阻断中文提示「替换净化未生效」并结构化记录日志，不输出正文/隐私）；补规则读取失败注入测试；保持其他端口/装配接口最小改动。

### GAP-034（D/UI，P2，主机 A 源码+最新整合原型确认；待 host-b 真实 UI 复核）：阅读页缺少最新整合原型「阅读选项」的「替换净化」手动重净入口，规则修改后已加载章节无手动重净路径

- **修复状态（2026-12-28，第七批 P5-B1，`XY-PLAN-021 §12`）**：阅读菜单新增“替换净化”项与真实启用规则数副标题；`begin_reapply_replace_filter`+`reader_purify.rs` 后台重净、保留偏移、成功 toast 真实 N 条/0 条诚实提示/失败安全错误并写日志；待真实 UI 与长章性能复核。

- **关联切片/UI/原型**：VS-10 → 最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:6166-6181`「阅读选项」7 项中 `:6180`「替换净化」副标题「应用 2 条已启用净化规则，过滤广告与乱码」，`:6211-6214` `purifyReaderChapter()` toast「已应用 2 条替换净化规则，正文已重新净化」；当前 `apps/reader-desktop/ui/pages/ReaderPage.slint:909-915` 阅读菜单 6 项（换源/刷新/离线缓存/添加或移除书签/重新分段/日志），无「替换净化」；`apps/reader-desktop/src/bindings/reader.rs` 未发现净化回调，`ReaderUi` 无对应属性/回调，`ReaderFeature` 无手动重净用例；全仓搜索 `净化/purify/重新净化` 无阅读页实现；`XY-IMPL-011` 只写规则修改后重新打开生效，未覆盖最新原型阅读内手动净化。`XY-IMPL-020` 既有阅读菜单/三点菜单记录不豁免原型新增动作。
- **现象与证据**：自动替换在每次 `LoadChapter` 执行，但已加载章节/当前会话不订阅规则变更：用户到规则页改/停/删替换规则后返回，已显示正文仍是旧过滤结果；当前唯一相关入口「刷新」通过 `on_refresh_current_chapter → begin_retry_current` 重载，且触发 GAP-030；最新原型明确提供「替换净化」动作及成功 toast，原型数字 2 为演示写死，实现必须取真实启用规则数。其它原型动作（书内搜索/分享当前章/全屏阅读）归属另项，不在本片扩判。
- **影响**：不符合最新整合原型要求；用户改规则后无法在阅读页直接应用并得到反馈，易误以为规则未生效；P2 UI/交互闭环缺口。
- **修复方向（未实施）**：按最新整合原型调整/补齐阅读选项中的「替换净化」项（图标/标题/副标题/位置按原型，菜单命名与整体阅读选项结构对齐程度由产品/UI 一并确认），动态读取当前启用替换规则数并显示「应用 N 条已启用净化规则，过滤广告与乱码」（或合适空态/0 条提示）；新增 Feature 用例（例如 `reapply_replace_filter`：基于当前章节原始内容/缓存重新走 `LoadChapter` 过滤与排版，保留当前章节与偏移按过滤后长度 clamp，成功 toast「已应用 N 条替换净化规则，正文已重新净化」，0 条/过滤失败给诚实提示并记日志）；补 `ReaderUi` 属性/回调与 `bindings/reader.rs` 绑定；更新 `XY-IMPL-020`/UI 文档与测试；真实 UI 1280×800 与 720×520 截图交 host-b；保持纸墨 `Theme.*` token 与最新原型，`app.slint` 742 行 ≤760，修复优先新增 ≤400 行模块，不继续膨胀 `ReaderPage.slint`（1489 行）/`bindings/reader.rs`（2170 行）。

### VS-10 观察项

- **OBS-025（续读偏移口径，产品确认，非新增 D）**：进度保存过滤后字符偏移（`LoadChapter::execute` clamp 到过滤后 `content.char_len()`、`save_progress` 存 `reader.offset`），原始缓存未过滤。探针 `filtered offset=4 char_at_offset='B' text="AAAABBBB"` → 停用规则重开后 `resume offset=4 char_at_offset='A' text="广告AAAABBBB"`。`XY-IMPL-011 §3` 已声明「按过滤后长度 clamp」，文档内行为一致；但用户启停/修改删除类规则后可能续读位置漂移，建议产品确认接受或后续规划过滤/原文偏移映射并更新 `XY-SPEC` 契约，不混入本轮修复。
- **OBS-026（性能，P3，旧审计 10-3 复核）**：`ReplaceRuleTextFilter::filter_chapter` 每次章节加载对每条启用规则重新 `Regex::new`（主表达式 + 包含范围 + 排除范围最多 3 次编译），无缓存/指纹复用；`i_rule_application` 功能通过但长章节/多规则存在可避免 CPU 开销。建议后续按规则 `id+updated_at`/内容指纹缓存已编译正则（设上限、注意 GAP-031 顺序），不与本轮行为修复混提。
- **OBS-022（沿用 VS-09 登记）**：`timeout_ms` 模型/表单/校验/存储存在但 `ReplaceRuleTextFilter` 未消费；Rust `regex` 线性时间；是否移除展示或接执行器超时待产品确认，不重复编号。
- **C 边界（不判 D）**：`XY-IMPL-011 §5` 明确替换净化只作用阅读章节标题/正文，不含书源搜索/发现字段与订阅文章；TXT 目录规则应用归 VS-13，词典规则应用归 VS-21；Legado 替换规则导入导出、规则调试/正则测试器、高亮标签、规则订阅不在本片；`XY-IMPL-011` 旧路径 `apps/reader-slice` 属历史写作文档漂移提示，不记缺陷；最新整合原型阅读选项的分享/全屏/书内搜索等其它动作不归本片；无 schema/依赖改动；OBS-003/OBS-004②/GAP-004 暂停未动，GAP-012 移交 VS-16，OBS-005/006/007 未纳入。

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ 3c05f0f`，`13_vs11_audit.md §9`）：GAP-035（8 项换源选项仅会话位掩码，`SwitchBookSource::execute` 不接收 options）、GAP-036（`CHECK_AUTHOR`/`LOAD_DETAIL` 未读取，仅成功换源写日志）、GAP-037（`on_switch_verify_tick` 520ms 本地计时按 `chapter_count` 判可用/失败）、GAP-038（Feature/Binder 错误直出 `invalid input:`/`book not found:` 与 `{error}`）、GAP-039（换源路径无缓存清理，旧 `chapter_id` 孤儿，删除已下载章节无后端）及 OBS-027（详情失败静默丢弃/目录失败记 0）、OBS-028（失败旧消息残留）仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-035（D/UI，P2，主机 A 源码+最新整合原型确认；待 host-b 真实 UI 复核）：换源选项 8 项仅 UI 会话位掩码，不传后端、无持久化、toast 虚假生效

- **关联切片/实现**：VS-11 → `apps/reader-desktop/src/app_state.rs:98-99`（`book_switch_options`/`book_switch_menu_options`）；`apps/reader-desktop/src/main.rs:135-136`（初始 `11/95`）；`apps/reader-desktop/src/bindings/book_switch.rs:453-470` `on_confirm_switch_options`；`crates/xy-reader-app/src/library/usecases/switch_book_source.rs:36` `execute(book_id, detail_key, now_ms)`；`crates/xy-reader-store/src/database/stores/book_store.rs:83-105,200-241`；`crates/xy-reader-model/src/library/book.rs`；契约 `XY-DESIGN-006 §4.4/§4.9`（8 项默认 95；§4.9 会话级 UI 状态「后续后端接线」）；最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:6038-6052 / 7348-7362`。
- **现象与证据（源码 + 静态）**：换源弹层齿轮「换源选项」呈现 8 项圆形勾选（阅读进度/分组和排序/自定义封面/分类与标签/备注和自定义简介/作者/阅读设置/删除已下载章节，默认 95=6 项），取消/确定与底部说明完整；确定时 `on_confirm_switch_options` 仅执行 `options & 0xFF` 写回 `AppState.book_switch_options`，设置 toast「换源选项已保存 · 已启用 N 项」，没有 Host/Core 调用、没有 `record_reader_log`，退出重开恢复默认。`SwitchBookSource::execute` 不接收 options；实际切换始终执行固定语义：保留阅读进度（匹配标题否则 clamp 末章）、保留分组关系与 `manual_order`、目标详情有封面/简介则覆盖 `cover_url/intro`、始终覆盖非空 `author/book_type`、不清理章节缓存；`Book` 模型无自定义封面/分类标签/备注/每书阅读设置字段，因此自定义封面、分类与标签、备注和自定义简介、作者、阅读设置、删除已下载章节共 6 项无对应后端实现路径（默认 95 下的部分保留效果只是既有固定行为，不能随选项关闭/切换）。
- **影响**：用户勾选/取消选项并看到成功 toast，会误以为换源行为已按选项执行；实际作者/封面/简介等覆盖与否不可控、选项退出即丢失；属于 UI 改造未接后端的典型假闭环，P2。
- **修复方向（未实施）**：在 Model/App 定义 `SwitchOptions`（8 位，与 UI 一一对应，默认 95），Binder 把确认后的选项传 Feature→`SwitchBookSource::execute`；逐项落地：①阅读进度关则不保留偏移/按新目录合理落点；②分组和排序关则重置/不保留 `manual_order`；③自定义封面保留既有自定义封面或目标封面；④分类与标签需模型/存储持久化并保留；⑤备注和自定义简介需模型/存储持久化并按策略保留/覆盖；⑥作者默认不勾选=不覆盖，勾选才合并/采用目标；⑦阅读设置沿用当前每书版式（无字段则补模型/表，schema 变更另立规范/计划）；⑧删除已下载章节执行缓存/下载记录清理（联动 GAP-039）。选项按产品确认持久化策略（会话或落库）并写日志；补 `SwitchOptions` 全项开/关对照集成测试；同步 `XY-IMPL-012/044`、`XY-DESIGN-006 §4.9` 与原型说明；若短期未接后端，toast 必须改为诚实提示（不得声称已保存生效），但本轮目标为接后端。

### GAP-036（D/UI+E，P2，主机 A 源码确认；待 host-b 真实 UI 复核）：顶部 `⋮` 菜单「校验作者」「加载详情」无实际行为，菜单与换源选项切换不写阅读日志

- **关联切片/实现**：VS-11 → `apps/reader-desktop/src/bindings/book_switch.rs:9-12`（`MENU_CHECK_AUTHOR=1/MENU_LOAD_DETAIL=2/MENU_LOAD_CATALOG=4/MENU_SHOW_MORE=8`）、`:148-171`（仅消费 `SHOW_MORE`/`LOAD_CATALOG` 控制卡片附加行/共 N 章显示）、`:395-418` `on_toggle_switch_menu_option`（只翻转位并重投影）、`:453-470` `on_confirm_switch_options`（无日志）；`:846` 仅换源成功写 `record_reader_log`；`find_book_source_candidates.rs:30-46` 始终 `load_book_detail` 并对每条 `fetch_chapters`；契约 `XY-DESIGN-006 §4.3`「校验作者（校验时校验作者信息，原型记录选项并写入日志）」「加载详情（原型记录选项并写入日志）」「每次切换写入阅读日志」；原型 `:5947 / :7286` 顶部菜单、`:6038 / :7348` 打开选项写 `pushReaderLog('换源', '打开换源选项')`、`:6066` 保存选项写日志。
- **现象与证据（源码 + 静态）**：`MENU_CHECK_AUTHOR` 与 `MENU_LOAD_DETAIL` 在 `book_switch.rs` 仅出现在常量与掩码翻转，从未作为条件参与候选加载、校验或切换；候选列表始终全量加载详情并抓取目录，用户无法通过关闭「加载详情」减少详情请求，也无法通过开启「校验作者」触发作者校验；`LOAD_CATALOG` 只是把已预取的 `chapter_count` 显示为「共 N 章」，不是按开关加载目录。`on_toggle_switch_menu_option` 不调用 `record_reader_log`；`on_confirm_switch_options` 只 toast 不写日志；与 `XY-DESIGN-006 §4.3` 明确要求不符。`SHOW_MORE` 仅展示层、行为符合文档（关闭隐藏附加行）。
- **影响**：用户认为菜单项控制真实候选加载/作者校验并留下阅读日志，实际无行为也无日志，后续无法审计换源/选项变更；P2 UI+文档偏差。
- **修复方向（未实施）**：定义 `CandidateLoadOptions { check_author, load_detail, load_catalog, show_more }` 并经 Binder→`BookSwitchFeature`→`FindBookSourceCandidates` 传递：`load_detail=false` 时以搜索结果轻量构建候选（不得伪造封面/简介），开启时加载详情；`load_catalog=false` 时跳过 `fetch_chapters` 并显示未知/N（不得伪造章数），开启时拉取真实目录计数；`check_author` 决定校验/换源前是否比较作者并输出不一致提示/状态；每次菜单切换、选项打开/确认补 `record_reader_log("换源", …)`（记录开关名与状态，不含敏感信息）；补菜单项开/关行为单测与 UI 快照回归。

### GAP-037（D，P2，主机 A 源码确认；待 host-b 真实 UI 复核）：换源逐条校验/进度/暂停为本地 520ms 计时模拟，无后端校验接口与真实失败原因

- **关联切片/实现**：VS-11 → `apps/reader-desktop/src/bindings/book_switch.rs` `on_tick` 约 `:657-744`；`bindings/book_switch.rs:148-171`（候选状态条基于 `chapter_count`）；`crates/xy-reader-app/src/features/book_switch/feature.rs`（无校验用例）；`crates/xy-reader-app/src/library/usecases/find_book_source_candidates.rs:30-46`；`XY-IMPL-044` §4/§6（已登记当前校验以 `chapter_count > 0` 判可用、不含 Core/Data 新能力）；`XY-DESIGN-006 §4.9`。
- **现象与证据（源码 + 静态）**：点换源顶栏 `↻` 后本地定时器每 520ms 推进一条：把 `chapter_count > 0` 的候选标「可用」、`==0` 标「校验失败」并累加计数，全部结束后 toast「书源校验完成 · N 个可用」；过程中不调用任何后端/网络校验（不重新拉详情/目录、不校验作者），`⏸` 只暂停本地定时器，退出重开重置；`FindBookSourceCandidates` 本身对详情失败的候选直接 `continue` 丢弃（OBS-027），连「校验失败」卡片都不出现；目录抓取失败被 `unwrap_or(0)` 吞成 0 章且无失败原因。`XY-IMPL-044` 记录了该轻量边界，但 UI/文案将本地枚举呈现为真实逐条校验。
- **影响**：用户在大批候选上等待 520ms/条的「校验」实际只是重放初次加载的章数，无法发现已失效/作者不符/目录失败的候选，失败原因不可见；属于后端能力缺口（P2）。
- **修复方向（未实施）**：新增后端校验用例/端口（如 `VerifySwitchCandidates`：入参 `detail_key` 列表 + `check_author`，每候选重新 `load_book_detail`/按需 `fetch_chapters`/作者比较，输出 `可用/校验失败/原因/章数/耗时`，支持取消/暂停与单条事件回调）；Binder 订阅任务事件实时更新状态而非本地计时器；详情/目录失败候选保留并显示安全中文原因（与 OBS-027 同批）；离线/夹具/受限时明确提示「未联网校验」，不得伪装已校验；补后端校验集成测试（成功/0 章/详情失败/取消）与宽窄屏 UI 复核。

### GAP-038（D+E，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：换源错误文案直出英文前缀/detail_key，未走安全中文映射

- **关联切片/实现**：VS-11 → `crates/xy-reader-app/src/features/book_switch/feature.rs`（`error.user_message()`）；`apps/reader-desktop/src/bindings/book_switch.rs:194`（`switch_error` 直投影 `snapshot.error`）、`:801`（`prepare_switch` 失败 `error.user_message()`）、`:850`（结束旧会话失败 `format!("换源成功，但结束旧阅读会话失败：{error}")`）、`:862-865`（打开新目录失败 `format!("换源成功，但打开新目录失败：{error}")`）；`crates/xy-reader-model/src/error.rs:36-41`（`user_message` 仅 `SourceFailed` 走结构化安全文案，其余 `other.to_string()`）；`apps/reader-desktop/src/shared/error_text.rs` 已有 `safe_error_text` 基础未用于换源；`XY-ENG-001 §7.3`。
- **现象与证据（探针 `host-a/vs11_probe.txt`）**：打开候选后调用非法目标：`same_err_display="invalid input: 目标书源与当前书源相同"`、`snapshot_error=Some("invalid input: 目标书源与当前书源相同")`；缺失目标：`missing_err_display="book not found: missing-source"`、`snapshot_error=Some("book not found: missing-source")`，detail_key 原样进入 UI 错误条；`apply_book_switch_snapshot` 把 `snapshot.error` 原样投影 `switch_error`。Binder 打开新目录/结束旧会话失败还直接拼接 `{error}` Display，可能带 `chapter content unavailable:`/`storage error:` 等技术细节。
- **影响**：最终用户看到英文错误前缀与内部 detail_key/UUID，违背 `XY-ENG-001 §7.3` 技术异常翻译与安全提示要求；与 GAP-011/014/016/019/024/026 同族，P2。
- **修复方向（未实施）**：`BookSwitchFeature` 的 `load_candidates/prepare_switch/switch_to` 错误统一经 `safe_error_text`（或 `UserFacingError` 映射）转安全中文：`InvalidInput` 保留合适业务中文但去掉 `invalid input:` 前缀，`BookNotFound`→「目标书源不存在或已失效」，`Storage`→「换源失败，请稍后重试」，不暴露 detail_key/UUID/底层错误；Binder `:801/:850/:862` 同样走安全映射与统一前缀（「换源失败」「换源成功，但重新载入新目录失败，请稍后重试」等），保留结构化日志；补 Feature/Binder 错误文案单测（同源/缺失/打开新目录/结束会话失败）。

### GAP-039（B+D，P2，主机 A 探针确认；待 host-b 真实 UI/DB 复核）：换源后旧章节缓存成孤儿，且「删除已下载章节」选项无后端清理

- **关联切片/实现**：VS-11 → `crates/xy-reader-store/src/database/migrations/0001_reader_slice_baseline.sql:103-120`（`content_cache_entries` 的 `book_id/chapter_id` 无外键）；`crates/xy-reader-store/src/database/stores/book_store.rs:83-105` `replace_book_with_chapters`（只 upsert 书/目录/进度/书签，不删缓存）；`crates/xy-reader-app/src/library/usecases/switch_book_source.rs:115`；`XY-DESIGN-006 §4.4`「删除已下载章节：切换书源时清除已缓存章节」。
- **现象与证据（探针 `host-a/vs11_probe.txt`）**：旧源打开章节产生缓存：`cache_before count=1 items=[(Some("<book-id>"), Some("<old-chapter-id>"), "chapter")]`；换源成功后 `old_chapter_exists=false cache_count=1 orphan_chapter_id_in_cache=true`，缓存行仍带原 `book_id` 与已删除旧章节 ID；主链路 `j_book_switch` 未断言缓存，故既有 2/0 未覆盖。换源选项「删除已下载章节」默认未勾选，勾选由 UI 位掩码保存但 `SwitchBookSource`/Store 无清理路径（与 GAP-035 联动）。
- **影响**：缓存统计/存储占用包含无法再命中的孤儿章节，长期换源会累积无效缓存；用户勾选「删除已下载章节」无法清缓存；P2 数据卫生/选项闭环。
- **修复方向（未实施）**：在换源事务内（或同事务扩展）按 `book_id` 删除/清理旧目录不再引用的 `content_cache_entries`（如 `DELETE FROM content_cache_entries WHERE book_id=? AND chapter_id NOT IN (new ids)`，或先读取再按旧章节 ID 删除），确保换源后无孤儿；按 `SwitchOptions.delete_cached` 勾选时执行该书画缓存/下载记录全清并返回清理计数（不勾选时至少清理不可复用旧章 ID，具体保留策略由产品确认）；补集成测试（先缓存旧章→换源→断言无孤儿/计数正确；勾选删除→清零；分组/书签/进度不受影响）；如涉及 schema 外键/级联另立迁移计划（本轮只读不改）。

### VS-11 观察项

- **OBS-027（候选详情失败静默丢弃/目录失败记 0 无原因，P3）**：`crates/xy-reader-app/src/library/usecases/find_book_source_candidates.rs:30-32` `let Ok(detail) = self.discovery.load_book_detail(...) else { continue; };` 使详情失败候选从列表完全消失（无失败卡/日志/原因）；`:44-46` `fetch_chapters(...).unwrap_or(0)` 吞掉目录错误只记 0 章，UI 只能显示校验失败/0 章且无原因。建议候选保留失败态与安全原因、结构化记录日志，随 GAP-037 后端校验同批。
- **OBS-028（切换失败后旧 `正在切换书源…` 与错误并存，P3）**：`BookSwitchFeature` 切换失败只写 `last_error` 不清 `message`；探针 `snapshot_message=Some("正在切换书源…") snapshot_error=Some("invalid input: 目标书源与当前书源相同")`，`apply_book_switch_snapshot` 同时投影 `switch_message`/`switch_error` 到状态条/错误条，失败后 UI 可能同时显示进行中文案与错误（同 OBS-021 规则旧成功条与错误并存）。建议失败分支清空 progress message 或状态条按错误优先互斥，随 GAP-038 清理。
- **C 边界（不判 D）**：`XY-IMPL-012` 旧路径 `apps/reader-slice` 属历史写作文档漂移，不记缺陷；`XY-IMPL-044` 明确单源 `⋮` 置顶/禁用/详情为占位、候选不显示最新章节/匹配章节/字数/失败原因、分组筛选为会话级本地状态；`XY-DESIGN-006 §4.9` 已登记换源选项/菜单勾选/校验进度为会话级 UI 状态与后续后端接线，本片按本轮 UI 后端闭环口径仍登记 GAP-035～037/039 供用户确认修复批次；`OBS-003/OBS-004②/GAP-004` 暂停未动，`OBS-005/006/007` 未纳入，`GAP-012` 移交 VS-16。

## VS-12 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ 784de40`，`14_vs12_audit.md §9`）：GAP-040（原型「移出保留本地文件/阅读进度缓存」vs `DeleteShelfBook` 硬删级联进度书签 + 删除后缓存孤儿）、GAP-041（query 非空时「收起」仅关 search-open 无效）、GAP-042（`can-drag`/`DropArea` 未排除 pinned，置顶卡可拖拽/作落点并报 `invalid input:`）、GAP-043（`clean_error_text` 剥前缀后仍直出内部 ID/裸 `{error}`）、GAP-044（删除确认覆盖层缺满卡 `TouchArea` 拦截）、GAP-045（空态仅按 query 判断，空自定义分组仍显示全局空态），及 OBS-029（菜单/管理弹层原型差异）、OBS-030（置顶标记重复）均仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI/DB 待大内存集中补证。

### GAP-040（D+UI+E，P2，主机 A 探针确认；待 host-b 真实 UI/DB 复核）：最新原型「移出书架保留本地文件/进度缓存」与当前硬删级联进度书签冲突，且删除后章节缓存成孤儿

- **关联切片/实现**：VS-12 → 最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3615`「管理书架顺序与书籍去留；移出书架不会删除本地文件或阅读进度缓存。」、`:3626` toast「已将《…》移出书架」；`apps/reader-desktop/src/bindings/bookshelf.rs:556-600`（提示「已从书架删除该书，相关进度与书签已清理」）；`crates/xy-reader-app/src/library/usecases/delete_shelf_book.rs:20`；`crates/xy-reader-store/src/database/stores/book_store.rs:127-134` `DELETE FROM books WHERE id=?`；迁移 FK：`0001_reader_slice_baseline.sql` chapters/read_progress/bookmarks、`0004_create_book_groups.sql` book_group_members、`0009_create_local_books.sql` local_book_files 级联，`0010_create_cache_entries.sql` 无外键；`XY-DESIGN-004 §1.2`（首版可先做删除/置顶）、`XY-IMPL-013 §1/§3`（删除级联清理）。
- **现象与证据（探针 `host-a/vs12_probe.txt`）**：打开书后自动缓存 1 条 + 探针手工缓存 1 条 → `before_delete ... cache_count=2`；调用 `delete_book` 返回 true 后：`after_delete cache_count=2 entries=[(Some("<旧 book-id>"), Some("<旧 chapter-id>"), "chapter"), …]`、`blob_exists=true`、`progress_exists=false`、`bookmarks=0`、`book_exists=false`、`chapters=0`。即进度/书签/目录/分组成员/本地书关系行被级联清除，实际本地文件仍在磁盘，而 `content_cache_entries` 两行与 blob 仍持旧 `book_id/chapter_id` 成为孤儿；Toast 明确称清理进度书签。`k_bookshelf_management` 2/0 锁定的是该硬删语义，未覆盖缓存清理或原型“移出保留进度”。
- **影响**：最新整合原型与实现/`XY-DESIGN-004` 旧口径三方冲突；若按原型，当前会在用户无预期下清空进度/书签及本地书关系（虽然确认弹窗有提示）；若按硬删，长期删书会累积不可命中的缓存孤儿并占用空间；P2 语义/数据卫生缺口，修复前必须产品定夺口径。
- **修复方向（未实施）**：**方案 A（对齐最新原型「移出书架」）**：在 Model/Store 增书架成员状态（或软移除字段/表，schema 变更另立迁移计划），移出只解除书架展示关系，保留 `books`、`read_progress`、`bookmarks`、`local_book_files` 关系与本地文件/缓存，可重新加入并恢复进度；确认弹窗/Toast/文档改为“移出书架”，补移出→重加/重启/备份/进度恢复测试。**方案 B（保留硬删语义）**：修订最新原型/设计文档为“删除书籍并清进度书签”；在删除用例/事务中同步删除该书 `content_cache_entries` 与对应 blob（或删除后尽力清理并记录日志），验证无孤儿/缓存统计与备份一致；补缓存清理测试。无论哪案都同步 `XY-DESIGN-004`、`XY-IMPL-013`、确认/Toast 文案与 k/p 集成测试；若涉及新字段/表，按 `XY-ARCH-005` schema 变更流程另立计划，本轮只读不改。

### GAP-041（D+UI，P2，主机 A 源码确认；待 host-b 真实 UI 复核）：书架搜索关键词非空时点击「收起」只设 `search-open=false`，搜索行与过滤仍保持，按钮显示无响应

- **关联切片/实现**：VS-12 → `apps/reader-desktop/ui/pages/BookshelfPage.slint:451-466`（`visible: (root.search-open || root.query != "") && !root.selection-mode;`，`:464` 收起按钮 `clicked => { root.search-open = false; }`）；`apps/reader-desktop/ui/page_ui.slint:31` `shelf-query`；`apps/reader-desktop/src/bindings/bookshelf.rs:98-151,601-612` `filter_shelf`/`refresh_shelf_view`。
- **现象与证据（源码）**：用户展开搜索输入「斗破」→ 过滤生效；点击「收起」后仅 `search-open=false`，因 `query != ""` 仍满足可见条件，搜索行继续显示且过滤保持，界面没有清空关键词按钮，点击收起看似无响应。导航离开再返回书架时 `ShelfUi.shelf-query` 仍在（`app_state` 持久会话），也会保持展开；`XY-IMPL-022 §1` 仅登记顶部保留筛选，未定义收起语义。
- **影响**：常见“搜索完收起看全量”操作无法完成，只能逐字删除关键词；UI 文案与控制逻辑不一致，P2。
- **修复方向（未实施）**：收起按钮执行清空关键词（`query = ""` + `filter-shelf` 重载完整书架）并设 `search-open=false`；或让可见性仅绑定 `search-open`，收起时暂存/清空 query 并显示可恢复“搜索已收起”提示（推荐简单明确：清空并重载）；`BookshelfPage.slint` 内可用现有 callback，无需新后端；补宽/窄屏 1280×800/720×520 真实 UI 回归：输入关键词→结果收敛→收起→行消失且全量恢复；再展开/清空/空结果正常。

### GAP-042（D+UI，P2，主机 A 探针+源码确认；待 host-b 真实 UI 复核）：置顶卡片仍可被拖拽/作为拖放目标，触发后端非法排序错误并显示 `invalid input:` 前缀

- **关联切片/实现**：VS-12/VS-17 叠加交互 → `apps/reader-desktop/ui/pages/BookshelfPage.slint:156-180,558`（`can-drag: root.can-drag && !root.selection-mode`，`DropArea` 默认 `can-drop`）；`apps/reader-desktop/src/bindings/bookshelf.rs:917-960`；`crates/xy-reader-app/src/features/bookshelf/feature.rs:383-438`；`reorder_shelf_books.rs`；`p_bookshelf_groups::drag_reorder...`。
- **现象与证据（探针 `host-a/vs12_probe.txt` + 源码）**：`root.can-drag` 只按非选择/无搜索/至少一本非置顶书判断，不按单卡 `book.pinned` 判断；只要有普通书，置顶卡的 `DragArea` 可用、`DropArea` 也可接收。拖拽置顶卡 → Feature 返回 `Err("invalid input: 置顶书籍不可拖拽跨区排序")`；拖普通书到置顶卡 → `Err("invalid input: 拖拽目标不可为置顶书籍")`；Binder `format!("排序未生效：{error}")` 直接把英文前缀送到 `shelf-error`。`p_bookshelf_groups` 5/0 只断言 Feature 拒绝且顺序不变，没有 UI 禁用断言。
- **影响**：用户可以在 UI 上做必然失败的拖拽并看到技术错误，交互与“置顶不可跨区拖拽”规则不一致；跨切片但当前书架页可见，P2。
- **修复方向（未实施）**：`ShelfBookCard` 对每本 `can-drag: root.can-drag && !book.pinned`；`DropArea.can-drop(event)` 在 `book.pinned` 时返回 `DragAction.none`（或按 Slint 能力禁用落点），避免触发必然失败；Binder 错误统一经 `safe_error_text(&error, "排序失败，请重试")` 并写日志（与 GAP-043 同改）；补真实 UI：置顶卡不可拖起、拖到置顶卡无落点/无错误条、普通区间拖拽仍持久化；Feature 拒绝测试保持。

### GAP-043（D+E，P2，主机 A 探针+源码确认；待 host-b 真实 UI 复核）：书架操作错误文案直出英文前缀/内部 ID/底层细节，未统一 `safe_error_text`

- **关联切片/实现**：VS-12 → `apps/reader-desktop/src/bindings/bookshelf.rs:12-33`（`clean_error_text` 仅剥 `invalid input:`/`book not found:` 等前缀，不隐藏内部 ID/存储细节）、`:434`（`打开书籍失败：{error}`）、`:575-598`（删除错误）、`:641-668`（批量错误）、`:917-960`（`排序未生效：{error}`）、`:1023-1062`（换源 `clean_error_text(snapshot.error)`）、`:1125-1127`（信息错误）；`crates/xy-reader-app/src/features/bookshelf/feature.rs:92-95`（`operation_error=error.user_message()`）；`shared/error_text.rs`（`safe_error_text` 已有但书架未用）；`XY-ENG-001 §7.3`。
- **现象与证据（探针 `host-a/vs12_probe.txt`）**：`missing_pin_display=Err("book not found: missing-vs12")`、`missing_pin_user_message=Err("book not found: missing-vs12")`；`empty_delete_display=Err("invalid input: 书籍 ID 不能为空")`；`drag_pinned_source_err_display=Err("invalid input: 置顶书籍不可拖拽跨区排序")`、`drag_pinned_target_err_display=Err("invalid input: 拖拽目标不可为置顶书籍")`、Feature `operation_error` 保留英文前缀。Binder `clean_error_text("book not found: missing-vs12")` 输出 `missing-vs12` 内部 ID；打开书籍失败、返回书架保存/结束会话失败直接拼 `{error}`，换源失败用 `clean_error_text` 仍可含底层存储文本；与 GAP-019/024/026/038 同族。
- **影响**：用户看到英文前缀、内部 book_id 或存储错误细节，违背错误信息面向用户、技术细节只记日志要求；P2 文案/安全一致性缺口。
- **修复方向（未实施）**：`BookshelfFeature`/Binder 所有用户可见错误改经 `safe_error_text`（动作级中文兜底：置顶失败/删除失败/批量删除失败/分组操作失败/打开书籍失败/排序失败/换源失败/信息读取失败），对安全中文 `InvalidInput` 保留、`BookNotFound`→「书籍不存在，请刷新后重试」、`Storage`/其他→固定动作中文并 `eprintln!`/结构化日志；不得展示内部 ID、`invalid input:`、`book not found:`、SQL/URL/UUID；补错误文案单测：缺失置顶不得含 `missing-vs12`、空 ID、拖拽、存储失败模拟；与安全错误统一批次（GAP-011/014/016/019/024/026/038）合并推进更佳。

### GAP-044（D+UI，P2，主机 A 源码静态确认；待 host-b 真实 UI 复核）：删除二次确认遮罩仅有按钮可拦截指针，文字/空白点击可能穿透底层卡片触发打开书籍或拖拽

- **关联切片/实现**：VS-12 → `apps/reader-desktop/ui/pages/BookshelfPage.slint:156-180`（卡片底层 `DragArea`/`TouchArea`）、`:299-315`（`if root.confirming : Rectangle { VerticalLayout { Text...; PaperButton 确认删除/取消 } }` 无 `TouchArea` 拦截）；`apps/reader-desktop/src/bindings/bookshelf.rs:556-598`。
- **现象与证据（源码静态）**：确认覆盖层 `Rectangle` 本身不消费 Slint 指针事件，只有两个 `PaperButton` 内部 `TouchArea` 可点；若用户点击遮罩上的提示文字/空白区域，命中测试继续落到同一卡片下层 `DragArea`/`TouchArea`，可能触发 `open-book`（打开书籍）或启动拖拽，而 `confirm-delete-index` 仍保留；属潜在误操作/确认态失稳。主机 A 无当前基线桌面真实 UI，需 host-b 在 1280×800/720×520 按隔离数据目录点击「确认删除」框文字/空白区复现；同时顺带核对 `move-menu-open`/`info-visible`/`switch-open` 遮罩是否存在同类穿透（VS-17 范围）。
- **影响**：用户在确认删除时可能误开书籍/触发拖拽，干扰确认流程；P2 UI 交互缺陷（若真实 UI 复现则确认）。
- **修复方向（未实施）**：在确认遮罩最上层加覆盖整卡的 `TouchArea` 消费点击（`clicked => { root.cancel-delete(); }` 或仅 `mouse-cursor: default` 不关闭，按产品定；至少阻止穿透），按钮保持更上层；移动/信息/换源全屏遮罩同样加满屏拦截/点外关闭逻辑；补真实 UI 回归：确认态点文字/空白不打开书籍、不拖拽，点取消/确认行为正确，移动/信息遮罩点外不穿透卡片。

### GAP-045（D+UI，P2，主机 A 源码+最新原型确认；待 host-b 真实 UI 复核）：空自定义/默认分组仍套用全局「书架还没有书」空态文案与引导

- **关联切片/实现**：VS-12 → `apps/reader-desktop/ui/pages/BookshelfPage.slint:512-539`（`text: root.query == "" ? "书架还没有书" : "没有匹配的书籍"`，说明固定“从发现添加书籍，或通过右上角菜单导入本地文件。”，按钮“去发现”）；最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3536-3538`（分组空态“这个分组还没有书 / 切换分组，或从右上角菜单导入本地书籍 / 添加分组”）；`apps/reader-desktop/src/bindings/bookshelf.rs:153-229` 已投影 `active_group_label`/`shelf_active_code`。
- **现象与证据（源码+原型）**：用户新建空分组（如“待读”）并切到该分组，`query==""`，页面仍显示标题“书架还没有书”及“从发现添加书籍…”引导，暗示整个书架为空、建议去发现添加，而不是说明当前分组为空并提供切换分组/添加分组入口；若自定义分组为空但书架实际有其他书，错误引导更明显。搜索无结果时保持“没有匹配的书籍”正确。
- **影响**：空分组状态说明与实际不符，偏离最新整合原型；P2 UI 文案/状态投影缺口。
- **修复方向（未实施）**：Binder/UI 按 `query != ""`（无结果）、当前分组非 All/Default 且列表空（分组空态）、全部为空（书架空态）三分支投影标题/说明/按钮；分组空态对齐原型“这个分组还没有书 / 切换分组，或从右上角菜单导入本地书籍 / 添加分组”，保留真实分组管理/导入入口回调不伪造；补 Binder 投影/UI 状态测试与宽/窄屏真实截图。

### VS-12 观察项

- **OBS-029（原型菜单/管理弹层差异，P3，已登记边界）**：最新整合原型书架更多菜单为「列表视图、排序：最近阅读、分组管理、书架管理、导入导出、添加本地书籍」（`ui-prototype-paper-ink-integrated-v1.html:2107-2113`），书架管理为弹层列表（行内置顶/移出）；当前菜单为「分组管理、书架管理（提示：批量移动/删除）、导入 / URL、书源管理、规则中心」（`BookshelfPage.slint:585-615`），书架管理实际进入选择模式，未见列表视图/排序/导入导出/本地书入口。`XY-IMPL-022 §7` 明确 M2 布局设置归 P2 不在 VS-17，`XY-IMPL-046` 保留选择/批量/分组/导入-URL；导入导出/本地书归 VS-15/VS-13。建议在 `XY-IMPL-022` 增加当前菜单↔原型菜单映射，产品确认后续 UI 补全批次；不按假闭环判 D。
- **OBS-030（置顶标记重复/实现记录滞后，P3）**：`BookshelfPage.slint:258-266` 置顶时作者行追加 `· 已置顶`，`bindings/bookshelf.rs` 投影 `subtitle` 又前缀 `已置顶 · `，封面内还有“置顶”徽标，同一卡片最多三处置顶提示；建议仅保留一处文字 + 封面徽标。另 `XY-IMPL-022 §1/§6` 仍描述卡片新增「信息」按钮/完整按钮，Phase 2 后卡片表面按钮已移除、操作在右键菜单/遮罩，属文档滞后，随文档同步补注记。
- **C 边界（不判 D）**：`XY-IMPL-013` 旧路径 `Core/Data/Platform/Feature/Host/UI` 与当年 51 passed 为历史写法；`XY-IMPL-046 §2/§4` 明确 `ShelfBookItem` 不新增伪造进度/状态/最新章字段；`XY-IMPL-022 §7` 私密书架/系列/批量下载/导入导出/WebDAV/多端同步范围外；本地导入/添加 URL 归 VS-13、导入导出/备份归 VS-15/VS-06、分组/选择/拖拽/信息/书架换源归 VS-17（GAP-042/044 跨切片建议随 VS-17 批次收口）；VS-11 GAP-035～039 不在本片重复编号；OBS-003/OBS-004②/GAP-004 暂停未动，OBS-005/006/007 未纳入，GAP-012 移交 VS-16。

## VS-13 新增缺口与观察项（主机 A 初检，2026-12-27；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ 05016bd`，`15_vs13_audit.md §9`）：GAP-046（导入 TXT/添加 URL 仍在 Slint UI 回调同步执行，无 AsyncTasks/loading/禁用）、GAP-047（错误直出 `invalid input:`/`chapter content unavailable:`/OS 错误/示例 URL）、GAP-048（失败不清旧成功条，双条并存）、GAP-049（URL 重复添加更新目录未重定位旧进度/书签，`chapter_id` 被置空）、GAP-050（`is_volume` 卷条被当普通章可打开空白页/计入总数/参与前后章）、GAP-051（路径未规范化导致同文件变体重复建书）、GAP-052（菜单「导入 / URL」+独立页偏离原型「添加本地书籍」模态与关闭+toast）、GAP-053（导入未按原型优先归「文学」分组）及 OBS-031/032 均仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-046（D+E，P1，主机 A 源码确认；待 host-b 真实 UI/耗时复核）：导入本地 TXT 与添加 URL 在 Slint UI 回调同步执行，未走 AsyncTasks，存在 UI 线程阻塞

- **修复状态（2026-12-28，第五批 P4，`XY-PLAN-021 §10`）**：已实现后台任务/代次/导入 busy/提交失败安全错误回退与页面禁用；待大内存与真实 UI 耗时/竞态复核，不宣称关闭。

- **关联切片/实现**：VS-13 → `apps/reader-desktop/src/bindings/import_book.rs:43-79`（`on_import_local_txt` 同步 `host.import_mut().import_txt`；`on_add_book_url` 同步 `add_by_url`）；`crates/xy-reader-app/src/search/usecases/add_book_by_url.rs:35-57`（同步发现源）；`crates/xy-reader-app/src/library/usecases/import_local_txt_book.rs:68,164-202`（每条规则一次完整解析）；`crates/xy-reader-local/src/local_txt.rs:35-47,142-161`（每次整本 `std::fs::read`+解码）；`XY-ARCH-008 §5.2` 要求抓取/解析/导入/备份等长耗时任务不在 UI 线程执行；对照 `bindings/bookshelf.rs`/`search.rs`/`reader.rs` 已使用 `AsyncTasks`。
- **现象与证据（源码 + 探针/限制）**：两条 UI 回调无后台任务、无请求代号、无 busy 状态；`add_by_url` 在真实源启用时会同步走 `resolve_book_url` 网络详情+目录抓取（受超时/重试影响）；TXT 导入最坏按启用规则数 N 各整本读取解码 + 内置/全文回退；`ImportPage` 按钮无禁用/在途提示，等待期间窗口无响应、可重复点击。主机 A 未构建真实 UI，未做真实超大文件计时；探针仅验证同步调用能完成，`l_local_import` 6/0 未覆盖线程模型。
- **影响**：本地大 TXT 或真实源网络慢/超时时 UI 冻结；属于明确的架构规范违反，P1。
- **修复方向（未实施）**：`bindings/import_book.rs` 接入既有 `AsyncTasks`/专用 `ImportRequestId`：后台线程执行 `import_txt`/`add_by_url`，事件回主线程读取 snapshot、刷新书架与投影；增加 `import-busy` 在途禁用两按钮/忽略重复提交，离页/切换使旧结果失效；补异步成功/失败/切页竞态测试。TXT 解析同时复用一次解码文本并评估使用 `xy-reader-local` 既有流式索引，避免逐规则重读。

### GAP-047（D+E，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：导入/URL 错误文案未走安全中文映射，直出英文前缀、英文 OS 错误与示例 URL

- **关联切片/实现**：VS-13 → `crates/xy-reader-app/src/features/import_book/feature.rs:39-41,64-66`（`error.user_message()`）；`bindings/import_book.rs:53-54,74-75`（回填 snapshot）；`ImportPage.slint:78-93`（直显 `root.error`）；`local_txt.rs:35-45`（`无法读取 TXT 文件：{error}` 拼入 `std::io::Error`）；`crates/xy-reader-app/src/test_support/native_source/discovery.rs:159-165`（`ContentUnavailable` 带示例 URL）；`XY-ENG-001 §7.3`。
- **现象与证据（探针 `host-a/vs13_probe.txt`）**：`err_blank_path=invalid input: TXT 文件路径不能为空`；`err_bad_ext=invalid input: 仅支持导入 .txt 文件`；`err_missing=invalid input: 无法读取 TXT 文件：No such file or directory (os error 2)`；`err_unknown_fixture_url=chapter content unavailable: 当前内置示例源未收录该 URL：fixture://nope（可用示例：fixture://yanhai）`；`err_bad_url=invalid input: URL 格式无效，应包含 scheme://`。
- **影响**：用户看到英文错误码/OS 原文/示例源 debug 信息，违背安全中文错误口径；与 GAP-011/014/016/019/024/026/038/043 同族，P2。
- **修复方向（未实施）**：在 `BookImportFeature`/Binder 统一走 `safe_error_text(&error, "导入失败，请重试"/"添加失败，请重试")`；对空路径/扩展名/空文件/坏 URL 等业务原因仅展示中文原因；OS/IO/未知源细节写入日志，不显示 `invalid input:`/`chapter content unavailable:`/`os error`/示例 URL；补对应错误文案单测与 Binder 投影断言。

### GAP-048（D+UI，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：成功提示在后续失败后未清除，页面同时显示绿色成功条与红色错误条

- **关联切片/实现**：VS-13 → `crates/xy-reader-app/src/features/import_book/feature.rs:25-44,46-69`（成功设 `message` 清 `last_error`；错误仅设 `last_error`，不置空 `message`）；`ImportPage.slint:60-93`（`if root.message != ""` 与 `if root.error != ""` 两个独立条）。
- **现象与证据（探针 `host-a/vs13_probe.txt`）**：先成功导入《残留提示》得 `message=Some("已导入《残留提示》：1 章 · UTF-8 · 内置目录规则") error=None`；随后空路径导入失败得 `message=Some("已导入《残留提示》：…") error=Some("invalid input: TXT 文件路径不能为空")`，两槽位并存。
- **影响**：用户会误以为失败动作也成功或反馈归属错乱；P2 UI 状态互斥问题。
- **修复方向（未实施）**：失败分支同时 `self.message = None`；或将 `message/error` 收敛为单一 `Notice { kind, text }`，任何新操作先清旧反馈；补成功→失败、失败→成功交替的单测与真实 UI 截图。

### GAP-049（D+B，P2，主机 A 探针确认；待 host-b DB/真实 UI 复核）：URL 重复添加更新目录后，旧进度与书签的 `chapter_id` 被外键置空而未重定位

- **关联切片/实现**：VS-13 → `crates/xy-reader-app/src/library/usecases/add_book_to_shelf.rs:50-53,98`（已存在书仍 `replace_book_with_chapters(&book, &chapters, None, &[], None, now_ms)`）；`crates/xy-reader-store/src/database/stores/book_store.rs:83-105,243-250,343-364`（先 `DELETE FROM chapters` 再以新 ID 重插，进度/书签仅按传入项更新）；`0001_reader_slice_baseline.sql:92-95` 与 `0007_create_bookmarks.sql:6`（`chapter_id ... ON DELETE SET NULL`）；`XY-SPEC-007`“更新目录不清空 read_progress；已有进度由章节 ID/URL 重新关联”；对照 `import_local_txt_book.rs:123-152` 已做 `relocate_progress`/`relocate_bookmarks`。
- **现象与证据（探针 `host-a/vs13_probe.txt`）**：`fixture://yanhai` 导入→打开第 2 章保存进度并加书签→再次 `add_by_url` 得 `created=false chapters_before=3 chapters_after=3 old_ch1=… new_ch1=…`（ID 改变）；`url_readd_progress chapter_id=None chapter_url=fixture://yanhai/1 chapter_index=1 title=第二章 渡口`；`url_readd_bookmarks count=1 chapter_id=None chapter_index=1 title=第二章 渡口`。`l_local_import::add_book_by_url_uses_discovery_and_is_idempotent` 未覆盖带进度/书签的重复添加。
- **影响**：虽然当前阅读可按 URL/索引兜底续读、书签可按索引跳转，但库内稳定章节关联丢失，后续按 `chapter_id` 校验/目录变化时可能错位；P2 数据一致性缺口。
- **修复方向（未实施）**：在 `AddBookToShelf` 已存在分支读取旧 `read_progress` 与旧书签，复用/抽取与 `ImportLocalTxtBook` 相同的 `relocate_progress`/`relocate_bookmarks`，单事务写入 `replace_book_with_chapters`（或抽公共目录替换用例供本地/URL 共用）；补集成测试：URL 导入→存进度/书签→重复添加→新 `chapter_id` 非空且指向正确章、URL/顺序一致、重开续读且书签可跳。

### GAP-050（D+B+UI，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：TXT 卷规则产生的 `is_volume` 卷条被当普通章节，可打开空白页且章数/提示不一致

- **关联切片/实现**：VS-13 → `crates/xy-reader-local/src/local_txt.rs:73-101`（`volume_re` 命中写入 `heads/is_volume`，卷条区间止于下一标题）；`:142-161`（卷区间文本为空/仅卷名，读章返回）；`import_local_txt_book.rs:98,158`（`total_chapter_count=chapters.len()`、消息取 `chapters.len()`）；`load_shelf_book_info.rs:34`（过滤 `!is_volume` 计章数）；`features/reader/feature.rs`（章节打开/前后章/目录未过滤 `is_volume`）。
- **现象与证据（探针 `host-a/vs13_probe.txt`）**：保存 `chapter_rule`+`volume_rule` 后导入“第一卷 风起 / 第一章 开端 / 第二章 灯下”：`volume_import result_chapters=3 total_chapter_count=3 snapshot_message=已导入《分卷书》：3 章 · UTF-8 · 卷章规则`；章节 `idx=0 第一卷 风起 is_volume=true`、`idx=1/2 is_volume=false`；`volume_open status=Ready title=Some("第一卷 风起") text_len=0 text="" can_next_chapter=true`（打开空白页并可继续下一章）。
- **影响**：启用卷规则的 TXT 章数显示不一致，目录点卷进入空白正文、上一章/下一章把卷当正文章，P2 功能/UI 语义缺口。
- **修复方向（未实施）**：统一卷语义与文档口径：计数/导入提示/`total_chapter_count` 只计正文章（或明确分列总条目/正文章），阅读目录将卷行渲染为不可选分隔标题，`open_at` 对卷条防御性跳到下一正文章或拒绝，前后章/自动翻页跳过 `is_volume`；若不支持卷展示则导入时不要把卷条写入 `chapters`（卷名并入首章正文）。补 `volume_rule` 集成测试：计数/目录/打开/前后章/重导重定位。

### GAP-051（D+B，P2，主机 A 探针确认；待 host-b 真实 UI/DB 复核）：本地 TXT 幂等键使用原始输入路径，未规范化，同一文件不同路径写法重复建书

- **关联切片/实现**：VS-13 → `import_local_txt_book.rs:56,73-76`（`path = file_path.trim()`，`book_url = format!("{LOCAL_TXT_SOURCE_KEY}://{path}")`，`find_by_source_url` 精确匹配）；`local_txt.rs:35-47`（`std::fs::metadata/read` 接受相对路径/`..`）；`XY-IMPL-014 §1` 同路径幂等；UI 文案写“绝对路径”但后端未校验/未 canonicalize。
- **现象与证据（探针 `host-a/vs13_probe.txt`）**：同一文件先以绝对路径 `…/重复同文件.txt` 导入，再以 `…/sub/../重复同文件.txt` 导入：`dup_path first_created=true second_created=true same_book=false shelf_before=3 shelf_after=5`、`local_file_exists=true`，出现两本相同内容书、两条 `local_book_files` 映射。
- **影响**：用户经不同路径写法（相对/绝对、`..`、符号链接、重复分隔符）导入同一文件生成重复书，进度/书签分裂且可能重复占空间；P2 数据正确性。
- **修复方向（未实施）**：导入前将路径解析为规范化绝对路径（`canonicalize` 要求存在且为文件，规范键），`local-txt://` 幂等键与 `local_book_files.file_path` 用规范路径（保留用户原路径另存/仅显示可不落库）；兼容旧库已有非规范键（重导时可查旧键并迁移/命中）；补相对/绝对、`..`、重复分隔符、符号链接等路径变体测试。

### GAP-052（D+UI+E，P2，主机 A 源码+最新原型确认；待 host-b 真实 UI 复核）：导入入口/页面形态与最新整合原型「添加本地书籍」模态不一致，文档口径冲突

- **关联切片/实现**：VS-13 → 最新原型 `ui-prototype-paper-ink-integrated-v1.html:2108-2115`（书架菜单含「导入导出」「添加本地书籍」）、`:3637-3653`（模态、dropzone「选择本地书籍」、TXT/EPUB 可单/多选、不上传云端）；当前 `BookshelfPage.slint:581-604`（菜单「导入 / URL」→ `open-import`）、`navigation.rs` `Route::Import`、`ImportPage.slint:1-167`（独立页，44px 返回「← 书架」+标题「导入 / URL」+178/190px 两卡片：路径输入框、URL 输入框、两个按钮、两条消息）；`XY-ARCH-008` 旧写“Import 临时独立页”；`XY-DESIGN-004 §1.2`（P1 延后诚实提示）。
- **现象与证据（源码 + 原型）**：最新原型入口是「添加本地书籍」直接模态，当前是旧命名「导入 / URL」独立页且把本地与 URL 两表单并排固定高度；无模态/dropzone/关闭后 toast；`导入导出` 入口缺失归 VS-15（OBS-029/C，不重复判）。原生文件选择器、EPUB、多选、拖放、流式索引为实现记录/平台边界（C，不判 D），但入口命名/形态/反馈路径/架构文档口径与最新原型冲突需先定。
- **影响**：用户按最新原型找不到「添加本地书籍」或在独立页与 URL 表单混用，体验与设计/验收口径不一致；P2 UI/文档一致性。
- **修复方向（未实施）**：产品确认口径并同步 `XY-DESIGN-004`/原型/`XY-ARCH-008`：方案 A 对齐原型——菜单「添加本地书籍」→模态（优先原生选择器；平台不支持则路径输入 fallback 并在模态说明），成功后关闭+toast+归组（GAP-053），URL 添加另设入口或明确扩展区；方案 B 保留独立页——修订原型/设计登记为 P1 落地形态并统一命名/反馈（至少成功离页/关闭表单+toast 或页内清晰状态），并消除“原型模态 vs 架构独立页”文档冲突。补主机 B 宽/窄屏规格与长文案截图。

### GAP-053（D+B+UI，P2，主机 A 源码+最新原型确认；待 host-b 真实 UI 复核）：导入本地书未按最新原型归入现有「文学」优先分组，成功反馈也未关闭/转 toast

- **关联切片/实现**：VS-13 → 最新原型 `ui-prototype-paper-ink-integrated-v1.html:3639-3653`（`fallbackGroup=state.shelfGroups.includes('文学')?'文学':(state.shelfGroups[0]||'未分组')`，按文件名生成、本地导入作者、0% 进度、关闭模态、toast `已添加 N 本本地书籍`）；`import_local_txt_book.rs:78-152`（`Book::new`/更新+`replace_book_with_chapters(...Some(&local_file))`，未写 `book_group_members`）；`bindings/import_book.rs`（成功后只回填页内 message 并清输入，不关页/不 toast）；`XY-IMPL-014` 未定义导入归组。
- **现象与证据（源码 + 原型）**：当前新书不加入任何自定义分组，书架按默认组展示；即便已有「文学」分组，导入后仍落默认组而非按原型优先归入「文学」；成功反馈为页内文本「已导入《…》：N 章…」且停留导入页。书名去扩展名、作者“本地导入”、0% 默认进度与卡片展示属已有真实能力，但分组/成功反馈路径与原型不一致。
- **影响**：用户按原型预期在「文学」组找不到新导入书；与 GAP-052 交互反馈联动；P2 UI/业务一致性（归组为后端最小写操作，非假数据）。
- **修复方向（未实施）**：产品确认本地书归组口径后，在 `ImportLocalTxtBook` 首次创建分支解析目标组（仅现有分组：有「文学」取「文学」，否则默认/首个可用组；不得凭空建演示组），与写书/目录同事务写入 `book_group_members`；重导已有书不覆盖用户手动移动的分组；成功反馈按 GAP-052 确定口径（对齐原型为关闭模态+toast「已导入 N 本…」或单本 toast）；补「有/无文学组、手动移组后重导、当前分组可见」测试。

### VS-13 观察项

- **OBS-031（大文件整本解码/逐规则重读、坏规则静默跳过，P3，部分已登记边界）**：`local_txt.rs:35-47,73-101,142-161` 每次 `parse`/`parse_whole`/`fetch_text` 均整本读取+解码；`import_local_txt_book.rs:179-201` 每条启用规则各调一次 `parse`，失败再内置/全文各读一次（N 条启用规则最坏 N+2 次整本解码）；`import_local_txt_book.rs:188-190` `Err(_) => continue` 吞掉坏正则与读文件错误，无日志/提示。`XY-IMPL-014` 已登记“大文件流式按需索引（当前按需读取时整体解码）”为后续增强，不单独判 D；建议随 GAP-046 优化为一次解码+规则复用/日志诊断。
- **OBS-032（`XY-IMPL-014` 路径与能力描述滞后，P3，E）**：记录仍写 `apps/reader-slice`、`crates/xy-reader-host/tests`、`crates/xy-reader-host/src/platform/local/txt.rs` 等旧路径，当前实际为 `crates/xy-reader-app/src/{features/import_book,library/usecases,search/usecases}`、`crates/xy-reader-local/src/local_txt.rs`、`apps/reader-desktop/src/bindings/import_book.rs`、`crates/xy-reader-app/tests/l_local_import.rs`；记录“`resolve_book_url` 当前由内置示例发现源实现（仅 fixture://yanhai）”也已落后，当前 `CompositeDiscovery`/native 发现源在启用真实书源时支持真实源解析。建议同步文档，不单独判 GAP。
- **C 边界（不判 D）**：`XY-IMPL-014` 旧路径/旧测试数（旧 11 passed 等）为历史写法；系统原生文件选择器（当前路径文本输入）、一次多选、EPUB、拖放/云上传（明确不上传）、流式大文件索引/更高性能解码均已在记录/平台矩阵登记为后续或不做；删除本地书保留源文件满足记录，书架移出/硬删进度缓存冲突归 VS-12 GAP-040；TXT 规则管理页归 VS-09 GAP-025～029，替换净化归 VS-10；暂停项 OBS-003/OBS-004②/GAP-004 与移交 VS-16 的 GAP-012 未动。

## VS-15 新增缺口与观察项（主机 A 初检，2026-12-28；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ 8fbc5fb`，`16_vs15_audit.md §9`）：GAP-054（报告仅统计 11/22 张表、缺分组/书系/进度/统计/缓存计数与平台能力矩阵/最近错误摘要）、GAP-055（`on_export_diagnostics` 在 UI 回调同步执行 DB 计数+全量备份解析+写文件）、GAP-056（失败不清旧成功消息，错误横幅与旧绝对路径同屏）及 OBS-033（报告原样写入备份解析错误、同毫秒同名覆盖、`fs::write` 非原子、`XY-IMPL-016` 文档滞后）均仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-054（D+E，P2，主机 A 源码+探针确认；待 host-b 复核）：诊断报告未对齐 `XY-ARCH-011 §5.2`——仅统计 11/22 张表，缺平台能力矩阵摘要与最近错误摘要

- **关联切片/UI**：VS-15 导出与诊断 → `crates/xy-reader-model/src/reader/ports/diagnostics_port.rs:5-18`；`crates/xy-reader-store/src/diagnostics.rs:33-59`；`crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:49-94`；`docs/design/XY-ARCH-011_横切与非功能架构规范_v1.1.md:135`（§5.2）；`docs/engineering/XY-IMPL-016_VS-15导出与诊断实现记录_v1.0.md:21-25`；迁移 `0002/0003/0004/0006/0010`；`MaintenancePage.slint:383-420`。
- **现象与证据（探针 `host-a/vs15_probe.txt`，临时探针源码已删）**：
  - `XY-ARCH-011 §5.2` 要求诊断报告包含「应用版本、schema 版本、各业务表计数、最近备份摘要、平台能力矩阵摘要、最近错误摘要」；实现 `DiagnosticSnapshot` 仅 11 个计数字段（books/chapters/bookmarks/book_sources/subscription_sources/subscription_articles/reading_sessions/replace_rules/txt_toc_rules/dict_rules/local_book_files），无平台能力矩阵摘要与最近错误摘要段。
  - 当前 schema v11 迁移文件 `CREATE TABLE` 共 22 张表；报告漏统计 11 张：`app_settings`（0002）、`book_source_groups`/`book_source_group_members`（0003）、`book_groups`/`book_group_members`（0004，0011 规范化）、`reading_daily_stats`/`reading_book_totals`（0006）、`book_series`、`read_progress`、`content_cache_entries`、`cache_entries`（0001/0010）；其中 `app_settings` 是否作为配置域计数需文档定口径。
  - 探针通过 `bookshelf_mut().create_group("诊断分组", 500)` 创建真实分组后导出：`group_id=01a2b840-… group_name=诊断分组`，随后报告中 `content_has_group_domain_line=false`、`content_has_series_line=false`、`content_has_stats_line=false`、`content_has_progress_line=false`，报告 `[数据量]` 仅 11 行固定项。
  - `XY-IMPL-016 §3` 自述“计数覆盖当前全部 11 张既有业务表，新增表须同步更新统计”，当前迁移已增至 22 张表、页面计数清单未同步，属真实后端/文档闭环缺口；`XY-ARCH-011 §5.2` 的两个摘要段从未落地。
- **影响**：诊断报告无法作为各域数据量与可观测性依据，用户/维护者贴出报告时看不到分组、书系、进度、阅读统计、缓存与平台能力，且与上位规范不一致。
- **修复方向（未实施）**：① 以迁移表清单为单一来源，扩展 `DiagnosticSnapshot` 或改有序 `Vec<(label,count)>` 覆盖全部业务/派生/缓存表（明确排除 `schema_migrations`，明确是否计入 `app_settings`、`cache_entries`/`content_cache_entries`），新增表由测试/迁移审核同步；② 报告补「平台能力矩阵摘要」（从 `xy-reader-platform` 能力常量/只读端口注入，不读文件/网络）与「最近错误摘要」（安全分类/计数，不直出原始错误、路径、凭证）；③ 同步修订 `XY-IMPL-016 §1/§3` 的 schema v11/路径/测试位置与表清单口径；④ 扩展 `n_export_diagnostics` 断言新增表计数/平台能力/最近错误段与无正文凭证；保持只读、无 schema 迁移。

### GAP-055（D+E，P2，主机 A 源码+探针确认；待 host-b 真实 UI 复现）：诊断导出在 Slint UI 线程同步执行数据库计数、全量备份解析与写文件，未走 AsyncTasks

- **修复状态（2026-12-28，第五批 P4，`XY-PLAN-021 §10`）**：已实现后台导出任务/诊断 busy/代次/提交失败回退；待真实 UI 复核。

- **关联切片/UI**：VS-15 导出与诊断 → `apps/reader-desktop/src/bindings/maintenance.rs:328-346`（`on_export_diagnostics`）；`crates/xy-reader-app/src/features/settings/maintenance.rs:302-314`；`crates/xy-reader-app/src/reader/usecases/export_diagnostic_report.rs:28-46`；`crates/xy-reader-store/src/diagnostics.rs:33-74`；`crates/xy-reader-store/src/reader/repository/backup_repository.rs:111-146`（`latest_backup` 遍历读取解析全部备份 JSON）；`MaintenancePage.slint:415-418`；`XY-ARCH-008 §5.2`；对照 `bindings/bookshelf.rs`/`search.rs`/`reader.rs` 的 `AsyncTasks`。
- **现象与证据（源码 + 探针）**：
  - `on_export_diagnostics` 在 Slint 回调内同步调用 `MaintenanceFeature::export_diagnostics(now, &app_version)`：DB 加锁执行 `MAX(version)` + 11 次 `SELECT COUNT(*)`（大表全表扫描），随后 `ExportDiagnosticReport::execute` 调 `BackupPort::latest_backup()` 列出并逐份 `fs::read_to_string`+JSON 解析备份目录全部 `backup-*.json`，再同步 `create_dir_all`+`std::fs::write`；全程无 `AsyncTasks`、无 busy 标志、无按钮禁用、无请求代号取消。
  - 探针固定 `now_ms=20000` 两次导出返回同一路径 `same_ms_paths_equal=true`；快速双击/重复点击在备份累积（VS-06 OBS-014）或大库时会重复阻塞 UI 并可能静默覆盖同一文件名。
  - 违反 `XY-ARCH-008 §5.2`「长耗时任务（抓取、解析、导入、备份等）不在 UI 线程直接执行」，与 VS-13 GAP-046 同族；VS-06 未登记该线程模型问题（仅登记了错误文案 GAP-016、进页生命周期 GAP-017、OBS-014 备份累积/进页同步解析）。
- **影响**：维护页点击「导出诊断」时窗口可能无响应；备份越多越慢；与真实源/大库场景叠加会放大卡顿与重复提交。
- **修复方向（未实施）**：参考搜索/书架既有模式把诊断导出移入 `AsyncTasks`（UI 回调仅置 busy/禁用按钮并清旧反馈，后台线程完成快照计数+最近备份摘要+写文件后回 UI 线程应用 snapshot；切页/重复点击以请求代号作废旧结果）；`MaintenanceFeature` 仍保留只读聚合 API 但 Binder 不在 Slint 回调同步调用；补在途防重/切页竞态/多备份目录回归测试；与 VS-06 GAP-016/017 一起修时共用回归。

### GAP-056（D+UI，P2，主机 A 探针确认；待 host-b 真实 UI 复核）：诊断导出失败后保留上次成功提示（含绝对路径），成功/错误同屏矛盾

- **关联切片/UI**：VS-15 导出与诊断 → `crates/xy-reader-app/src/features/settings/maintenance.rs:302-314`（失败分支仅 `self.last_error=Some(error.user_message())`，未清 `diagnostics_message`）；`apps/reader-desktop/ui/pages/MaintenancePage.slint:95-102`（顶部 `root.error` 横幅）与 `:408-414`（诊断卡 `root.diagnostics-message` 成功消息行）；`bindings/maintenance.rs:44-51` 同时投影两字段。
- **现象与证据（探针 `host-a/vs15_probe.txt`）**：
  - 先成功导出 `now_ms=20002`：`diagnostics_message=Some("诊断报告已导出：/tmp/…/cache/diagnostics/xingyue-diagnostic-20002.txt")`。
  - 随后把 `cache/diagnostics` 建成文件触发写入失败 `now_ms=20003`：`write_fail_snapshot_last_error=storage error: 创建诊断目录失败：File exists (os error 17)`，同时 `write_fail_message_retained=诊断报告已导出：/tmp/…/cache/diagnostics/xingyue-diagnostic-20002.txt`；`snapshot()` 同时返回两者，UI 顶部渲染错误横幅、诊断卡内仍显示旧成功消息及旧文件绝对路径。
  - 与 VS-13 GAP-048（导入成功→失败后成功条残留）同模式；与 VS-06 GAP-017（关闭重进跨页残留）不同，这是同一会话内失败分支未清理。
- **影响**：用户看到“已导出成功”与“导出失败”矛盾提示，且旧路径误导以为本次已写文件；叠加 OBS-012 路径暴露。
- **修复方向（未实施）**：失败分支同步 `self.diagnostics_message=None`（或统一改互斥 `Feedback { kind, text }` 状态），成功分支清 `last_error`；UI 只渲染当前反馈类型；补 Feature 测试：成功→失败不残留旧消息/路径、失败→成功清错误；与 GAP-016 安全文案、GAP-017 进页清理联动回归。

### VS-15 观察项

- **OBS-033（P3，E+隐私/文件健壮性，含文档滞后）**：
  - **报告内原始错误**：损坏 `cache/backups/backup-1.json` 后探针导出报告行 `最近备份: 读取失败：invalid input: 本地备份文件损坏，无法读取：backup-1: invalid data: 备份文件不是有效 JSON: key must be a string at line 1 column 2`（`degraded_export_still_succeeds=true`），含内部备份 ID、英文错误前缀与 JSON 解析器细节；建议按 `XY-ARCH-011 §5.2`「最近错误摘要」口径仅输出安全中文分类，原始细节写 stderr/日志，避免绝对路径/内部 ID。
  - **文件写入/命名**：`DiagnosticService::write_report` 直接 `std::fs::write` 覆盖写，未像备份那样临时文件+原子 rename；同 `now_ms` 重复导出返回同一路径（探针 `same_ms_paths_equal=true`），快速双击或固定时钟下后一份静默覆盖前一份；建议临时文件+rename，并加唯一后缀（或由 GAP-055 异步在途禁用覆盖双击）。
  - **实现记录滞后**：`XY-IMPL-016` 仍写 schema 9、旧路径 `crates/xy-reader-host/tests/n_export_diagnostics.rs`、旧壳 `apps/reader-slice`、61 项旧测试与旧口径；当前已迁至 `crates/xy-reader-app/tests/n_export_diagnostics.rs`、schema v11、`apps/reader-desktop`、`xy-reader-app --lib 30/0`；建议与 GAP-054 同批更新记录并补记 `XY-ARCH-011 §5.2` 两摘要。
- **C 边界（不判 D）**：完整书架导出/导入、WebDAV、日志采集/查看中心、日志级别设置按 `XY-IMPL-016 §1`/`XY-DESIGN-004 v1.2 §1.2` P2 不扩；最新原型诊断模态 vs 当前维护页诊断卡已由 VS-06 §1.4 登记（GAP-016/017、OBS-012～014 不重复编号）；真实桌面 UI 宽窄屏/点击/诊断卡高度已由主机 B 复核，OBS-013 升级为 GAP-082；Android/真实外网/托管 CI 未执行。

## VS-16 新增缺口与观察项（主机 A 初检，2026-12-28；另一台主机仍不可用）

- 2026-12-28 单轨轻量复核（`task/stage3-audit-a @ bc5ebea`，`17_vs16_audit.md §9`）：GAP-012（`select_source`/`load_categories_for` 成功不清共享 `error/stale`，坏源→好源旧错误残留）、GAP-057（`refresh_source` 仍 `let _ = load_books_page` 后无条件报成功）、GAP-058（`apply_entries` 不校正 `group_filter`）、GAP-059（编辑来源弹层固定高、无遮罩/面板 `TouchArea` 拦截）、GAP-060（`on_open_sources` 仍不判 dirty 直接确认，确认/关闭不续动作；取消路径已判 dirty）、GAP-061（`entries_message`/`entries_stale` 仅声明未绑定，旧成功消息不清）、GAP-062（缓存 key 无源版本/更新不清理 `explore:` 缓存）及 OBS-034～036 均仍存在；无新增 GAP/OBS；待用户确认修复批次，真实 UI 待大内存集中补证。

### GAP-057（D+UI，P2）：`refresh_source` 吞掉当前分类书单刷新失败并虚假报成功

- **位置/证据**：`crates/xy-reader-app/src/features/explore/feature.rs::refresh_source`（分类刷新成功后的 `let _ = self.load_books_page(...)` 忽略结果，随后无条件 `message=Some("已刷新发现源")`、`error=None`、`stale=false`）；探针 `host-a/vs16_probe.txt`：`refresh_partial_error=None`、`refresh_partial_stale=false`、`refresh_partial_message=Some("已刷新发现源")`、`refresh_partial_books_status=Ready`、`refresh_partial_books=Some(1)`。
- **影响**：分类刷新成功但当前书单强制刷新失败（或选中分类已被源移除 `发现分类不存在`）时，用户看到/状态层得到「已刷新」成功且旧书保留，错误被吞；违背 `XY-PLAN-006` VS-16「刷新发现源/分类，失败保留旧内容并给出状态提示」与 `XY-ENG-001 §7.3`。
- **修复方向（未实施）**：检查 `load_books_page` 返回值；失败保留 `error`/`stale` 不写成功消息；分类不存在清选中分类/书单并给明确中文提示；仅分类与当前书单均成功才置成功消息/清 error/stale；补失败与分类消失回归。

### GAP-058（D+UI，P2）：来源分组改名/移除后当前分组筛选滞留，列表空白且「全部」未选中

- **位置/证据**：`feature.rs::{update_source,apply_entries,load}` 不校验 `group_filter`；`DiscoverPanels.slint` 对 `entries_status=Ready && visible_entries.len()==0` 无空态兜底；探针：`group_filter_after_edit=Some("玄幻")`、`group_options_after_edit=["全部","都市"]`、`visible_entries_after_edit=0`、`entries_status_after_edit=Ready`。
- **影响**：编辑来源改分组/书源管理改分组并禁用后，chip 只剩未选中的「全部」，列表空白无空态/错误；需手动再点「全部」恢复；违背最新整合原型分组筛选状态与 `XY-DESIGN-004 §1.2`。
- **修复方向（未实施）**：`apply_entries`/`load`/`update_source` 后若 `group_filter` 不在当前分组集合则重置 `None`（全部）并保留/校正选中源；UI 为 Ready 且可见 0 增加安全空态；补“改分组后筛选回落”“删除最后来源”回归。

### GAP-059（D+UI，P2，待 host-b 真实 UI 确认穿透/裁切）：发现页编辑来源弹层缺遮罩指针拦截与高度自适应

- **位置/证据**：`apps/reader-desktop/ui/pages/DiscoverPage.slint:44-165` 的 `SourceEditorOverlay` 外层仅背景 `Rectangle`，无全屏 `TouchArea`/面板内吞事件 `TouchArea`（与 VS-12 GAP-044 同类），`height:396px` 固定且 `y=Math.max(24px,(parent.height-396px)/2)`；对比 `SourcePage.slint` compact 模态与 `SubscriptionAddDialog.slint` 均有遮罩/面板 `TouchArea` 及响应式高度；无遮罩点击取消。
- **影响**：点弹层空白或面板可穿透触发下层来源行/置顶/编辑/刷新/分类；720×520 或出现错误提示（错误行增加高度）可能挤压/裁切/按钮不可点。
- **修复方向（未实施）**：增加全屏 `TouchArea`（空白点击→取消，脏表单走确认）+面板内吞事件 `TouchArea`；高度 `Math.min(parent.height - 32px, 452px)` + 内部 `ScrollView`/紧凑间距；host-b 实测点击穿透与错误态布局。

### GAP-060（D+UI，P2，待 host-b 真实 UI 复核）：放弃编辑确认不继续原意图，且无脏改动也弹确认

- **位置/证据**：`apps/reader-desktop/src/bindings/explore.rs::on_open_sources` 只判 `explore_form_baseline.is_some() && edit_visible`，未判 `is_explore_form_dirty`，直接弹 `PendingConfirmKind::DiscardExploreSource`；`bindings/confirm.rs` 的 `DiscardExploreSource` 接受分支只调用 `discard_explore_source_edit(state, window, true)` 关闭弹层，未执行跳转书源管理/关闭发现页；`on_close_discover`/navigate_back 同。
- **影响**：点「管理书源」或返回出现确认，点确定只关弹层仍在发现页，需二次点击；未修改也多余确认；交互不闭合。
- **修复方向（未实施）**：`PendingConfirm` 携带继续动作（OpenSources/CloseDiscover/None）；确认丢弃后执行对应动作；入口先判 dirty，未脏直接关弹层并继续；补状态机/UI 回归。

### GAP-061（D+UI，P2）：成功 `message`/`stale` 投影未接入 UI，且旧成功消息不清理

- **位置/证据**：`apps/reader-desktop/src/bindings/explore_projection.rs` 写 `ExploreUi.entries_message`/`entries_stale`，但 `routes/DiscoverRoute.slint`、`pages/DiscoverPage.slint`、`components/DiscoverPanels.slint` 未绑定/显示；Feature `refresh_source`/`update_source` 成功写 `message`，后续 `load()` 成功不清、`refresh_books` 失败不清；探针 `msg_after_edit=Some("已保存发现源「星阅示例源」")`、`msg_after_load` 同上、`refresh_books_error=Some("发现源不存在或未启用")`、`refresh_books_msg_still` 旧成功仍在。
- **影响**：置顶/取消置顶/保存编辑/刷新成功无任何可见反馈；刷新失败旧数据 `stale` 无提示；若直接绑定 message 会成功+错误并存（与 GAP-048/056 同族）。
- **修复方向（未实施）**：发现页接 `entries_message` 短暂 toast/状态条、`entries_stale` 旧数据提示；所有动作开始/成功/失败统一清上一条成功消息，失败保留当前错误/stale；补 UI 回归。

### GAP-062（D+B+E，P2）：书源更新/导入改变 `explore_url`/规则后发现分类与书单缓存不失效

- **位置/证据**：`crates/xy-reader-store/src/explore/repository.rs` 缓存 key 仅 `source_id`（`explore:categories:{source_id}`、`explore:books:{source_id}:{category_key}:{page}:{page_size}`），不含 `explore_url`/`updated_at`/规则版本；`UpdateBookSource`/`upsert_book_source_draft` 不清 `cache_entries`；`ExploreFeature::load`/`apply_entries` 对仍可见源保留内存分类/书单。探针：`before_url=fixture://xingyue` 后 upsert 同 `source_url` 改 `explore_url=""`，再 `load()` 得 `rows_explore_url=""`、`cats_after_load=Some(3)`、`books_after_load=Some(2)`、`cache_cats=true`、`cache_books=true`、`error_after_load=None`。
- **影响**：书源管理/导入更新发现入口或规则后，TTL 30 分钟内发现页仍展示旧分类/旧书单且无错误提示，手动刷新源失败还会按旧数据保留；用户误以为新源内容已生效。
- **修复方向（未实施）**：缓存 key 加源 `updated_at`/explore 规则指纹；书源更新/导入时清该源 `explore:%` 缓存；条目投影带版本并在 `apply_entries` 检测变化清理内存分类/书单/展开态；补“改 explore_url/规则后不命中旧缓存”回归（注意不改 schema v11 可先以版本键/前缀清理实现）。

### VS-16 观察项

- **OBS-034（P3，文档/注释偏差）**：`XY-IMPL-021` 旧路径 `crates/xy-reader-core/data/feature/host`/`apps/reader-slice`、schema 10、`app.slint=819`、78 passed、旧 12 App 单测滞后于当前 `xy-reader-app`/`xy-reader-store`/`reader-desktop`、schema v11、`app.slint=742`、`app lib=30`；`bindings/search.rs` `close_search` 注释/记录称“回发现重新加载 Explore”，实际仅 `apply_explore_state` 不调用 `load()`（保留筛选更符合返回预期，但需对齐文档/注释）。
- **OBS-035（P3，UI 原型差异/可读性）**：最新整合原型发现页来源行仅名称+箭头，当前 `DiscoverPanels.slint` `SourceRow`/`SourceCompactRow` 增加分组/类型副标题与置顶/编辑/刷新 3 个小按钮（82px 操作区），窄 720 左栏更拥挤；原型右侧默认源+“全部”分类直接书单，当前需再点分类且 `ExploreBooksPage` 的 `books-page-label` 未渲染、宽屏右栏无单独「刷新书单」；待 host-b 评估是否影响窄屏可读性与原型一致性，不单独判 D。
- **OBS-036（P3，性能/边界）**：`list_entries` 每源 `list_book_source_group_names` N+1；`write_cache` 失败拖垮已成功抓取分类/书单读取；`apply_books_page(append)` 不按 `detail_key` 去重；`update_source`/`set_pinned` 写库成功后 `reload_entries_after_write` 失败会返回失败（已写库却报失败，同 VS-15 GAP-056 临界）；`refresh_source` 仅强刷当前分类页 1，其它分类缓存保留 TTL；`set_source_pinned` 未知 id 返回英文但经 `safe_error_text` 回退安全中文。
- **C 边界**：真实网络/JS 规则发现源、超时/取消/并发去重归后续源适配（`XY-ARCH-010`）；源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题不在 VS-16；`cache_entries` 不进备份/不参与 `CacheRepository`；源编辑仅四字段；只读语义不接真实源；`XY-IMPL-021` 旧路径/旧数字不判 D；暂停项与其它 VS 已登记缺口不重复。

## VS-17 初检缺口（2026-12-28，主机 A；待 host-b 复核）

### GAP-063（D+UI+E，P2，待产品口径确认）：分组管理承载形态/删除去向与最新原型冲突

- **位置/证据**：最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3584-3612` `openShelfGroupModal()` 为书架内模态：标题「书架分组」、说明“删除分组后，组内书籍会移入「未分组」，不会从书架移除。”、行仅名称/计数/删除、底部 `maxlength="12"` 输入+「添加分组」+「关闭」、删除 toast 带移出本数；名称拒「全部」「在读」。当前 `apps/reader-desktop/ui/pages/BookGroupsPage.slint` 为独立页 S10（`XY-PLAN-007 v1.3 §2`、`XY-ARCH-008` 路由 15），删除去向内置虚拟「默认」，有重命名/上移/下移，说明“删除分组不会删除书籍”，删除消息“已删除分组，书籍已保留在书架”（无本数）；输入 `LineEdit` 无前端 `maxlength`，靠后端拒超 12 字；`:88-100` 行内 5 个固定宽按钮在 720 截图被压至约 42px。
- **影响**：按最新原型验收会看到形态/命名/文案/能力不一致；原型删除有移出本数，当前无；超长名先输入后报错。
- **修复方向（未实施）**：先定唯一真源——保留 S10 则更新原型/设计说明与删除文案并补限长/本数提示（重命名/排序作为已确认扩展）；改模态则同步改 S10 路由/状态文档；确认后再定 UI 批次。与 VS-12 GAP-040 删除口径、VS-13 GAP-052 独立页/模态族相关但不重复编号。

### GAP-064（D+UI，P2，待 host-b 真实 UI 确认）：移动分组/书籍信息弹层缺遮罩与面板拦截，可穿透且遮罩不关闭

- **位置/证据**：`apps/reader-desktop/ui/pages/BookshelfPage.slint:609-641`（`move-menu-open`）、`:643-700`（`info-visible`）仅外层背景 `Rectangle` + 面板 `Rectangle`，无全屏/面板 `TouchArea`；GAP-044 修复方向已要求顺带核对移动/信息/换源遮罩，本片确认前两处未接（`more-open` 有全屏 `TouchArea` 但这两处无）。
- **影响**：点遮罩空白或面板空白穿透到下层卡片/复选框/更多/拖拽落点；点遮罩不能关闭弹层。
- **修复方向（未实施）**：补全屏 `TouchArea`（遮罩点击关闭/取消）+面板内吞事件 `TouchArea`；`info-visible` 打开时与 `more-open`/移动菜单互斥；与 GAP-044/GAP-059 同批，补真实 UI 穿透回归。

### GAP-065（D+UI，P2，源码确认，待 host-b）：移动弹层打开时 Esc/返回先退出选择模式且弹层残留

- **位置/证据**：`apps/reader-desktop/src/shell/window.rs:429-438` 路由 0 优先序 `shelf_more_open` → `shelf_selection_mode` → `shelf_info_visible` → `shelf_move_menu_open`；移动菜单只能选择模式打开，Esc/返回先命中 `selection_mode` 调 `invoke_exit_shelf_selection()`；`exit_selection`/`refresh_shelf_view` 不关闭 `shelf_move_menu_open`（仅 `on_close_shelf_move_menu`/移动成功关闭，`bindings/bookshelf.rs:717-753`）；移动失败只写 `shelf_error`（被 `move-menu-open` 遮罩下不可见）。
- **影响**：Esc 一次退选择、弹层悬空且 `selected_count=0`，再点目标走空选择报错且看不到错误，需第二次 Esc；叠加 GAP-064 有穿透风险。
- **修复方向（未实施）**：`navigate_back` 把 `shelf_move_menu_open` 提到 `shelf_selection_mode` 前并做互斥；`exit_selection`/`refresh_shelf_view` 在选择关闭或已选为 0 时关菜单并清；错误在弹层内或关后全局条显示；补状态/UI 回归。

### GAP-066（D+UI，P2，源码确认）：书架换源成功后信息弹层只刷新书源，目录数/进度等仍为旧值

- **位置/证据**：`apps/reader-desktop/src/bindings/bookshelf.rs:1097-1117` `on_select_shelf_switch` 成功后 `load_shelf_book_info(&book_id)` 仅 `window.set_shelf_info_source(info.source_name.into())`；`BookshelfPage.slint:666-672` 其余 `info-title/author/chapters/progress/added` 未重绑（Feature 已更新 `shelf_info`，未投影）；现有截图只覆盖来源名/toast；`j_book_switch` 证明换源可改章节数与作者。
- **影响**：弹层仍显示旧目录数/进度/作者/加入时间，与 toast“已切换至 X（N 章）”矛盾，关闭重开才刷新。
- **修复方向（未实施）**：抽 `apply_shelf_info(window, &ShelfBookInfo)` 统一供打开信息与换源成功调用；重绑失败给可见提示；host-b 用章节数不同的目标源核对 `info-chapters`。

### GAP-067（D+E，P2，探针确认，旧库迁移边界）：0011 只改遗留真实内置行名称，摘要出现重复只读影子组且移动被拒

- **位置/证据**：`crates/xy-reader-store/src/database/migrations/0011_normalize_book_groups.sql` 仅改非法/保留/超长/重名行的 `name` 为 `'旧分组-' || substr(id,1,8)`，未改 `is_builtin`/`group_code`；`book_group_store.rs::list_group_summaries` 追加虚拟内置后再无过滤遍历 `book_groups`（历史真实内置行以 `id=Some,is_builtin=true,group_code=Some("all"/"default")` 混入）；`move_books_to_group` 校验 `is_builtin==0` 拒移。探针：`summary id=None code=all name=全部 builtin=true count=1`、`id=None code=default name=默认 count=0`、`id=Some("legacy-all") code=Some("all") name=旧分组-legacy-a builtin=true count=1`、`id=Some("legacy-default") code=Some("default") name=旧分组-legacy-d builtin=true count=0`、`move_to_legacy_builtin_err=Some("invalid data: 不能移动到内置分组")`；现有迁移测试只覆盖 `is_builtin=0` 非法名行。
- **影响**：旧库/导入库若有 `is_builtin=1` 或 `group_code='all'/'default'` 真实行，书架出现两个「全部」语义组（虚拟「全部」+只读“旧分组-…”），移动目标选中报不可见错误，书籍无法正常改名/删除。
- **修复方向（未实施）**：归一历史真实内置行为普通组（`is_builtin=0, group_code=NULL`，保留成员与唯一命名）或在摘要/移动选项过滤并把成员并入「默认/全部」口径；因 schema v11 冻结优先读时归一/修复（若新增迁移按 `XY-SPEC-006/007` 流程另立计划）；补 `is_builtin=1` 与 `group_code` 迁移测试。

### VS-17 观察项

- **OBS-037（P3，文档漂移，非缺功能）**：`XY-IMPL-022`、`XY-PLAN-006 v1.1`（VS-17 P1 条目）、`XY-DESIGN-006 §7` 仍称订阅源为“首字图标卡片网格，list-width ≥720 3 列/≥480 2 列/其余 1 列、预留 18px 滚动条”；历史提交 `413ba71` 有 `list-width` 网格，但后续 `31c9407`（`XY-IMPL-040`～`052`）已按最新整合原型改回行式 `SubscriptionSourcePane`（首字图标/名称/描述/状态，与原型 `.sub-source` 行一致），当前无 `list-width`/网格。建议在 `XY-IMPL-022` 标注已被后续 UI 系列覆盖并同步 `XY-DESIGN-006 §7`/`XY-PLAN-006` 行文。
- **OBS-038（P3，UI 卫生/可读性，待 host-b）**：`BookGroupsPage.slint:60,69-70,88-100` 输入/重命名无 `maxlength`（原型 12；后端拒超 12 安全中文）；`ScrollView height: parent.height - 210px` 在错误+成功消息同显/错误换行时可能挤压底部列表；720 截图自定义行 5 个按钮压至约 42px 宽（低于 44px 触控建议）；建议垂直弹性布局+内部滚动、前端限长、窄屏动作折行/更多菜单。
- **OBS-039（P3，反馈槽/残留状态）**：`on_filter_shelf` 不清理上一条 `shelf_message`/`shelf_error`；`on_cancel_rename_book_group` 仅清 `book_groups_error` 不清 `book_groups_message`；Feature `create_group` 在 `refresh_summaries` 失败时同时写 `operation_error` 与成功 `operation_message`（`move_group`/`rename_group` 同理），与 GAP-048/056/061 同族；建议单一反馈槽/失败清成功消息随批处理。
- **C 边界**：M2 布局设置、私密书架/书系/下载/WebDAV/导入导出/本地书入口不在 VS-17；`XY-IMPL-022 §7` 旧分组迁移命名不保证去重、拖拽仅「全部」+非选择态+无筛选、取消置顶回未手动排序区、加入时间固定 UTC+8、换源 UI 候选夹具、未读数未做等按 C；VS-12 GAP-040～045 沿用原编号不重复。

### VS-18 缺口（2026-12-28 主机 A 初检，P2，待 host-b 复核与用户确认批次）

### GAP-068（D+B+UI，P2，探针确认）：阅读页离线缓存浮层“当前章 已缓存/未缓存”口径错误

- **位置/证据**：`apps/reader-desktop/src/bindings/reader.rs:898-910` 以 `content.cached && chapter_cache_entries > 0` 判断当前章；`ChapterContent.cached` 仅表示本次读取是否命中缓存（`crates/xy-reader-store/src/reader/chapter_content.rs:122-128`），首次从源取正文后 `try_cache` 已写缓存仍返回 `cached:false`（`:87-110`）。`CacheRepository` 无按当前章 `cache_key` 的存在性查询。探针：`fresh_open_content_cached=Some(false) chapter_entries=1 binder_says_cached=false`、`current_cleared_other_present_content_cached=Some(true) chapter_entries=1 binder_says_cached=true`（详见 `19_vs18_audit.md §3`）。`XY-DESIGN-006 §1.4` 第 137 行、`XY-IMPL-051` 将该推断记为现行口径，需同步修正。
- **影响**：首次读新章刚写入缓存却显示“未缓存”；清理当前章后他章仍有缓存/部分失败残留时仍显示“已缓存”，与统计/实际不符，可能误导清理判断；不影响正文与数据安全。
- **修复方向（未实施）**：`CacheRepository`/内容缓存端口增加当前章存在性只读查询（按 `chapter_cache_key`/`book_id+chapter_id`），`project_reader_cache` 用真实存在性生成 `current_state/current_cached`，清理成功/失败后按快照重投影；同步 `XY-DESIGN-006 §1.4/§7` 与 `XY-IMPL-051`；补首次加载/仅他章残留/全清/部分失败测试；不改 schema v11。

### GAP-069（D+E，P2，源码确认）：缓存概览与清理在 UI 线程同步执行，未走 AsyncTasks

- **修复状态（2026-12-28，第五批 P4，`XY-PLAN-021 §10`）**：已实现概览/清理后台任务、缓存 busy、代次、阅读缓存浮层异步刷新与提交失败回退；`confirm_restore` 内部缓存清理保留同步语义；待真实 UI/大缓存复核。

- **位置/证据**：`apps/reader-desktop/src/bindings/maintenance.rs:238-247` `on_refresh_cache` 同步调用 `refresh_cache_overview()`；`:120-131` `confirm_clear_cache` 在确认框 UI 回调同步调用 `maintenance_mut().clear_cache(kind)`，遍历分类/全部缓存逐条 `FileBlobStore::remove` + SQLite 删行；`on_open_maintenance → load()` 与 `on_open_reader_cache → project_reader_cache` 同样同步查概览。未使用 `AsyncTasks`/请求代次（`XY-IMPL-031/032`）；违反 `XY-ARCH-011 §1.2` 硬约束 1（>16ms 操作移后台）与 §6.1（缓存清理不阻塞主线程）；同 VS-13 GAP-046（P1 同步导入/URL）、VS-15 GAP-055（P2 同步诊断导出）族。
- **影响**：缓存条目多时刷新/清理/打开维护页或离线缓存浮层阻塞 UI 线程数秒，无“正在清理”忙态、按钮不禁用可重复点击，无法取消；退出/关窗需等待同步操作返回。
- **修复方向（未实施）**：按 `XY-IMPL-031/032` 增加缓存请求代次槽（概览/清理），将读概览与清理移到 `AsyncTasks` 固定工作池，完成回 UI 线程应用快照/重投影/日志/toast；清理中禁用刷新/清理并显示忙态，过期结果丢弃；`confirm_restore` 内部清理章节缓存同样后台化或走异步入口；保留同步 Feature/Host API 供测试；补状态测试与 host-b 大量缓存性能验证。

### GAP-070（D+UI，P2，源码确认）：刷新/重载概览失败保留旧成功消息，成功与错误并存

- **位置/证据**：`crates/xy-reader-app/src/features/settings/maintenance.rs:125-139` `refresh_cache_overview` Ok 只清 `cache_error`，不清旧 `cache_message`；Err 只写 `cache_error`，同样保留旧 `cache_message`。`clear_cache` 成功先写 `cache_message` 再 `reload_overview_after_clear(true)`；`:183-203` 重载失败只写 `cache_error` 不清成功消息。`MaintenancePage.slint:294-307` 同时渲染 `cache-error` 与 `cache-message`（高度各 +30px）。与 VS-06 GAP-017（跨进页残留）为不同触发路径，同 VS-13 GAP-048、VS-15 GAP-056、VS-16 GAP-061、VS-17 OBS-039 族。
- **影响**：清理成功后刷新/重载概览失败时同屏显示绿色旧成功与红色新错误，用户无法判断当前概览是否最新；刷新成功也保留旧成功文案直到下一次操作。
- **修复方向（未实施）**：统一缓存反馈槽——`refresh_cache_overview` 任意结果先清旧瞬态 `cache_message`（或错误优先清成功），`reload_overview_after_clear` 失败清成功并保留可读错误；UI 至多一条反馈或错误优先；补 mock CacheRepository 的“成功→刷新失败”“失败→成功”测试；与 VS-06 GAP-016/017 同批回归。

### GAP-071（D+UI，P2，源码确认，待 host-b 确认遮挡）：阅读页离线缓存浮层清理失败不投影浮层错误/概览，改走全局错误条并与浮层重叠

- **位置/证据**：`apps/reader-desktop/src/bindings/maintenance.rs:132-164` 路由 Reader 时成功分支调 `project_reader_cache`，但 Err 分支只 `record_reader_log` + `window.set_error_text(message)`，不调用 `project_reader_cache` 也不写 `reader-cache-error`；`ReaderCacheSheet` 错误区绑定 `root.cache-error`（`ReaderPage.slint:1453` ← `ReaderUi.reader-cache-error`），故浮层错误区空/旧、剩余统计与当前章状态不更新。`ReaderPage.slint:1469-1474` 全局错误条位于 `y = height - 220px`、高 42px 且声明在浮层之后绘制；按 `XY-DESIGN-006 §1.4` 面板尺寸：1280×800 面板约 y=182..618、错误条 y=580..622 覆盖底部按钮区；720×520 面板约 y=54..466、错误条 y=300..342 覆盖中部。真实视觉重叠/是否阻挡操作待 host-b 截图确认。
- **影响**：用户在浮层内看不到失败原因（可能看到残留旧 `reader-cache-error`），错误横幅压在浮层上遮挡/错位；浮层条目统计与维护页快照不一致。与 GAP-016（错误内容）不同，本项是错误投影通道/布局。
- **修复方向（未实施）**：清理失败时将错误与最新概览投影到浮层自有槽（`reader-cache-error`/`subtitle`/`pill`/`current-state`/`total-line`），浮层打开时不写全局 `error-text` 或隐藏全局条；提供“从现有快照投影”函数或区分清理失败错误与刷新错误，避免 `project_reader_cache` 再次刷新时清掉失败错误；成功/失败路径统一；host-b 1280×800/720×520 用失败夹具验证错误可见不挡按钮。

### VS-18 观察项

- **OBS-040（P3，UI 可读性/布局，待 host-b）**：`MaintenancePage.slint:294-307` 缓存错误/成功均单行 `overflow: elide`，卡片高度固定按 message/error 各 +30px（`:251-255`）；当前错误含 `清理{X}缓存失败：storage error: 清理缓存失败（阶段，key=…）` 较长，720×520 会截断；改 `wrap` 后固定高度不足。建议配合 GAP-016 输出安全短中文并改弹性行高/详情，host-b 实测长文案截断与卡片高度。
- **OBS-041（P3，最新原型/文档漂移，非缺功能）**：最新整合原型账户菜单缓存说明仍写“可清理章节缓存与封面缓存；…缓存查看将在 VS-18 补齐”（`ui-prototype-paper-ink-integrated-v1.html:3441`）、模态仅“关闭/清理缓存”（`:3448`）；当前维护页已实现六分类概览/5 类清理/全部清理/汇总释放字节，超出原型旧占位。阅读页离线缓存原型（`:2922-2935`, `:7505-7530`）有逐章/缓存全部，当前按 `XY-IMPL-051` 诚实说明未接入并写当前章状态，属已登记边界；不判 D。建议同步 `XY-DESIGN-006`/`XY-PLAN-016`/最新原型注记；`XY-IMPL-023` 旧目录/旧行数记录归 GAP-004 暂停族不重复。
- **OBS-042（P3，部分清理失败进度反馈，随 GAP-016/070）**：`CacheRepository::clear` 失败即停、已删条目不回滚且不计入错误（`XY-IMPL-023 §7.3` 已登记）；Feature 失败只写“清理{X}缓存失败：…”并重载剩余概览，不告知“已清理 N 条后中断”，统计变少但用户可能以为什么都没清。建议在错误/结果中记录已清理条数与失败条目并明确“已清理 N 条，剩余清理失败”，不得显示成功文案；若改公共错误模型按 `XY-ARCH-005`/端口契约同步文档与测试。
- **C 边界**：`XY-IMPL-023 §7` 已登记无逐章明细/单章清理、无缓存全部章节、无 TTL/LRU/配额/命中率；`Other` 只随全部清理删除；失败不回滚已删条目；备份/恢复不含 `cache_entries`；`byte_size` 为写入记录值不实时扫描；`relative_path` 非法行会每次清理失败且无单行删除入口属数据损坏边界（仅登记风险）；VS-06 GAP-016/017、OBS-012～014 及 VS-12 GAP-040/VS-11 GAP-039 沿原编号不重复。

### VS-19 缺口（2026-12-28 主机 A 初检，均 P2，待 host-b 复核与用户确认批次）

- **GAP-074（D+UI，P2，源码确认）**：书架密度「舒适/紧凑」无视觉变化。`AppearanceFeature::set_shelf_density` 保存并投影 `ShelfUi.shelf-density`（`bindings/appearance.rs:54`）→ `app.slint:195 density:` → `BookshelfPage.slint:553 compact: root.density == 1`，但 `ShelfBookCard` 的 `in property <bool> compact`（`:104`）在卡片高度（`:123-124` 仅看 `show-covers`/`cover-height`/`font-scale`）、封面/标题/作者/无封面行布局与网格列数/间距（`:385-393` 仅看宽度）中 **0 处引用**；点击「紧凑 ✓」只改勾选与 DB `app_settings["appearance.settings"].shelf_density`，书架视觉完全不变。`XY-IMPL-024 §1` 仍写紧凑高度 `108/92`、大字号 `+14px`，与实现不符（E 文档漂移）。
  - **位置/证据**：`apps/reader-desktop/ui/pages/BookshelfPage.slint:104,123-124,185-315,321,385-393,553`、`ui/app.slint:195`、`bindings/appearance.rs:22-60,145-156`、`host-a/vs19_static_checks.txt`。
  - **影响**：外观设置核心档位之一为假闭环，用户切换无效果且文档宣称已通过。
  - **修复方向（未实施）**：按 `XY-DESIGN-006`/最新原型与 `XY-IMPL-024 §1` 定密度语义，在 `ShelfBookCard` 使用 `compact` 调整卡片高度/封面内边距/信息行高/网格间距（有/无封面两态协调），同步更新 `XY-IMPL-024`/相关 UI 文档，补 1280/960/720 × 100%/115% × 有/无封面真实 UI 对比与重启保持回归；不改 schema，`app.slint` 保持 ≤760，不引入硬编码颜色/字号（`ui_gate`）。
- **GAP-075（D+E，P2，源码确认；同 GAP-069 族；2026-12-28 第五批 P4 已实现后台探测/缓存/关闭封面跳过，解码仍 UI 线程每路径一次，待真实 UI 复核）**：书架本地封面在 UI 线程同步逐本读取/解码，无缓存，且关闭封面仍加载。`bindings/bookshelf.rs:38-47 load_cover_image` 对非空 `cover_url` 去 `file://` 后 `Path::is_file`+`slint::Image::load_from_path`；`shelf_items_with_query:126` 对每本无条件调用（不检查 `show_covers`）；`refresh_shelf_view:266-290` 被书架/分组/置顶/删除/移动/换源/导入/订阅恢复/备份恢复/阅读进度等 25+ UI 回调同步调用。违反 `XY-ARCH-011 §1.2` 硬约束 1（UI 线程不得执行可能 >16ms 操作）；当前书架小可能未触发，但 100～300 本/1～3MB 本地封面时每次进书架/筛选/返回重复解码卡顿与内存峰值。
  - **位置/证据**：`bindings/bookshelf.rs:38-47,98-130,266-290`、`rg refresh_shelf_view(` 25+ 命中、`XY-ARCH-011 §1.2`、`host-a/vs19_static_checks.txt`。
  - **修复方向（未实施）**：Binder 封面加载移后台任务/有界工作池 + 请求代次丢弃过期结果，按 `(path,mtime,len)` 做小缓存或 LRU；`show_covers == false` 时跳过本地封面加载；远程 http(s) 仍不抓取（C 边界）；Slint image 只在 UI 线程更新 model；补大书架压测与真实 UI 回归，不改 schema。
- **GAP-076（D+UI，P2，源码确认）**：侧栏/底栏全局主题切换保存失败时当前页面无可见错误反馈。`app.slint:156 toggle-theme()` 调用全局回调 `MaintenanceUi.set-maintenance-appearance-theme-mode(root.theme-dark ? 1 : 2)` → `bindings/appearance.rs:99-109 on_set_maintenance_appearance_theme_mode` → `AppearanceFeature::set_theme_mode`（真实接线，非假按钮）；保存失败时 Feature 保留旧值并置 `error`，`run_appearance_action:71-86` 仅 `eprintln!` 后重投影；错误只投 `maintenance_appearance_error`（`:61`），仅 `MaintenancePage.slint:154-156` 显示。在书架/发现/订阅/首页点主题切换遇到 DB 只读/磁盘满/锁失败时界面无任何可见错误、主题保持原样，用户误以为按钮失灵，只有进入维护页才看到（且可能被 elide 截断）。
  - **位置/证据**：`ui/app.slint:156`、`ui/components/AppNavigation.slint:262-282`、`bindings/appearance.rs:61,71-86,99-109`、`ui/pages/MaintenancePage.slint:154-156`、`host-a/vs19_static_checks.txt`。
  - **修复方向（未实施）**：`run_appearance_action` 失败除维护页错误槽外按当前路由/全局提供可见中文 toast/错误提示（统一 `safe_error_text`，与 GAP-016 同口径；不覆盖阅读页浮层专属错误或 shelf/explore 错误，避免 GAP-071 重叠），成功清除旧外观错误；只读 DB/失败注入真实 UI 验证当前页可见错误+旧值保持+1280/720 不遮挡。
- **VS-19 观察项**：
  - **OBS-043（P3，UI 布局/可读性，待 host-b 实测）**：`MaintenancePage.slint:125-256` 外观区固定 `height: 256px + (error != "" ? 30px : 0px)`、每行高 34px、左标签宽 92px、`PaperButton` preferred 38px（`PaperControls.slint:12`）置于 34px 行压缩；115% 大字号 `Theme.font-body=16.1px` 下 6 字「书架显示封面」约 96.6px > 92px 可能裁切；`appearance-error` 单行 22px `overflow: elide` 截断长 JSON/错误。需 host-b 在 1280×800/960×700/720×520 × 100%/115%、无错/损坏态实拍核对。
  - **OBS-044（P3，最新原型/实现/文档口径不一致，待用户确认）**：最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3413-3434` 的「外观」模态含实时预览、主题色 4 色（松绿/靛青/琥珀/绛红）、显示首页开关、恢复默认；入口为「我的→外观」/账户菜单「外观」（`:2486,3389`）。当前为 `MaintenancePage` 顶部内联「应用外观」区（主题三档/字体缩放三档/书架封面/书架密度），无预览/主题色/显示首页/恢复默认且入口形态不同。`XY-SPEC-004` VS-19 范围注记与 `XY-IMPL-024 §8` 已列为不做项/基础子集，故按 C 边界不判 D；若以最新原型为验收唯一依据，则上述属未实现项，需用户口径裁决并同步原型/设计文档或另立切片。
  - **C 边界**：Windows 注册表系统主题读取仅映射单测/非 Windows `Unknown`→浅色；不监听系统主题变化（仅启动/打开维护页/恢复后刷新）；远程封面不抓取、仅本地路径/`file://`；仅 S14/S21 基础子集；字体缩放只作用应用壳层；外观挂 `MaintenancePage` 无新 Route/迁移，schema v11；外观错误英文/JSON 细节归 **GAP-016** 同口径、跨进页瞬态消息归 **GAP-017**、错误态高度归原 **OBS-013**（已升级 **GAP-082**）不重复编号。

- **GAP-077（D+UI，P2，源码确认，待 host-b 真实 UI）**：词典浮层面板空白区点击穿透关闭。`ReaderDictionarySheet.slint` 根先声明全屏 `backdrop` TouchArea，随后 `panel := Rectangle` 内只有文本/按钮，面板本身及文本/空白区域无拦截 `TouchArea`；点击查询词行、释义、来源、底部说明等非按钮区域会落到遮罩 TouchArea 关闭浮层。兄弟浮层 `ReaderFontSettings`/`ReaderSourceOptionSheet`/`ReaderSourceGroupSheet` 均显式放 `TouchArea { }` 拦截并注释防穿透。违反 `XY-DESIGN-006 §4.8` 仅点遮罩关闭语义。
  - **位置/证据**：`apps/reader-desktop/ui/components/ReaderDictionarySheet.slint`、`ReaderFontSettings.slint`、`ReaderSourceOptionSheet.slint`、`ReaderSourceGroupSheet.slint`、`host-a/vs21_static_checks.txt`。
  - **影响**：点击面板文本/空白区域误关查词浮层（选区和操作条保留），仅按钮可稳定操作。
  - **修复方向（未实施）**：在 `ReaderDictionarySheet.slint` 的 `panel` 顶层放透明拦截 `TouchArea { }`（与兄弟浮层一致），遮罩保持其下；host-b 真实 UI 点击面板标题/查询词/释义/来源/底部说明确认不关闭、点遮罩仍关闭、Esc/关闭按钮正常；不改 `app.slint` 行棘轮与业务代码。
- **GAP-078（D+E，P2，源码确认；2026-12-28 第五批 P4 已实现取消令牌贯通端口/Store/执行器/Feature/API提交失败回退与单测，待真实慢源/worker 释放复核）**：词典查词不取消在途请求，关闭/重试/换词/离开阅读页遗留后台任务占用 `AsyncTasks` worker。`dispatch_dictionary_task` 把 `task.run()` 交给默认 4 worker 的 `AsyncTasks`，`generations.dictionary` 只丢弃过期 UI 结果；`DictionaryLookupTask` 无取消句柄；`RealDictionaryExecutor` 每条规则调用 `HttpFetcher::fetch(&request, &SourceCancel::new())`（令牌新建且永不取消）、默认 15s 超时、多条规则顺序执行，最坏 `N×15s`；快速关闭/重试/换选区可并行遗留多个后台任务占满池，拖慢搜索/详情/阅读等共用任务，退出应用亦可能等待。违反 `XY-ARCH-011 §1.2/§6.1` 后台可取消/不阻塞（§10 记录连接级取消尚未完成）。
  - **位置/证据**：`apps/reader-desktop/src/bindings/reader.rs:789-814`、`apps/reader-desktop/src/async_tasks.rs`（4 workers/256 队列）、`crates/xy-reader-app/src/features/dictionary/feature.rs`（`DictionaryLookupTask`）、`crates/xy-reader-rule/src/dictionary.rs`（`SourceCancel::new()`、`DEFAULT_TIMEOUT_MS`）、`host-a/vs21_static_checks.txt`。
  - **影响**：慢速/多条词典规则或快速连续操作时后台任务堆积/线程占满，其他异步功能排队卡顿；关闭浮层只是 UI 丢弃结果而非真正取消。
  - **修复方向（未实施）**：为 `DictionaryRepository::lookup`/`DictionaryRuleExecutor` 增加取消令牌（`SourceCancel` 或请求上下文），Binder/Feature 按查询代次创建并在关闭/重试/新查词/离开阅读页/应用退出时 cancel；`RealDictionaryExecutor` 将同一令牌传给 `HttpFetcher::fetch`，规则循环每步检查取消，过期返回静默丢弃、失败显示安全中文「查词已取消」或等价；回调保留代次防串结果；补本地慢速回环 HTTP 测试（关闭后请求中断/worker 释放、重试取消旧请求、旧结果不覆盖新结果）；不改 schema，不改 UI 结构。
- **GAP-079（D+E，P2，源码确认）**：词典查词非 `RuleFailed` 错误直拼英文前缀/内部细节。`DictionaryFeature::format_lookup_error` 仅安全格式化 `RuleFailed { failures }`（「没有规则命中，且至少一条启用规则执行失败。\n· 规则名：原因」），其他走 `format!("查词失败：{other}")`；`ReadingError::Storage` Display 为 `storage error: ...`（DB 读失败/锁/损坏时 `rules.list_rules` 返回），`InvalidInput` 为 `invalid input: ...`（空白 query 当前被 Binder 前置拦截但用例直调仍可能）。与 Feature 注释「错误统一转成可读文本（不泄露内部堆栈）」及 GAP-016/019/026 同口径不符。
  - **位置/证据**：`crates/xy-reader-app/src/features/dictionary/feature.rs`（`format_lookup_error`/相关单测）、`crates/xy-reader-model/src/error.rs`、`crates/xy-reader-store/src/dictionary/dictionary_repository.rs`（`rules.list_rules` 失败传播）、`host-a/vs21_static_checks.txt`。
  - **影响**：规则仓储读失败时词典浮层 `failed` 态暴露 `查词失败：storage error: ...`/SQLite 细节，破坏中文安全错误文案口径。
  - **修复方向（未实施）**：Feature 按动作语义映射安全中文（如规则读取失败→「查词失败：无法读取词典规则，请稍后重试」；输入无效→「请选择要查询的文字」；未知→「查词失败，请稍后重试」），原始错误仅日志；保留 `RuleFailed` 已安全规则原因；补仓储返回 `Storage`/`InvalidInput` 时无英文前缀单测；与 GAP-016/026 安全错误批次统一实现。
- **OBS-045（P3，最新原型/实现/文档口径冲突，待用户确认）**：最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:2949-2962` 词典浮层含词头+拼音+释义+来源「现代汉语词典 · 本地词库 · 不联网」+「加入生词本（原型演示）」「收起」+右上 ×，JS `irOpenDict`/`irAddWordBook`（`:7547-7635`）内置 `IR_DICT` 示例、鼠标选中 `mouseup` 直接弹浮层；当前实现遵循 `XY-DESIGN-006 §4.8`/`XY-SPEC-004` 候选 A：长按 450ms+操作条「复制｜查词」、规则驱动六态浮层、无拼音自动生成/生词本/收起、真实 http(s) 规则请求。`XY-SPEC-004` 不包含「在线词典、AI 释义、划词翻译、朗读与词典规则编辑器增强」，但未明确排除生词本/拼音展示/本地词库文案；按 C 边界/待口径登记，需用户裁决并同步原型注记或另立切片。
- **OBS-046（P3，滚动选区 UX，待 host-b 实测）**：`bindings/reader.rs:634-664 project_selection` 在滚动模式按当前视口 `cells` 求选区矩形，选区完全滚出视口时 `rect=None→(0,0,0,0)` 但 `selection-active = !text.is_empty()` 保持 true；`ReaderText.slint` 操作条仍在 `selection-active && !dictionary-open` 显示并在 `bar-x/bar-y` 取最小 8/10，固定在阅读区左上角。`XY-DESIGN-006 §4.8` 只要求「选区完全滚出视口时清空高亮矩形」，未规定操作条；host-b 实拍确认应保持（可复制/查词）还是隐藏/清选区。
- **OBS-047（P3，文档滞后/术语歧义，建议随 VS-21 文档收口）**：① `XY-SPEC-003 v1.5 §2.12` 主端口表仍写「当前实现 `FixtureDictionaryExecutor` … 不联网」，同文档 M5-3 注记已说明 `DictionaryRuleExecutor` 上移 model、真实执行器为 `xy-reader-rule::RealDictionaryExecutor`，当前桌面为 `CompositeDictionaryExecutor`（fixture + 真实）；② `XY-IMPL-026` 仍是旧 `apps/reader-slice` 同步夹具记录、旧 `ReaderPage`/`app.slint` 行数及「接入异步执行器后补取消/防抖测试」，当前已迁 `apps/reader-desktop` 并接 `DictionaryLookupTask` 异步但仍缺取消（GAP-078）；③ `XY-SPEC-004`/`XY-DESIGN-006`「不做在线词典」与当前用户配置 http(s) 词典规则真实网络请求有术语歧义，建议明确「不做内置在线词典/生词本等服务，保留用户自定义词典规则 http(s) 执行」并注明无内部滚动为已知 C 边界。
- **OBS-048（P3，跨任务系统性队列满处理，待跨任务批次确认）**：`dispatch_dictionary_task` 未检查 `state.borrow().tasks.spawn(...)` 返回 bool；`AsyncTasks::spawn` 队列满（256）/关闭时返回 false 不执行，而投影已置 Loading，之后无回调无超时永久 loading；当前全部 `tasks.spawn` 调用方同样忽略返回值，建议纳入 `XY-ARCH-011` 横切批次统一处理（队列满失败回退错误态/提示，必要时拒绝并投影），本片不单独改业务代码。**阶段 3 复核更正（OBS-051）**：`AsyncTasks::spawn` 在队列满（256）时实际溢出到一次性线程 `xy-ui-task-overflow` 并返回 `spawn(...).is_ok()`，并非队列满直接 false；仅一次性线程创建失败、线程池关闭（Disconnected）或结果 `send` 失败会丢失回调；调用方忽略 bool 的问题仍成立。


## 阶段 3 专项追溯新增登记（2026-12-28，主机 A 只读初检，待 host-b 复核）

### GAP-083（D+E，P2，源码确认，待主机 B 异常路径复核）：阅读搜索跳转/刷新当前章/保存进度/日志失败直出原始错误前缀与内部细节

- **关联范围**：阶段 3（Phase 6B 搜索/日志浮层、Phase 7 刷新/进度保存）；`bindings/reader.rs`、`crates/xy-reader-model/src/error.rs`。与 GAP-016/019/024/079 同族、不重复编号。
- **事实/位置**：`reader_open_error()`（`bindings/reader.rs:740-748`）直接取 `last_error()` 原字符串；搜索跳转失败 `:1769` 写 `跳转搜索结果失败：{error}`；刷新当前章失败 `:1995-2007` 将 `error` 原样写入 `error_text` 与 `record_reader_log("刷新", format!("刷新当前章失败：{error}"))`；刷新后进度保存失败 `:1973` 及 `:555/:630/:1163/:1336/:1554` 写 `保存阅读进度失败：{error}`；缓存清理失败写日志的 `message` 来自 Maintenance 原始错误；`ReadingError::user_message()`（`error.rs:36-41`）仅映射 `SourceFailed`，其余返回 `to_string()`，含 `chapter content unavailable:`/`storage error:`/`invalid input:` 等英文前缀/内部细节。
- **影响**：搜索跳转失败横幅、刷新/保存失败错误条、阅读日志行暴露英文前缀、SQLite/存储细节或路径；日志为会话历史会被反复看到；违反 `XY-ARCH-011 §1.2`/安全中文错误同族口径。
- **修复方向（未实施）**：Binder/Feature 按动作语义统一安全中文映射（跳转失败/刷新失败/保存进度失败/缓存清理失败），原始错误仅 stderr/诊断；`reader_open_error()` 输出安全文案或结构化错误；日志只记用户可读摘要，不记原始 Display；补异常路径单测；与 GAP-016/019/024/079 共用 `safe_error_text`/映射，不重复造轮子；不改变 schema/UI 结构。
- **验收最小集**：断网/坏源/只读 DB 触发刷新失败、删除/损坏正文触发搜索跳转失败、只读 DB 触发进度保存失败、只读/占用文件触发缓存清理失败；错误条与日志无英文前缀/路径/SQLite 细节，中文语义一致，成功路径不回归。

### GAP-084（D+UI，P2，源码确认，待主机 B 真实 UI 复核）：搜索浮层纯空白输入/正文未加载误判「没有找到匹配内容」且空态文案偏离设计规范

- **关联范围**：阶段 3（Phase 6B 搜索浮层）；`ui/components/ReaderSearchSheet.slint`、`bindings/reader.rs`、`XY-DESIGN-006 §1.4`。
- **事实/位置**：`ReaderSearchSheet.slint:126` `has-query: root.query != ""`，`:348-375` 只要 `has-query && results.length == 0` 即渲染「没有找到匹配内容」+「换一个关键词试试…」；`run_reader_search`（`reader.rs:1003-1020`）trim 后空串返回空结果/空计数，但 `:1037-1043` 回填原输入（纯空格）→ `has-query=true` 显示无结果；`content()` 为 `None` 时 count_text 置「当前章节正文尚未加载，暂无法搜索。」且 results 为空，同时仍渲染「没有找到匹配内容」空态，自相矛盾；设计规范无结果主文案为「没有找到相关内容」，未加载时只显示「当前章节正文尚未加载，暂无法搜索。」。
- **影响**：输入空格/纯空白立刻出现错误“无结果”及换词建议；正文未加载/加载失败时误报没找到；验收文案与设计规范不符，降低搜索状态可信度。
- **修复方向（未实施）**：区分三态（有效关键词为空 / 正文未加载 / 有效关键词无命中），由 Binder 投影显式状态或 UI 以 trimmed 判定；无有效词不显示结果卡片；未加载只显示未加载说明；无命中主文案改「没有找到相关内容」；保留查询输入体验；补投影/组件测试与三视口截图回归；不改 schema/后端接口。
- **验收最小集**：空格/多空格/Tab 不出现「没有找到匹配内容」；不存在词显示「没有找到相关内容」+计数；正文未加载/加载失败只显示未加载提示；正常结果/跳转/重开保留查询不回归；1280×800/960×700/720×520 × 100%/115%。

### 阶段 3 观察项

- **OBS-049（P3，性能观察；2026-12-28 第五批 P4 已实现后台扫描、预计算小写、结果上限与 loading/error 空态，待长章实测）**：`ReaderSearchSheet` `TextInput.edited` 每次击键同步 `search-requested` → `run_reader_search` → `find_text_hits`（`reader.rs:924-949` 整章 `Vec<char>` + 每位置逐字符 `to_lowercase()` 比对），约 O(章长×词长) 在 UI 线程执行，无防抖/后台/上限；普通章节应无感，超长章/IME 连续输入可能掉帧。建议后续防抖+后台/代次或预计算小写/长度上限；不占 `AsyncTasks` worker。
- **OBS-050（P3，文档/原型口径滞后，建议随阶段 3 文档收口）**：① 最新整合原型旧模态日志 `:5827` 写「最多保留最近 80 条」、阅读浮层 `:7544` `slice(0,20)`，`XY-DESIGN-006 §1.4`/实现/`XY-IMPL-051 §6` 为 30 条且 §6 只记原型 20 条，未涵盖旧模态 80 条，建议原型清理旧日志并统一 30 条；② `XY-IMPL-050` 翻页子页/验收仍写上下滚动弱化 toast，未加 `XY-IMPL-053` Phase 7 后续注记；③ `02_ui_delta_matrix` 阶段 3 待复核行已在本轮更新。
- **OBS-051（P3，OBS-048 事实更正；2026-12-28 第五批 P4 已实现 worker 统计/catch_unwind/worker=0 overflow 与全部生产调用方检查 spawn 返回值及失败回退，待真实线程失败路径复核）**：`AsyncTasks::spawn` 队列满 256 时溢出到一次性线程 `xy-ui-task-overflow` 并返回 `is_ok()`，非直接 false；`with_workers` 忽略 worker spawn 失败、`:81` 忽略 `results.send` 失败，仅这些/池关闭场景丢回调；调用方统一忽略 `spawn` bool 仍成立，建议 `XY-ARCH-011` 横切批次统一处理失败回退/拒绝提示。`native_source/cache.rs:88` 最佳努力 upsert 与 `reader_render.rs:283` 预取错误丢弃属 C 边界/性能路径，不另立编号。


## UI 专项项登记（不占 GAP/OBS 编号；阶段 3 补充，2026-12-28）

- **UI-P1-01（Phase 1 根壳/共享控件）**：桌面 4 项/窄屏 5 项导航、账户菜单 9 项、共享控件/token、`app.slint` 门禁；静态 9 项回调均非 no-op（书源→VS-03，规则/字典规则→VS-09/21，6 项维护入口→VS-06 B 已验），`ui_gate` 742 0/0；待 host-b 阶段 3 补 9 项逐点击/三尺寸/115% 截图；无新 GAP。
- **UI-P4-01（Phase 4 订阅资源详情/舞台）**：Route16/17 已登记 `XY-ARCH-008`/`XY-SPEC-003 v1.5`；VS-05 已归档 `main d378c6a`，GAP-013～015/OBS-009～011 保留；待 host-b 阶段 3 补三尺寸/115%/逐级返回/Alt+Left/重启恢复；无新 GAP。
- **UI-P6-01（Phase 6A/6B 阅读回归浮层族）**：目录书签抽屉、三点菜单 6 项、换源主弹层/菜单/选项/分组、字体详情、词典六态各走主路径与 Esc/遮罩；已有分项缺口编号保持；无新增 GAP。
- **UI-P7-01（Phase 7 回归覆盖）**：`XY-IMPL-052 §5` 未逐项重放项（订阅四类舞台/书源导入/账户菜单其他子页/词典六态）由阶段 2/3 host-b 证据补证并汇总；属证据覆盖项（C/E），不伪造通过；无新代码缺口。
- 详表：`23_ui_increment_trace_matrix.md §2～§5`；证据 `host-a/stage3_ui_increment_checks.txt`、`host-a/stage3_callback_wiring.txt`。

## 当前优先级建议（供确认）

- 业务行为修复：**GAP-001、GAP-005、GAP-006、GAP-007 均已修复关闭**（GAP-001 见 `XY-IMPL-058`，GAP-005/006/007 见 `XY-IMPL-059`；后者经主机 B 复核并合入 `main`，VS-03 审升级为 A）。
- **VS-04 已完成并判定为 A（GAP-008～011 + OBS-008 + N1～N3 全部关闭，`XY-IMPL-060`）**：`GAP-012` 按用户决定移交 VS-16；`OBS-005` 随 GAP-004 暂停，`OBS-003`/`OBS-004②`/`GAP-004` 保持暂停，`OBS-006`/`OBS-007` 未纳入。
- **VS-05 初检新增候选（待用户确认批次与优先级）**：**GAP-013（D-P1）** 文章手动标记已读失效/单页不可达建议优先；**GAP-014（D/E-P2）** 订阅错误文案安全中文与持久化同步；**GAP-015（D/UI-P2）** 添加成功弹窗/选中/筛选对齐原型（待 host-b 真实 UI 确认后定级）；OBS-009 文案可与 GAP-015 同批，OBS-010/011 非阻断可后续/阶段 3 决定。VS-05 暂不判 A，待主机 B 复核与用户确认修复方案。
- **VS-06 主机 B 复核新增候选（待用户确认批次与优先级，2026-12-28）**：**GAP-016（D/E-P2，确认）** 维护页错误文案安全中文（备份/恢复/诊断/缓存/外观）建议与 GAP-014 同口径统一；**GAP-017（D/UI-P2，确认）** 关闭重进虚假「已取消恢复」/瞬态消息残留；**GAP-080（D+UI-P2，真实 UI 确认，原 N1）** 错误条位于滚动首行、底部失败不可见且成功外观操作后旧错残留；**GAP-081（D+UI-P3，真实 UI 确认，原 N2）** 0 条缓存分类「清理」按钮未禁用；**GAP-082（D+UI-P3，原 OBS-013 升级）** 诊断卡固定 104px 按钮压缩贴底；OBS-012 诊断路径文案确认、OBS-014 备份累积/同步解析确认属非阻断观察；VS-06 暂不判 A。
- **VS-07 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-018（D/UI-P2）** 首页阅读记录错绑/“全部记录”错绑/维护页入口“查看书架”错路由；**GAP-019（D/E-P2）** 首页错误文案安全中文（与 GAP-011/014/016 同口径统一）；**GAP-020（D/E-P2）** 今日一句写死原型引文/《山河入卷》第二章需产品定夺真实摘录或诚实空态并修正文档；**GAP-021（D/UI-P2）** 损坏 goal 阻断本地聚合与 stale 语义修正；OBS-015（取消编辑残留校验错误）、OBS-016（本地日期汇总失败/标记读错吞错）、OBS-017（推荐空词/真源/部分源失败边界）、OBS-018（记录时长/第 0 章/默认文案小口径）属非阻断观察；VS-07（含 VS-14/VS-20 综合初检）暂不判 A。
- **VS-08 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-022（D/UI-P2）** 独立书签页「← 书架」实际回维护页（修复取向：保留返回栈改动态/「← 返回」或显式回书架，与 GAP-018(c) 同族统一口径）；**GAP-023（D/UI-P2）** 独立页说明排序与实际最近更新排序相反（建议改文案与 `XY-IMPL-009` 一致，或改全局查询分组）；**GAP-024（D/E-P2）** 书签错误文案直出英文前缀/UUID（建议与 GAP-014/016/019 合并统一安全错误文案批次）；OBS-019（excerpt 模糊恢复未实现/偏移超长仅 clamp，规范偏差）、OBS-020（旧成功条在删除失败时可能残留）属非阻断观察；`偏移 N/按章节与偏移排序` 为 `XY-IMPL-020 §7.2` 已登记 C 边界不判 D（如需对齐最新原型“第 N 屏”另立页号映射任务）；VS-08 暂不判 A。
- **VS-09 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-025（B/D-P2）** 词典规则编辑重名直出 SQLite UNIQUE 错误（Store UPDATE 分支补 UNIQUE→中文领域错误，补新增/编辑重名集成测试）；**GAP-026（D/E-P2）** 规则错误文案直出英文前缀/正则多行解析/内部 ID/SQLite 细节（与 GAP-014/016/019/024 合并安全错误文案批次，RuleFeature+Binder 统一 `safe_error_text`，清旧成功条）；**GAP-027（D/UI-P2）** 规则编辑「取消」/Esc/Alt+Left 误关整页（拆分取消编辑与关闭页，补宽窄屏回归）；**GAP-028（D/UI-P2）** 规则页结构与最新整合原型偏离、未登记对齐验收（建议后续 UI 对齐批次：分组单列表+右侧开关+右栏规则类型/匹配模式/重置，保留词典/TXT/超时等真实字段，统一术语与说明文案，先补设计口径）；**GAP-029（D/UI-P2）** 编辑器字段仅 placeholder、超时/排序无可见标签、匹配模式占位歧义（与 GAP-028 同批先补可见标签/单位/多行文本域）；OBS-021（旧成功条与错误并存，随 GAP-026 清理）、OBS-022（timeout_ms 存而未用，待产品确认）、OBS-023（TXT 章节/卷名坏正则保存不校验，待确认是否补校验）非阻断观察；规则导入导出/调试/高亮/订阅属 C 范围外，下游执行归 VS-10/13/21；VS-09 暂不判 A。
- **VS-10 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-030（D+B-P2）** 刷新/重试当前章作用域按过滤后标题重判（保留原章对象/原始标题供过滤，补标题净化+作用域首次/刷新/重试一致测试）；**GAP-031（D+B-P2）** 同 sort_order 启停/编辑顺序漂移（统一稳定次级排序，不用可变 `updated_at`，补启停不变测试）；**GAP-032（B+D-P2）** 历史/外部空 pattern 正文膨胀（运行期跳空模式+告警，补历史数据测试，schema 变更另立）；**GAP-033（D+E-P2）** 规则读取失败静默降级（端口错误/告警通道+UI 非阻断提示+日志）；**GAP-034（D/UI-P2）** 最新整合原型阅读选项「替换净化」手动重净入口缺失（动态启用条数/手动重净用例/ReaderUi 绑定/toast，按最新原型与纸墨 token）。OBS-025 续读偏移漂移需产品口径，OBS-026 性能/OBS-022 超时字段后续另议；VS-10 暂不判 A。
- **VS-11 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-035（D/UI-P2）** 换源选项 8 项仅会话状态不传后端、toast 假生效（定义 `SwitchOptions` 传 UseCase，逐项落进度/分组排序/自定义封面/标签/备注简介/作者/阅读设置/删除章节，schema 变更另立计划；短期不接后端须诚实 toast）；**GAP-036（D/UI+E-P2）** 顶部菜单校验作者/加载详情 no-op、菜单与选项切换不写日志（菜单四项真实驱动候选加载/校验/显示并补 `record_reader_log`）；**GAP-037（D-P2）** 520ms 逐条校验本地计时按初始章数枚举（补后端校验用例/事件/原因/取消，或如实标未校验）；**GAP-038（D/E-P2）** 错误文案直出英文前缀/detail_key（与 GAP-011/014/016/019/024/026 合并安全错误批次，Feature/Binder 统一 `safe_error_text`，清失败旧消息 OBS-028）；**GAP-039（B/D-P2）** 换源后旧章节缓存孤儿/删除已下载章节无后端（换源事务清旧章缓存并按选项全清，补先缓存再换源测试）；OBS-027 详情失败候选丢弃/目录失败无原因随 GAP-037 处理，OBS-028 旧消息残留随 GAP-038 处理；VS-11 暂不判 A。
- **VS-12 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-040（D+UI+E-P2）** 先定删除/移出口径——对齐原型“移出保留本地文件/进度缓存”（需模型/存储小改、schema 变更另立计划）或保留硬删并清章节缓存，避免三方口径冲突与孤儿；**GAP-041（D/UI-P2）** 搜索「收起」清空 query 并重载/隐藏，补真实 UI 回归；**GAP-042（D/UI-P2）** 置顶卡禁用拖拽/落点并禁必然失败拖拽；**GAP-043（D/E-P2）** 书架错误文案统一 `safe_error_text`（与 GAP-014/016/019/024/026/038 合并批次）；**GAP-044（D/UI-P2）** 确认遮罩加 `TouchArea` 拦截并顺带核对移动/信息/换源遮罩；**GAP-045（D/UI-P2）** 空分组空态区分并对齐原型；OBS-029 原型菜单/管理弹层与 OBS-030 置顶标记重复/文档滞后可随后续 UI 批次或文档收口；VS-12 暂不判 A。
- **VS-13 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-046（D+E-P1）** 导入/添加 URL 在 UI 线程同步执行（真实源网络抓取+本地 TXT 多次整本解码），建议优先后台任务化；**GAP-047（D+E-P2）** 导入错误文案安全中文（与 GAP-011/014/016/019/024/026/038/043 同理念统一 `safe_error_text`）；**GAP-048（D+UI-P2）** 成功提示残留与错误条并存（失败清 `message` 或单一反馈槽）；**GAP-049（D+B-P2）** URL 重导更新目录后进度/书签 `chapter_id` 重定位（复用本地重导 `relocate_*`）；**GAP-050（D+B+UI-P2）** 卷规则 `is_volume` 卷条计数/目录/打开语义统一；**GAP-051（D+B-P2）** 本地路径规范化幂等去重；**GAP-052（D+UI+E-P2）** 与产品确认「添加本地书籍」模态/独立页口径并同步设计/架构文档（原生选择器/EPUB/多选为边界）；**GAP-053（D+B+UI-P2）** 确认本地导入「文学」优先归组与成功关闭/toast。OBS-031/032 可随 GAP-046 或文档同步处理。
- **VS-15 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-054（D+E-P2）** 补全 22 张表口径计数+平台能力矩阵摘要+最近错误摘要并对齐 `XY-ARCH-011 §5.2`/`XY-IMPL-016`；**GAP-055（D+E-P2）** 诊断导出移入 AsyncTasks+在途禁用/防重（建议与 VS-06 GAP-016/017 同批，顺带处理诊断目录错误/旧成功提示）；**GAP-056（D+UI-P2）** 失败分支清旧 `diagnostics_message`（与 GAP-016 一起回归）；OBS-033 随修（报告行脱敏、临时+rename/唯一后缀、更新 `XY-IMPL-016`）。
- **VS-16 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-057（D+UI-P2）** 刷新源书单失败被吞/虚假成功（建议与 GAP-012 同批：统一成功/失败反馈状态，先修失败传播再处理消息展示）；**GAP-058（D+UI-P2）** 分组筛选滞留空白（`apply_entries` 校正 `group_filter` + 空态兜底，与 GAP-060 同批状态机）；**GAP-059（D+UI-P2）** 编辑来源弹层遮罩拦截+响应式高度（与 GAP-044 同批核对遮罩穿透）；**GAP-060（D+UI-P2）** 放弃编辑确认续动作/未脏不弹确认；**GAP-061（D+UI-P2）** `entries_message`/`entries_stale` 接 UI 并统一清理旧成功消息（与 GAP-048/056 同反馈槽模式）；**GAP-062（D+B+E-P2）** 发现缓存随源更新失效（含内存分类/书单清理）；**GAP-012** 既有 P2 与上述同批关闭；OBS-034～036 随批次/文档同步或后续 UI/性能批次处理；VS-16 暂不判 A。
- **VS-17 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-063（D+UI+E-P2）** 分组管理独立页/「默认」vs 最新原型模态/「未分组」/本数 toast/限长先定口径再改 UI 与文档；**GAP-064（D+UI-P2）** 移动分组/书籍信息弹层遮罩与面板拦截（与 GAP-044/059 同批）；**GAP-065（D+UI-P2）** 移动弹层 Esc/返回优先关闭弹层并同步退出选择清理；**GAP-066（D+UI-P2）** 换源成功后 `apply_shelf_info` 全字段刷新；**GAP-067（D+E-P2）** 遗留真实内置行归一（修摘要/移动目标拒移，补迁移测试）；OBS-037 文档标注与同步、OBS-038 布局/限长卫生、OBS-039 单一反馈槽可随批或文档收口。建议先修 GAP-066/067（改动小、探针/源码确定），GAP-064/065 与遮罩族合并，GAP-063 先确认口径；VS-17 暂不判 A。
- **VS-18 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-068（D+B+UI-P2）** 当前章已缓存按本次命中+总条目推断（补当前章存在性查询+重投影，修正 `XY-DESIGN-006`/`XY-IMPL-051`）；**GAP-069（D+E-P2）** 缓存概览/清理/打开页同步 UI 线程（走 AsyncTasks 代次槽+忙态防重，与 GAP-046/055 同批）；**GAP-070（D+UI-P2）** 刷新/重载失败旧成功与错误同屏（统一缓存反馈槽，与 GAP-017/048/056/061 同批）；**GAP-071（D+UI-P2）** 阅读页浮层清理失败不投影浮层错误/概览且全局条重叠（投影浮层错误槽、防刷新清错、浮层打开隐藏全局条，待 host-b 截图确认）；OBS-040 布局/截断、OBS-041 原型旧占位/文档同步、OBS-042 部分清理失败条数可随批/文档收口。建议先做 GAP-068+070（相对独立、可测试），GAP-071 随 GAP-069 阅读页/维护页后台化与投影重构同批；VS-18 暂不判 A。
- 可选项经用户确认三项一起暂停（2026-12-27，保留登记）：OBS-003（文案/可访问性）、OBS-004②（导入成功前未保存确认）、GAP-004（历史文档路径/旧环境变量名注记）；本轮未混入；host-b 的 OBS-001/OBS-002 不作为业务修复候选。
- **VS-19 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-074（D+UI-P2）** 书架密度紧凑无视觉变化（先按 `XY-DESIGN-006`/`XY-IMPL-024` 定语义，卡片使用 `compact` 并同步文档/真实 UI 对比）；**GAP-075（D+E-P2）** 书架本地封面 UI 线程同步逐本加载、关闭仍读（后台加载+代次+小缓存/`show_covers=false` 跳过，与 GAP-069/046/055 同批）；**GAP-076（D+UI-P2）** 全局主题切换保存失败仅维护页可见（当前页可见中文反馈、旧值保持、不覆盖阅读浮层错误，与 GAP-016 同口径）；OBS-043 布局/裁切待 host-b 实测后决定是否并入文案/布局批次，OBS-044 需用户确认最新原型完整体验 vs 已登记基础子集口径。建议先做 GAP-074+076（改动小、独立），GAP-075 与 UI 线程 I/O 族合并；VS-19 暂不判 A。
- **阶段 3 初检新增候选（待用户确认批次与优先级，待 host-b 复核，2026-12-28）**：阶段 3 已补齐 Phase 0–7 UI 增量矩阵与 UI-P1-01/UI-P4-01/UI-P6-01/UI-P7-01 四个专项项，均无新 D 缺口、不占 GAP/OBS 编号，仅需 host-b 阶段 3 补真实 UI 证据；**GAP-083（D+E-P2）** 阅读搜索跳转/刷新/保存进度/日志错误统一安全中文（与 GAP-016/019/024/079 合并）；**GAP-084（D+UI-P2）** 搜索浮层区分空白/未加载/无命中三态并改「没有找到相关内容」（改动小、纯 UI 投影，可先修）；OBS-049 搜索逐键同步扫描待长章实测，OBS-050 文档/原型日志上限与 `XY-IMPL-050` 注记同步，OBS-051 仅更正 OBS-048 事实记录；阶段 3 暂不判定整体 A，主机 B 复核提示词见 `22_stage3_audit.md §7`（排在 VS-21 后）。
- **VS-21 初检新增候选（待用户确认批次与优先级，待 host-b 复核）**：**GAP-077（D+UI-P2）** 词典浮层面板空白区点击穿透关闭（加面板拦截 TouchArea，与遮罩族 GAP-044/059/064 同批回归，改动小可先修）；**GAP-078（D+E-P2）** 查词后台取消令牌贯通（`DictionaryRepository`/`DictionaryRuleExecutor`/`RealDictionaryExecutor`/Feature/Binder，关闭/重试/换词/离页/退出取消并释放 worker，与 `XY-ARCH-011` 连接级取消横切项同批，需慢速回环复核）；**GAP-079（D+E-P2）** 非 `RuleFailed` 错误安全中文映射（与 GAP-016/019/026 安全错误文案批次合并）；OBS-045 需用户裁决最新整合原型词典浮层（拼音/生词本/收起/本地词库/鼠标触发）vs `XY-DESIGN-006 §4.8` 候选 A 口径并同步原型/文档；OBS-046 待 host-b 滚动选区实测；OBS-047 文档同步可随本片收口；OBS-048 归跨任务批次；VS-21 暂不判 A。
- 文档/卫生项：GAP-002、GAP-003、GAP-004 可在最终汇总时一并收口，不与业务修复混提。


## 第二批（P1 安全错误文案批）修复状态（2026-12-28，`task/ui-backend-fix-a`）

- **状态口径**：均已完成源码修复与轻量验证，**待大内存/真实 UI 复核后再关闭**；本机未构建桌面壳、未跑根全量。
- **GAP-014**：`SubscriptionFeature`/`RefreshSubscription` 安全中文映射，Binder 直接展示安全投影，不再重复动作前缀；刷新失败原因持久化不含 URL/英文前缀/内部细节。
- **GAP-016**：`MaintenanceFeature` 全操作与 `AppearanceFeature` 错误投影走安全中文；诊断成功提示统一「诊断报告已导出」；维护/导出 Binder 不再用原始 `to_string()` 覆盖。
- **GAP-019**：`HomeFeature` 本机聚合/推荐/每日目标错误安全化；首页打开失败继续使用阅读安全错误。
- **GAP-024**：`BookmarkFeature` 与书签 Binder/阅读抽屉错误安全化。
- **GAP-025**：`rule_store.rs` 词典规则插入/更新 UNIQUE 转中文 `DataError::Invalid("词典规则名称已存在，请换一个名称")`。
- **GAP-026**：`RuleFeature` 与规则 Binder 删除/启停/保存/加载错误安全化。
- **GAP-038**：`BookSwitchFeature` 与换源 Binder 候选加载/切换错误安全化，不暴露 `detail_key`/英文前缀。
- **GAP-043**：`BookshelfFeature` 与书架 Binder 全操作错误安全化。
- **GAP-047**：`ImportBookFeature` 本地导入与 URL 添加错误安全化。
- **GAP-079**：`DictionaryFeature` 非 `RuleFailed` 错误安全化，`RuleFailed` 保留规则名与短中文原因。
- **GAP-083**：`ReaderFeature` 与阅读 Binder 保存进度/结束会话/打开章节/搜索跳转/刷新等错误安全化。


## 第三批（P2 弹层/返回/反馈槽批）修复状态（2026-12-28，`task/ui-backend-fix-a`）

- **状态口径**：均已完成源码/静态接入与轻量验证，**待大内存/真实 UI 复核后再关闭**；不宣称已通过真实点击/滚动/焦点验收。
- **GAP-027**：规则编辑取消/Esc 改 `RuleNavAction::CancelEdit`，只关闭并重置编辑器，不退出规则页；脏修改仍先确认。
- **GAP-044 / 064 / 059 / 077**：书架删除确认整卡拦截；移动/信息浮层背景关闭+面板拦截；发现源编辑背景取消+面板拦截+自适应高度 ScrollView；词典浮层面板拦截。
- **GAP-060 / 065**：发现页确认后继续原动作（取消编辑/打开书源/关闭发现），仅脏表单确认；书架返回优先关移动浮层，选择关闭/归零/失败时自动关菜单并显示错误。
- **GAP-033**：替换净化读取失败/无效规则返回降级 warning，完整正文仍可读；阅读页顶部警告条与快照透传已接，原始缓存不改写。
- **GAP-017 / 048 / 056 / 061 / 070 / 080**：维护页进页清瞬时反馈、导入失败清旧成功消息、诊断/备份反馈互斥、发现页成功/过期提示接入、维护错误条移出滚动区；槽位互斥与滚动可见性待真实 UI 复核。
- **GAP-071 / 076**：阅读缓存清理失败投影浮层专属错误；外观保存失败走根壳全局轻量提示，不覆盖页面专属错误槽。


## 第四批（P3 缓存/维护/小修批 + GAP-084）修复状态（2026-12-28，`task/ui-backend-fix-a`）

- **状态口径**：均已完成源码/静态接入与轻量验证，**待大内存/真实 UI 复核后再关闭**；不宣称已通过真实点击/窄屏视觉验收。
- **GAP-068**：`CacheRepository::chapter_cached(book_id, chapter_id)` + Store `chapter_cache_key_for` + App `ChapterCacheExists`/Host `chapter_cached`；阅读缓存浮层当前章按真实缓存键查询，清理后立即正确显示已缓存/未缓存/状态暂不可用/未加载。
- **GAP-081**：`CacheKindRow.enabled` 由 `is_clearable && entry_count > 0` 投影，0 条清理按钮禁用，Other 仅展示；新增 `maintenance_cache_rows.rs` 投影单测（桌面壳 check 编译通过，未在 4 GiB 主机链接执行）。
- **GAP-082**：诊断卡高度 128px（消息 +28px），为 38px 按钮与文案留足空间。
- **GAP-023 / 041 / 042 / 045 / 074**：书签文案对齐最近更新；搜索收起清空查询并刷新；置顶卡片禁用拖拽/DropArea；书架空态区分全局/分组/搜索并接线 active-group-code；紧凑密度压缩卡片与网格且有/无封面协调，舒适模式保持。
- **GAP-084**：搜索浮层新增 `empty-kind` 区分空闲/结果/无命中/正文未加载，未加载不再误报“没有找到匹配内容”。
- **补记**：同步修正 `q_cache_maintenance::clear_cache_failure_keeps_row_and_reports_readable_stage` 对第二批安全错误文案的旧断言（错误对象仍含 key/阶段；UI 错误不泄露内部细节）。

## 修复进展（2026-12-28 第一批）

WIN-001～WIN-010 首版与 CHAIN-01/02/04 首轮修复已落地并通过静态门禁（待真机复核），WIN-009 详情页签已支持全部字段编辑保存（含「允许修改作者名」）；CHAIN-05 明确后置独立阶段。证据见 `docs/test/evidence/windows-real-machine-20261228/04_fix_wave1_wave3.md`。
