# XY-PLAN-021：UI 后端闭环缺口第一批修复方案 v1.0

- 日期：2026-12-28
- 基线：合并 `main`（含 VS-05 主机 B GAP-072/073）与 `task/stage3-audit-a @ c5664be` 后的修复基线
- 分支：`task/ui-backend-fix-a`
- 依据：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`

## 1. 用户确认口径（2026-12-28）

| 项目 | 口径 |
|---|---|
| GAP-040 | B：保留硬删除语义，删除书籍时同步清理章节缓存；原型“移出保留进度”保留为后续目标 |
| GAP-063 | A：保留 S10 独立页与“默认”命名、重命名/排序；补前端 12 字限长、删除本数提示、按钮布局；原型模态保留为后续 |
| GAP-052 | B：保留独立导入页与 URL 表单，统一命名/反馈；原型模态保留为后续 |
| OBS-044 | B：保留维护页基础外观子集；完整“外观”模态保留为后续 |
| OBS-045 | B：保留规则驱动查词与长按操作条；拼音/生词本/收起/本地词库标为原型演示或后续 |
| OBS-050 | A：日志统一 30 条，清理原型 80/20 冲突并补 `XY-IMPL-050` 注记 |
| GAP-020 | B：保留“今日一句”卡片位置，无真实数据时显示诚实空态 |
| GAP-035 | B：仅启用阅读进度、分组排序、作者、删除已下载章节；其余 4 项隐藏/禁用并标暂未支持 |
| GAP-072 | B：消息条悬浮显示，不推挤底部操作按钮；窄屏遮挡需真实 UI 复核 |
| GAP-073 | A：已读文章保存进度不回退，保留原/最大进度 |
| GAP-022 | A：保留返回上一页语义，书签页按钮改为动态“返回” |
| OBS-046 | B：选区滚出视口隐藏操作条但保留选区，滚回后恢复 |
| OBS-012 | A：诊断导出成功提示不显示绝对路径，仅提示“诊断报告已导出”，并清旧消息 |
| 原型差异处理 | 与原型不一致的已确认口径保留原型内容并加“当前实现/后续完善”注记，不删除原型能力、不误判为遗漏 |

## 2. 原型与文档注记

- 最新整合原型末尾追加 HTML 注释形式的“当前实现口径注记”，不修改既有演示内容与既有行号。
- 涉及设计/实现记录：`XY-DESIGN-004/006`、`XY-ARCH-008`、`XY-SPEC-003/004`、`XY-IMPL-003/004/012/013/024/026/042/044/049/050/051/052`。

## 3. 批次划分

1. **P0（第一批）**：原型/文档注记 + 暂停项恢复：GAP-004、OBS-003、OBS-004②、OBS-005。
2. **P1 安全错误文案批（A）**：GAP-014/016/019/024/025/026/038/043/047/079/083。
3. **P2 弹层/返回/反馈槽批（C+D）**：GAP-027/044/059/060/064/065/077 与 GAP-017/033/048/056/061/070/071/076/080。
4. **P3 缓存/维护/小修批**：GAP-068/081/082 及 GAP-023/041/042/045/074（实施时纳入阶段 3 新增 GAP-084）。
5. **P4 UI 线程后台化与取消批（B）**：GAP-046（P1 先做）/055/069/075/078 + OBS-049/051。
6. **P5 切片业务批**：订阅（013/015/072/073）、首页（018/020/021）、书签（022）、规则（028～032/034）、换源（035～037/039）、书架（040/063/066/067）、导入（049～053）、诊断（054）、发现（012/057/058/062）。
7. **P6 文档收口**：缺口状态、证据索引、总索引版本与真实 UI 复核清单。

## 4. 第一批（P0）范围与实施

- GAP-004/OBS-005：在 `XY-IMPL-003/004/049` 顶部增加旧→新路径、crate、环境变量与测试命令映射注记，不改历史验收结论。
- OBS-003：`SourcePage.slint` 返回图标 `description` 由「返回发现」改为「返回」。
- OBS-004②：新增 `SourceNavAction::OpenImport`，复用 `PendingConfirm::DiscardSource`；有未保存编辑时打开导入先确认“放弃修改？”，取消不打开、确认才打开导入弹窗。
- 原型注记：在最新整合原型末尾追加已确认口径注释。

## 5. 约束

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-006` 纸墨 token、最新整合原型与 `app.slint ≤760`。
- schema 保持 v11；不新增依赖、不改 `Cargo.lock`。
- 仅推 `task/*`；禁止 force、直接推 `main`、改写历史；主工作区不做 merge/rebase。
- 本机 2 vCPU / 4 GiB / 0 Swap：只能串行低内存验证；不构建桌面壳、不跑真实 UI，受影响项标“已实现，待真实 UI 复核”。

## 6. 验证与完成标准

- `cargo fmt --all -- --check`、`ui_gate.py`、`engine_gate.py` 0/0；
- `cargo test -p xy-reader-app --lib --offline -j 1 -- --test-threads=1`；
- 静态检查 `SourceNavAction::OpenImport` / `DiscardSource` 接线与 `description` 文案；
- 证据写入 `docs/test/evidence/ui-backend-fix-20261228/host-a/`；
- 文档同步后提交并推送 `task/ui-backend-fix-a`。


## 7. 第二批（P1 安全错误文案批）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-014（订阅）、GAP-016（维护/外观）、GAP-019（首页）、GAP-024（书签）、GAP-025（词典规则重名 SQLite）、GAP-026（规则）、GAP-038（换书源）、GAP-043（书架）、GAP-047（本地导入/添加 URL）、GAP-079（词典查词）、GAP-083（阅读）。
- 共用映射：`crate::safe_error_text(error, fallback)`；`SourceFailed` 保留结构化 `failure.user_message()`，短中文 `InvalidInput`/`ContentUnavailable` 安全保留，其余回落动作级中文并在内部记录原错；不改全局 `ReadingError::user_message()`。
- 实施要点：
  - GAP-014：`SubscriptionFeature` 5 个入口与 `RefreshSubscription` 持久化失败原因改安全中文；`bindings/subscription.rs` 直接展示安全投影，去掉重复动作前缀。
  - GAP-016：`MaintenanceFeature` 加载/概览/清理/备份/恢复/诊断统一安全文案；诊断成功文案改「诊断报告已导出」（提前落地 OBS-012 文案）；`AppearanceFeature` 加载/校验/保存错误同步安全映射；维护 Binder 导出错误不再 `to_string()` 覆盖安全投影；外观 Binder 经 `clean_error_text` 不再剥出解析细节。
  - GAP-019：`HomeFeature` 加载、推荐失败、每日目标保存/清除改安全中文；首页 Binder 保留统一动作前缀。
  - GAP-024：`BookmarkFeature` 5 处与书签 Binder/阅读抽屉删除改安全中文；内部原错不进 UI。
  - GAP-025：`rule_store.rs` 新增 `map_dict_rule_err`，`dict_rules` 插入/更新遇 SQLite UNIQUE 转 `DataError::Invalid("词典规则名称已存在，请换一个名称")`。
  - GAP-026：`RuleFeature` 删除/启停/保存/加载与规则 Binder 删除/启停改安全中文。
  - GAP-038：`BookSwitchFeature` 候选加载/切换与换源 Binder 预检改安全中文，UI 不暴露 `detail_key`/英文前缀。
  - GAP-043：`BookshelfFeature` 分组/汇总/操作错误与书架 Binder 删除/置顶/移出/移动/排序/换源/返回改安全中文。
  - GAP-047：`ImportBookFeature` 本地导入与 URL 添加失败改安全中文。
  - GAP-079：`DictionaryFeature::format_lookup_error` 仅 `RuleFailed` 列规则名与短中文原因，其余走安全中文兜底「查词失败，请稍后重试」。
  - GAP-083：`ReaderFeature` 打开书籍/章节、加载章节、更新视口、应用设置、保存进度、结束会话全部改安全中文；`bindings/reader.rs` 对应错误提示与日志统一映射，`reader_open_error` 只读取安全 `last_error`。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema 保持 v11、不新增依赖、不改 `Cargo.lock`、不改 `Cargo.toml`；`engine_gate` G5 行数基线保持不抬高（通过别名/紧凑调用控制）；`app.slint` 仍 742 行（≤760）。
- 验证：根/桌面壳 `cargo fmt --check` 0；`xy-reader-app --lib` 30/0；`xy-reader-store --lib` 20/0；`ui_gate` 742 0/0；`engine_gate` v1.6 0/0；schema 最新迁移 0011（v11）；静态检查目标 Feature/Binder 无 `user_message()` 直出（见 `second_batch_*` 证据）。
- 未完成边界：本机 2 vCPU/4 GiB/0 Swap 无法构建 `apps/reader-desktop`，真实 UI 失败态/成功提示同屏/旧消息清理（尤其 GAP-016/019/047/083）与根全量测试待大内存主机集中复核；不宣称第二批全部 UI 项关闭。


## 8. 第三批（P2 弹层/返回/反馈槽批）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：弹层与返回 GAP-027/044/059/060/064/065/077；反馈槽与降级提示 GAP-033/017/048/056/061/070/071/076/080。
- 弹层/返回：
  - GAP-027：新增 `RuleNavAction::CancelEdit`；规则编辑「取消」/Esc 只关闭编辑器并重置表单，保留规则列表页；未保存修改仍先走“放弃修改？”确认，确认后仅取消编辑不退出规则页。
  - GAP-044：书架卡删除确认层增加整卡 `TouchArea` 拦截，避免确认/取消点击穿透到卡片/书架。
  - GAP-059：发现源编辑浮层增加背景点击取消与面板点击拦截；固定 396px 改为 `min(height-48px, 396px)` 自适应，内容区 ScrollView，保存/取消固定底部。
  - GAP-060：`PendingConfirm::DiscardExploreSource(ExploreExitAction)` 携带取消编辑/打开书源/关闭发现三种后续动作；确认后继续执行原动作；书源管理入口仅在真实脏表单时弹确认，未修改直接关闭编辑器并进入书源管理。
  - GAP-064：书架移动分组/书籍信息浮层增加背景点击关闭与面板点击拦截；信息浮层高度随窗口自适应。
  - GAP-065：返回/Esc 优先关闭移动分组浮层，再处理信息浮层与选择模式；退出选择、刷新书架选择数为 0 时自动关闭移动菜单；移动失败先关浮层再显示全局错误，避免错误被遮挡。
  - GAP-077：词典查词底部浮层面板增加 `TouchArea` 拦截，面板空白点击不再关闭浮层，背景点击/关闭按钮仍有效。
- 反馈槽与降级：
  - GAP-033：`FilteredChapterText` 增加 `warning: Option<String>`；`ReplaceRuleTextFilter` 在规则读取失败、非法正则/范围规则被跳过时返回降级原因；`LoadChapterResult.filter_warning` 经 `ReaderFeature` 快照透传到 `ReaderUi.filter-warning`/`ReaderPage` 顶部警告条，正文保持可读、不写回原始缓存、不阻断翻页；重新排版沿用当前警告。
  - GAP-017：维护页新增 `enter_page`，进入时清空上次缓存/备份/诊断/入口/全局错误等瞬时反馈后再读取最新数据；取消恢复同时清旧错误。
  - GAP-048：本地导入与 URL 添加开始/失败清旧成功消息与旧错误；成功后清旧错误。
  - GAP-056：诊断导出失败清旧成功提示并写底部错误，成功清旧错误；备份/恢复/入口动作同样通过统一 `clear_feedback` 清理旧反馈避免双显。
  - GAP-061：发现页 `entries-message`/`entries-stale` 接入视图；动作开始/失败清上一条成功消息，成功保留动作反馈；过期提示与错误条分开展示。
  - GAP-070：清理成功但概览刷新失败时清掉清理成功消息只保留错误；各维护动作开始前统一清空瞬时反馈槽，缓存/备份/诊断/入口不双显。
  - GAP-071：新增 `project_reader_cache_from_snapshot`；阅读页离线缓存浮层打开时清理失败写入浮层专属 `cache-error` 并清空全局错误条，不抢占阅读页错误槽。
  - GAP-076：根壳新增全局轻量 `app-toast`；外观保存失败经 `AppearanceFeature` 安全错误投递到全局提示条（4s 自动消失/可点击关闭），不覆盖阅读浮层或书架/发现页专属错误槽；成功清 toast。
  - GAP-080：维护页底部错误条移出 ScrollView 固定在内容区上方，滚动/位于页面底部仍可见，并同步缩减 ScrollView 高度。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；GAP-033 为端口增量字段，同步 `XY-SPEC-003 v1.5` 与 `XY-ARCH-005 v1.2` 变更记录；schema 保持 v11、不新增依赖、不改 `Cargo.lock`；`app.slint=754`（≤760）、G5 行数基线保持不抬高；最新整合原型无需新增差异注释（本批为交互/反馈补齐，未改页面视觉与结构）。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/third_batch_*`：根/桌面壳 `cargo fmt --check` 通过；`xy-reader-app` 30 passed / 0 failed、`xy-reader-store` 20 passed / 0 failed；`ui_gate`（app.slint=754，0/0）与 `engine_gate` v1.6（0/0）通过；桌面壳离线 `cargo check` EXIT=0、0 warning。桌面壳 check 同时暴露并修复第二批遗留 3 处 `se(&String)` 类型不匹配（异步开放错误已是安全中文文本，直接透传）、发现源面板 `self.panel-height` 引用及未使用 `ReaderAction` 清理；真实 Slint 点击验收/滚动区域/浮层键盘与焦点等仍待大内存主机复核，不宣称第三批全部 UI 项关闭。


## 9. 第四批（P3 缓存/维护/小修批，含 GAP-084）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-068/081/082、GAP-023/041/042/045/074，并入 GAP-084（阶段 3 新增，原计划未单列）。
- 缓存与维护：
  - GAP-068：`CacheRepository` 新增只读 `chapter_cached(book_id, chapter_id)`，Store 以 `chapter_cache_key_for` 复用章节缓存键查询真实存在性；App 新增 `ChapterCacheExists` 用例并由 `ReaderSliceHost::chapter_cached` 暴露；`project_reader_cache_from_snapshot` 按当前书/章真实键投影已缓存/未缓存/状态暂不可用/未加载，不再依赖 `content.cached` 或章节总条目数；清理失败/成功后均重新查询。
  - GAP-081：`CacheKindRow` 增 `enabled`，按 `kind.is_clearable() && entry_count > 0` 投影；`MaintenancePage` 清理按钮绑定 `enabled`，0 条类别禁用，`Other` 仍仅展示；加载失败/运行中保留旧概览（Feature 既有行为）；投影逻辑迁入 `maintenance_cache_rows.rs` 并补单测。
  - GAP-082：诊断卡高度 104 → 128（有消息再 +28），容纳标题/说明/可选消息/38px 导出按钮与内边距。
- 小修：
  - GAP-023：书签页说明改为“全部书签按最近更新排序；点击条目跳转到对应章节与阅读位置，删除后不可恢复。”，与最近更新排序一致。
  - GAP-041：书架搜索“收起”清空 `query` 并调用 `filter-shelf()` 恢复当前分组完整列表。
  - GAP-042：置顶卡片不再接收/启用拖拽（父级 `can-drag` 排除 `book.pinned`，子级 `DropArea` 条件加 `!pinned`）；后端 `drag_reorder` 拒绝置顶保持既有中文安全错误与测试覆盖。
  - GAP-045：`BookshelfPage` 接收 `active-group-code` 并由 `app.slint` 接线 `ShelfUi.shelf-active-code`；空态区分全局空书架、非 All/Default 分组空态、搜索无匹配三态，分组空态显示“这个分组还没有书”与“添加分组”（指向分组管理）。
  - GAP-074：书架紧凑密度真实生效：卡片内边距 8/10，封面保持 3:4 按卡片宽计算，信息区高度 66/78，无封面行高 70/84（大字号额外 14/12）；紧凑网格按 140px 最小卡片宽度收紧列数阈值并缩小间距 10/8；无封面缩略图 36×50、间距 8、标题 `Theme.font-small`；纸墨占位内边距/间距收紧；舒适模式保持原基线。
  - GAP-084：`ReaderSearchSheet` 增 `empty-kind`（`idle/results/empty/no-content`），经 `ReaderUi.reader-search-empty-kind` → `ReaderPage.search-empty-kind` 传递；空查询保持提示 chips，正文未加载显示“当前章节正文尚未加载/暂无法搜索，请先打开章节后再试。”，正文已加载无命中才显示“没有找到匹配内容”。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；GAP-068 端口增量同步 `XY-SPEC-003 v1.5`/`XY-ARCH-005 v1.2`；UI 口径同步 `XY-DESIGN-006 §7`、`XY-IMPL-023/024/051`；schema v11、无新依赖/不改 `Cargo.lock`、G5 基线未抬高（reader 2170、ui_model 3572、maintenance 436）、`app.slint=756`（≤760）；最新整合原型无需新增差异注释。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/fourth_batch_*`：根/桌面壳 fmt 通过；`xy-reader-store --lib` 21 passed、`xy-reader-app --lib` 30 passed、`q_cache_maintenance` 3 passed、`p_bookshelf_groups` 5 passed；`ui_gate`（app.slint=756，0/0）与 `engine_gate` v1.6（0/0）；桌面壳离线 `cargo check` EXIT=0、0 warning；同步修正 `q_cache_maintenance` 中与第二批安全错误文案冲突的旧断言（内部 `ReadingError` 仍含 key/阶段，UI 不泄露）。`maintenance_cache_rows` 桌面单测已加入且随 check 编译，受 4 GiB 内存限制未执行桌面测试链接；第三批/第四批真实 Slint 点击、滚动、虚拟键盘与窄屏视觉仍待大内存主机复核，不宣称全部关闭。

## 10. 第五批（P4 UI 线程后台化/取消批）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-046（导入本地 TXT/URL 同步阻塞 UI）、GAP-055（诊断导出同步）、GAP-069（维护页缓存概览/清理同步）、GAP-075（书架封面同步逐本读取解码且忽略 show-covers）、GAP-078（词典查词无取消句柄）、OBS-049（阅读搜索逐键同步扫描）、OBS-051（AsyncTasks 提交失败被忽略致 loading 卡死）。
- 实施要点：
  - GAP-078：`DictionaryRepository::lookup_with_cancel` 与 `DictionaryRuleExecutor::execute_with_cancel` 默认委托旧接口；Store `DefaultDictionaryRepository` 逐规则前检查取消并传取消令牌，`RealDictionaryExecutor` 将 cancel 贯通 `HttpFetcher::fetch`，桌面/测试 `CompositeDictionaryExecutor` 同步转交分支执行器；`LookupDictionary::execute_with_cancel`、`DictionaryLookupTask` 持有 `SourceCancel`，Feature prepare 前取消旧请求、clear 取消，新增 `clear_cancels_inflight_lookup_task` 单测；桌面提交失败写安全中文错误并重投影，避免永久 loading。
  - GAP-046：`ImportBookFeature` 新增 `ImportLocalTxtTask`/`AddBookByUrlTask` 与 prepare/apply/fail 异步入口，旧同步方法保留复用同一任务；桌面 `import_book.rs` 走 `AsyncTasks`、导入 busy 防重、请求代次校验，仅导入页回填清空/消息，其他路由刷新书架；提交失败复位 busy 并写安全错误；`ImportPage` 增加 busy 禁用与“处理中…”文案。
  - GAP-055/069：维护 Feature 拆为 `maintenance.rs`（284 行）+ `maintenance_tasks.rs`（325 行，新文件 ≤400），新增维护加载/概览/清理/诊断导出任务与 prepare/apply/fail 方法，旧同步入口保留任务+归并语义；桌面新增 `bindings/maintenance_tasks.rs`，所有概览/清理/导出走后台并带 `cache/cache_clear/diagnostics` 代次，提交失败写安全错误复位 busy；`MaintenanceUi`/`MaintenancePage` 增缓存/诊断 busy 禁用与“正在读取缓存概览…”空态；阅读缓存浮层走同一异步刷新与 busy 语义。
  - GAP-075：新增 `bindings/shelf_covers.rs`（`CoverEntry::{Pending,Loading,Missing,Loaded}` 缓存与去重）；`cover_image` 在 `show_covers=false` 直接返回空图且不读盘/不登记；本地路径只解析不做 `is_file`，后台任务仅做 `metadata` 探测，探测通过后 UI 线程一次性 `slint::Image::load_from_path` 解码并写入缓存，完成后在书架路由重投影；`spawn=false` 标 Missing。**边界：Slint Image 非 Send，解码仍只能在 UI 线程每路径一次，已完成文件探测/缓存/去重/关闭封面跳过，不宣称解码完全后台化。**
  - OBS-049：新增 `bindings/reader_search.rs`，`find_text_hits` 预计算小写 `Vec<char>` 并限制结果数；查询为空立即清状态，正文未加载显 no-content，已加载时按书/章/长度复用 `Arc<str>` 正文，UI 先投影“正在搜索当前章…”+loading，后台扫描匹配/片段，回调校验代次与当前书章后用当前 layout 投影；提交失败显 error 空态；`ReaderSearchSheet.empty-kind` 增 loading/error 分支；`reader.rs` 移除原同步搜索实现，搜索浮层关闭/离页递增代次。
  - OBS-051：`AsyncTasks` 统计成功创建 worker 数，worker 用 `catch_unwind` 防单任务 panic 杀死消费线程；worker 为 0 时不入无人消费队列而尝试一次性 overflow；队列满仍 overflow，池断开/overflow 创建失败返回 false。`RequestGenerations` 增 `reader_search/cache/cache_clear/diagnostics/import/cover`；全部生产 `tasks.spawn` 调用检查返回值，失败路径通过 `bindings/spawn_fallbacks.rs` 或各自安全错误投影复位 loading/写错误，新增 `ui_gate` 禁止 `let _ =` 吞错。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11、无新依赖/不改 `Cargo.lock`；G5 行数基线保持（book_switch 907、home 413、subscription 1472、reader ≤2170、ui_model 3572）；`app.slint=759`（≤760）；新文件均 ≤400 行。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/fifth_batch_*`：根/桌面 fmt、`git diff --check`、`Cargo.lock` 无差异；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`e_basic_maintenance` 7/0、`n_export_diagnostics` 3/0、`q_cache_maintenance` 3/0、`l_local_import` 6/0、`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0；`ui_gate` 759 0/0、`engine_gate` v1.6 0/0；桌面壳离线 `cargo check` EXIT=0、0 warning。桌面测试 `--no-run` 在本机 2 vCPU/4 GiB 240s 内未完成（未运行）；真实 Slint 交互/慢章/大文件/大缓存/封面性能/取消释放仍待大内存主机复核，相关项均标“已实现，待大内存/真实 UI 复核”，不宣称关闭。

## 11. 第六批（P5-A 订阅/首页/书签切片批）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-013/015/072/073（订阅）、GAP-018/020/021（首页）、GAP-022（书签）。
- 实施要点：
  - GAP-013/073：Store `save_subscription_article_progress` SQL 改为已读记录 `read_progress = MAX(read_progress, ?2)`，未读记录按正常前进/后退写入；`SubscriptionFeature::next/prev/save_article_progress_now` 同步镜像不回退语义并新增 `mark_article_read_now` 显式写 `is_read=true` 且保留当前 offset、失败不改状态；桌面“标记已读”改调新方法；新增 `article_mark_read_and_save_keep_read_progress_non_regressing` 回归测试。
  - GAP-072：`SubscriptionStagePage` 将 `StageActions` 移出滚动区，固定在所有内容/消息条下方作为底栏，消息条出现或内容滚动不再把「上一页/下一页/保存进度/标记已读」推出视口。
  - GAP-015：新增 `bindings/subscription_add.rs`，添加成功关闭弹窗、清空输入、`sub_source_filter=0`，按规范化 URL 查找真实 `source_id`，加载新源条目、按宽/窄屏规则切到该源并成功提示；失败分支保留弹窗与输入。
  - GAP-018：`ReadingHomeView/HomeState` 增加 `record_book_ids`（对每条记录校验书籍存在性，已删除书为 None），桌面 `AppState.home_record_book_ids` 绑定阅读记录行与「全部记录」；点已删书记录给出中文提示不打开。新增 `bindings/home_actions.rs`：页面「查看书架」按钮调 `go_home_shelf` 显式 `clear_to(Shelf)` 并刷新书架，Esc/系统返回（window route 8）走 `back_home_view` 保留来源栈。
  - GAP-020：首页“今日一句”移除硬编码虚构引文/书名章节，改为“暂无摘录 / 读书摘录将在这里出现”诚实空态（UI 注释注明待真实摘录数据源落地）。
  - GAP-021：`LoadReadingHome` 将 `reading.goal` 损坏降级为无目标并在视图中带原始错误，不阻断统计/最近/记录；HomeFeature 统一输出固定安全中文“读取每日阅读目标失败，已忽略损坏的设置”；刷新上下文记录 `had_local`，推荐成功不再无条件清 `stale`，本地失败且已有旧本地内容置 `stale=true`，首次失败保持空态+错误；清除目标成功后 Binder 触发异步刷新恢复。
  - GAP-022：独立书签页左上「← 书架」按钮显式 `clear_to(Shelf)` 并刷新书架；Esc/窗口返回（window route 9）走 `back_bookmarks_view` 保留来源页语义。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11、无新依赖/不改 `Cargo.lock`；G5 行数基线保持（subscription 1459≤1472、home 413、bookmark 273、app.slint 759≤760），新文件 `subscription_add.rs` 67 行、`home_actions.rs` 29 行。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/sixth_batch_*`：根/桌面 fmt、`git diff --check`、`Cargo.lock` 无差异；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`d_subscription` 2/0、`f_home_statistics` 4/0、`s_vs20_home_goal` 7/0、`m_home_completion` 3/0、`g_bookmarks` 3/0、`v_p5_home_goal` 1/0；`ui_gate` 759 0/0、`engine_gate v1.6` 0/0；桌面壳离线 `cargo check` 通过。真实 Slint 交互/窄屏/订阅舞台滚动和首页/书签视觉待大内存主机复核，不宣称关闭。

## 12. 第七批（P5-B1 规则正确性与阅读手动重净批）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：GAP-030（刷新/重试作用域漂移）、GAP-031（同 sort_order 顺序漂移）、GAP-032（历史空 pattern 膨胀）、GAP-034（阅读菜单“替换净化”手动重净）。
- 实施要点：
  - GAP-030：`ReaderFeature` 新增 `features/reader/reapply.rs`（从 feature.rs 拆出以守 708 行基线），`current_catalog_chapter` 从目录原始章节按章号取对象；`begin_retry_current` 与新 `begin_reapply_replace_filter` 均用原始目录章节作为过滤输入，`self.chapter` 仍保留展示用净化标题；新增回归覆盖标题净化+包含作用域首次/刷新/手动重净一致。
  - GAP-031：`rule_store.rs` 替换规则 `list_rules` ORDER BY 由 `sort_order ASC, updated_at DESC, name ASC` 改为 `sort_order ASC, created_at ASC, id ASC`（执行与列表共用同一查询）；启停/编辑不再改变同 sort_order 顺序；新增链式规则启停/编辑回归测试。
  - GAP-032：`replace_filter.rs` 运行期跳过 `pattern.is_empty()` 的字面量/正则规则并计入 invalid 告警（正文保持原文不膨胀），新写入校验继续拒绝空模式；新增历史空模式测试。
  - GAP-034：`ChapterTextFilterPort` 增默认 `enabled_rule_count`（Store 实现统计已启用替换规则），`LoadChapter`/`ReaderFeature::replace_rule_count` 暴露真实计数；`ReaderFeature::begin_reapply_replace_filter`/`reapply_replace_filter` 基于原始章节重新过滤排版并保留偏移（超长由既有 clamp 处理）；`ReaderPage` 阅读菜单新增“替换净化”项与 `replace-rule-count` 属性，副标题动态显示应用 N 条或“暂无已启用替换净化规则”；新增 `bindings/reader_purify.rs` 回调走 `AsyncTasks`+reader_load 代次，成功 toast「已应用 N 条替换净化规则，正文已重新净化」、0 条诚实提示、失败安全中文错误并写阅读日志。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11、无新依赖/不改 `Cargo.lock`；G5 行数基线保持（feature.rs 708、reader.rs 2095≤2170、app.slint 759≤760），新文件 `features/reader/reapply.rs` 36 行、`bindings/reader_purify.rs` 101 行。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/seventh_batch_*`：根/桌面 fmt、`git diff --check`、`Cargo.lock` 无差异；`xy-reader-app --lib` 31/0、`xy-reader-store --lib` 21/0；`w_p5_rule_closure` 3/0、`i_rule_application` 4/0、`h_rules` 3/0、`c_reading_resume` 12/0；`ui_gate` 759 0/0、`engine_gate v1.6` 0/0；桌面壳离线 `cargo check` 通过。真实 UI 阅读菜单 1280×800/720×520 与 toast 视觉待大内存复核，不宣称关闭。

## 13. 第八批（P5-C 剩余缺口与 OBS 收口批，含 2026-12-28 用户确认项）实施（2026-12-28，`task/ui-backend-fix-a`）

- 范围：按用户确认口径一次性处理剩余项：GAP-028/029（规则页对齐与可见标签）、GAP-035/036/037/039（换源选项/菜单/真实逐条校验/旧缓存清理）、GAP-040（删书清章节缓存）、GAP-049/050/051/052/053（导入/URL 重导重定位、卷语义、路径规范化、添加页落地口径、文学归组）、GAP-054（诊断 22 表/平台矩阵/最近错误）、GAP-063/066/067（分组限长与删除提示/信息全字段刷新/遗留内置行归一）、GAP-012/057/058/062（发现状态清理/刷新失败传播/筛选校正/缓存键随源版本失效）、OBS-046（选区滚出视口隐藏操作条但保留选区）、OBS-050（日志统一 30 条并清理原型旧 80/20 说明）。
- 实施要点：
  - 规则页（GAP-028/029）：`RulePage.slint` 页头统一“规则”并按当前分类显示“N 条规则 · 已启用 M”；列表卡右侧改为启用/停用、删除按钮并显示动态启用数；分类按钮统一为“替换净化 / TXT 目录规则 / 字典规则”；编辑器所有字段增加持久可见中文标签、单位与说明（匹配模式/超时毫秒/排序等，不再仅靠 placeholder）；右侧 `RuleUi.rule-enabled-count` 经 `page_ui` 投影。保留真实词典 URL/显示规则、TXT 章节/卷/示例与替换高级字段；原型的下拉化/重置按钮仍按“当前口径/后续完善”注记，不删除原型目标能力。
  - 换源（GAP-035/036/037/039）：`SwitchBookSource::execute_with_options` 落实可用位 bit0 阅读进度、bit1 分组排序、bit5 作者、bit7 删除缓存；关闭进度位时进度落到新目录首个正文章偏移 0；替换成功后清理旧章节缓存；`VerifyBookSourceCandidate`/`BookSwitchVerifyTask` 真实拉取目标详情/目录校验可读章；桌面逐条校验改为后台任务+inflight 防重+代次防护；顶部菜单“校验作者/加载详情/加载目录/显示更多”真实影响候选投影，“校验作者”不一致阻止换源；选项/菜单/校验/切换结果写阅读日志；选项面板仅启用 4 项可用位，其余 4 项禁用并标“暂未支持（后续版本开放）”，默认掩码 163。
  - 书架（GAP-040/063/066/067）：`CacheRepository::clear_book` 清理该书章节缓存文件与索引；删书/批量删书执行前调用；`apply_shelf_info` 统一首次打开与换源成功后的信息弹层全字段投影；分组创建/重命名前端截断 12 字并回写；删除分组按本数提示移入默认分组；`normalize_legacy_builtin_groups` 只读归一旧库遗留真实内置行为普通自定义分组（保留成员/名称、清 group_code），schema v11 不变；分组卡布局改为按钮独立行防挤压。
  - 导入/添加 URL（GAP-049/050/051/052/053）：`AddBookToShelf` 在替换目录前读取旧进度/书签并重定位；`ImportLocalTxtBook` 增加分组依赖，首次导入归入已有「文学」分组（不新建演示组），路径 canonicalize 后用规范路径查重，兼容旧 raw path 记录；非卷正文章计数与阅读打开/前后章/目录投影跳过卷条，卷条不可点击；`ImportPage` 标题/说明对齐“添加书籍”，成功写全局 toast、清空表单并返回书架，失败保留页内错误；书架菜单改“添加书籍 / 本地 TXT · URL”（独立页为当前口径，模态保留为原型后续目标已注记）。
  - 诊断（GAP-054）：`DiagnosticSnapshot` 补齐 22 表计数与 `recent_errors`；诊断报告输出 `[数据量 22 表]`、`[平台能力矩阵摘要（XY-ARCH-009 基线，不代表本机实测结论）]`、`[最近错误摘要]`；`xy-doctor` 同步 22 表字段与最近错误摘要段，并移除重复 `cache_entries` 行。
  - 发现（GAP-012/057/058/062）：选中源/分类切换清旧错误与 stale；刷新源分类成功后若书单刷新失败保留错误不报成功，选中分类不存在时清选中；`set_group_filter` 忽略“全部”/不存在分组，`apply_entries` 校正滞留筛选并清理不可见选中源；缓存键带源 `updated_at` 与 `explore_url` 指纹，源更新/导入后自动失效。
  - OBS-046/050：`ReaderText` 操作条仅在选区矩形有效（宽高 >0）时显示，滚出视口隐藏操作条但保留选区状态/文本；日志原型旧 80/20 统一改 30 条并同步 `XY-IMPL-050` 注记。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema 保持 v11、无新依赖/不改 `Cargo.lock`；G5 行数基线未抬高（新增 helper 拆入 `bindings/book_switch/{projection,verify_runner}.rs`、`bindings/bookshelf/shelf_info.rs`、`bindings/rule/reset_form.rs`、`features/explore/feature/refresh.rs`、`features/bookshelf/feature/groups.rs`、`database/stores/book_group_rules.rs`、`explore/cache_key.rs` 等 ≤400 行文件）；`app.slint=760`（冻结上限内）；最新整合原型末尾追加当前口径注记，不删除原型目标能力。
- 测试：新增/更新回归覆盖删书清章节缓存文件与索引、重导进度书签重定位、导入「文学」归组与路径规范化、换源真实校验/选项关闭进度归零/旧缓存清理、诊断 22 表与摘要、遗留内置分组归一；`o_explore` 测试适配新缓存键。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/eighth_batch_{fmt,tests,gates,desktop_check}.txt`；`xy-reader-app` 全测试通过、`xy-reader-store --lib` 22/0、`ui_gate` 0 error（app.slint=760 上限 warning）、`engine_gate` v1.6 0/0、桌面壳与 `xy-doctor` 离线 check 通过。
- 未完成边界：真实 Slint 交互/窄屏视觉/大内存全量 UI 复核仍待 Windows/大内存主机；GAP-028/029 的原型下拉控件与重置按钮按注记留后续完善；Windows 产物经 GitHub Actions 构建与下载测试在代码推送后执行。本机 4 GiB 环境未把“真实 UI 已验收”写成关闭。

## 14. 本批主机分工与后续提示词（2026-12-28）

- 主机 A（当前）：已完成上述全部代码/测试/静态与离线壳检查、文档与证据更新；低内存串行验证（`CARGO_BUILD_JOBS=1`、`CARGO_INCREMENTAL=0`、dev/test 单 codegen unit/无 debug），未并行抢工作区。
- 主机 B / GitHub Actions（后续大内存）：Windows `windows-latest` 原生构建 `xingyue-reader-desktop.exe` 并上传 artifact 供用户下载测试；真实 UI 点击/窄屏/滚动/换源逐条校验/规则页表单与分组弹层截图复核。
- 可直接转发的后续提示词：`请在当前仓库基于 task/ui-backend-fix-a 最新提交复核第八批（XY-PLAN-021 §13）后端闭环：运行 Windows 端构建/真实 UI 主链路与换源/规则/分组/导入/诊断关键路径；遵守 XY-ARCH-005/007/008/011、XY-DESIGN-004/006、XY-SPEC-003/004 与最新整合原型；schema v11、禁止新增依赖/改写历史/推 main；结果与证据写入 docs/test/evidence/ui-backend-fix-20261228/host-b/，发现问题先记录不直接关闭 GAP。`


## 15. 第九批（P5-D 可确定 OBS 收口批）实施（2026-12-28，`task/ui-backend-fix-a2`）

- 范围：按用户选择“先修可确定项（保留原型注记）”，完成 GAP-002/003 文档卫生项与 OBS-006/007/009/010/015/016/018/020/021/026/030/033/034/038/039/047；原型/产品口径项按约定保留注记或待确认，不纳入代码改造。
- 实施要点：
  - GAP-002/003：`XY-IMPL-001/002` 顶部补充历史路径/字体与主题口径注记；核对 `HomeUi.open-home-discover` 已在 `HomePage.slint` 与 `app.slint` 真实绑定，原“未消费属性”登记已过时，不删代码。
  - OBS-006：删除 `ExploreUi.search-back-label` 未消费属性声明及 `bindings/mod.rs` 对应 setter 投影。
  - OBS-007：`bindings/book_detail.rs::on_close_detail` 关闭前递增 `detail_load/detail_catalog` 代次并清理 `detail_key/detail_book_id/detail_origin`，防止后台结果回写已关闭页面。
  - OBS-009：`SubscriptionAddDialog.slint` 文案对齐真实能力（RSS/Atom 地址、名称留空用地址、支持 RSS 2.0/Atom 1.0）。
  - OBS-010：新增 `shell/subscription_forward.rs`，前进恢复订阅资源/舞台前先快照源与文章 ID，再 `open_subscriptions` 后按源 ID 恢复资源；控制 `window.rs` 行数不高于基线。
  - OBS-015/016/018：首页取消目标编辑清错误；本地日期汇总失败经 `set_local_summary_error` 投影中文安全错误；时长统一 `format_duration` 显示秒/分/时，缺章节显示“章节未记录”。
  - OBS-020/021：书签 toggle/remove 失败清旧成功消息并进页清消息；规则删除/启停/保存/加载失败清旧成功消息，避免双反馈。
  - OBS-026：`ReplaceRuleTextFilter` 增加按启用规则列表指纹复用的编译缓存，规则变化自动重建，保留无缓存回退。
  - OBS-030/038/039：置顶标记按封面/非封面去重；`BookGroupsPage` 列表改 `vertical-stretch: 1` 去固定高度；书架筛选切换/取消重命名清旧反馈。
  - OBS-033/034/032/047：诊断报告备份读取失败改安全中文，导出同毫秒同名追加 `-1/-2…` 且临时文件原子 rename、失败清临时文件；`XY-IMPL-021/014` 与 `XY-SPEC-003 v1.5` 补充词典/发现当前实现注记。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11、无新依赖/不改 `Cargo.lock`；G5 基线未抬高（`home.rs` 412≤413、`window.rs` 756≤777，新文件 `home_format.rs` 14 行、`subscription_forward.rs` 48 行）；`app.slint=760` 冻结上限内；原型/产品口径差异项保留“当前口径/后续完善”注记。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/ninth_batch_*`：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app` 全测试通过（35 个 test binary/doc-test ok）、`xy-reader-store --lib` 22/0、`xy-doctor` check/test 通过；`ui_gate`（app.slint=760，0 error/1 上限 warning）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0。
- 本批外保留项：OBS-019 书签摘录模糊恢复、OBS-022 timeout_ms 存而未用、OBS-023 坏 TXT 正则保存期不校验、OBS-025 过滤后偏移口径、OBS-031 大 TXT 重复解码边界、OBS-036 发现页性能、OBS-040 维护页长错误单行截断、OBS-042 部分清理失败进度、OBS-043 外观区布局、OBS-014 备份进页解析；以及按用户选择保留注记的原型差异项（规则下拉/重置、添加/分组/外观模态、词典浮层、移出书架保留缓存等），均待产品/后续版本确认，不宣称关闭。

## 16. 第九批主机分工与后续提示词（2026-12-28）

- 主机 A（当前）：已完成 P5-D 代码/文档/证据与低内存串行验证，提交 `70cd2b0` 推送 `task/ui-backend-fix-a2`，并已合入 `main`（`ee6ed78`）；本段随文档同步并入 `main`。
- 主机 B / GitHub Actions（后续大内存）：全部修复完成后统一做 Windows 构建与下载测试；当前 GitHub 触发仍受令牌/仓库未配置阻塞，需用户提供可访问的 GitHub 仓库与登录令牌后再执行 `windows-build.yml`；同步由大内存主机完成真实 Slint 全量交互/窄屏/性能验收。
- 可直接转发提示词：`请在当前仓库基于 main 最新提交验证第九批（XY-PLAN-021 §15）与全量 UI 后端闭环：运行 Windows 原生构建并下载安装测试，复核首页/书签/规则/换源/订阅前进/诊断导出/分组/书架关键路径；遵守 XY-ARCH-005/007/008/011、XY-DESIGN-004/006、XY-SPEC-003/004 与最新整合原型；schema v11、禁止新增依赖/改写历史/推 main；证据写入 docs/test/evidence/ui-backend-fix-20261228/host-b/，发现问题先记录不直接关闭 GAP。`

## 17. 第十批（剩余 OBS 全量收口批）实施（2026-12-28，`task/ui-backend-fix-a3`）

- 范围：按用户“剩下的一起修复，遵守相关文档规范”要求，收口第九批保留的 10 项 OBS：OBS-014/019/022/023/025/031/036/040/042/043。
- 实施要点：
  - OBS-019：`LoadChapter::execute_with_anchor` 按偏移命中→±200 字窗口摘录模糊匹配→章节开头并提示；书签 Binder 传入 `excerpt`，其他跳转保持无摘录；新增 `features/reader/anchor_support.rs` 承载任务/打开方法，`feature.rs` 降至 690 行（基线 708）并补锚点单测。
  - OBS-022：`timeout_ms` 不强制截断，规则编辑器标签/占位明确标注 Legado 兼容保留；不新增依赖。
  - OBS-023：TXT 章节/卷名正则在 `DefaultRuleRepository` 保存前静态校验，失败返回短中文安全提示并记 stderr，坏规则不入库；补 `h_rules` 集成测试。
  - OBS-025：阅读偏移维持按替换净化/规范化后正文计（`XY-SPEC-001 §3` 与 `XY-IMPL-009` 既定口径）；本次在实现记录补充验收口径，不再作为缺陷处理，避免破坏已有进度数据。
  - OBS-031：TXT 导入一次解码复用正文；`parse_import` 返回命中规则与跳过规则诊断，导入成功消息提示跳过条数；新增模型端口结构，兼容既有解析器测试替身。
  - OBS-036：书源分组批量查询消 N+1；缓存写失败不阻断拉取结果；追加书单按 `detail_key` 去重；置顶/编辑写库成功后重载失败不再谎报失败；新增 `explore/paging.rs`、`explore/write_feedback.rs` 控制旧文件行数。
  - OBS-040/043：维护页错误/提示条、缓存反馈、外观错误换行并增高卡片；外观行高 40px、标签宽 112px。
  - OBS-042：缓存清理单条失败继续处理其余并汇总 `failed_entries`；部分失败不显示成功文案，错误条给出已清理/剩余失败条数；`q_cache_maintenance` 更新为部分失败语义。
  - OBS-014：本地备份保留最近 10 份；归档按目录文件指纹缓存最近备份 ID，文件未变不重复解析全部归档，仍按 manifest `exported_at` 选最新可用备份；新增 `backup_retention` 测试。
- 文档同步：`XY-IMPL-007/009/011/014/021/023/024` 追加第十批实现注记；`XY-PLAN-021 §17-§18`、`03_gap_register.md`、`04_evidence_index.md §54`、`00-项目文档总索引 v5.39`。
- 约束遵守：`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11 冻结、无新依赖/`Cargo.lock` 变更；G5 旧文件基线不抬高，新文件 ≤400 行；`app.slint=760` 冻结上限；原型差异注记项因文档约束继续保留：GAP-040 移出保留进度需 schema 变更计划、GAP-052/063 添加/分组模态需文档口径确认、OBS-044/045 外观/词典浮层与 GAP-028 规则下拉/重置需先更新原型交互稿/补齐后端能力，不在本批强行偏离现行文档。
- 验证：`docs/test/evidence/ui-backend-fix-20261228/host-a/tenth_batch_*`：根/桌面 fmt 0、`git diff --check` 0、`Cargo.lock` 无变更；`xy-reader-app` 全测试通过（36 个 test binary/doc-test ok）、`xy-reader-store --lib` 22/0、`xy-doctor` check/test 通过；`ui_gate`（app.slint=760，0 error/1 上限 warning）与 `engine_gate v1.6`（0/0）；桌面壳离线 `cargo check` EXIT=0。

## 18. 第十批主机分工与后续提示词（2026-12-28）

- 主机 A（当前）：完成第十批代码、文档、证据与低内存串行验证，提交 `949ccd6` 推送 `task/ui-backend-fix-a3` 并已合入 `main`（`7a364dd`）；本段随文档同步并入 `main`，后续仅剩真实 UI/Windows 大内存验收与 GitHub Actions 构建。
- 主机 B / GitHub Actions（后续大内存）：待用户提供可访问的 GitHub 仓库与登录令牌后，基于最新 `main` 触发/运行 `.github/workflows/windows-build.yml` 下载 exe，并在 Windows 真机复核维护页、规则页、发现页、书签恢复与本地 TXT 导入；同时补宿主 A/B 真实点击验收，发现问题先记录不直接关闭 GAP。
- 可直接转发提示词：`请在最新 main 上运行 Windows 原生构建并下载安装测试，重点验证 OBS-014 备份保留10份与进页速度、OBS-019 书签摘录恢复/回退提示、OBS-023 坏 TXT 正则保存提示、OBS-031 大 TXT 导入一次解码与跳过规则提示、OBS-036 发现批量分组/追加去重/写后重载失败提示、OBS-040/042/043 维护页换行与部分清理反馈；遵守 XY-ARCH-005/007/008/011、XY-DESIGN-004/006、XY-SPEC-001/003/004 与最新整合原型；schema v11、禁止新增依赖/改写历史/直接推 main；证据写入 docs/test/evidence/ui-backend-fix-20261228/host-b/，真实 UI 未复核前不关闭项。`

## 19. Windows 真机测试问题登记（2026-12-28，先登记·待统一修复）

> 统一修复方案见 [`XY-PLAN-022`](XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md)（2026-12-28 落库，状态“方案已整理·待用户确认启动”；覆盖 WIN-001～WIN-010 与 CHAIN-01～CHAIN-05，含架构/UI/数据/工程约束、外部项目参考、分波次实施、门禁/真机验收与自查记录）。以下 §19.1～§19.7 为登记原文，WIN 状态仍为“已登记·待统一修复”。

- 测试产物：GitHub Actions `windows-build` run `52286873860`，提交 `ebf523d`，`xingyue-reader-desktop.exe`（SHA-256 `7c28bf2c...405766`）；Windows 真机测试反馈先统一登记，全部确认后再集中修复、重新构建与复验。
- 登记文件：`docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`；截图证据 `win001_console_window.png`。
- **WIN-001（P1，体验/打包配置）**：启动 release 版弹出黑色控制台窗口，标题栏显示 exe 路径。根因是 `apps/reader-desktop/src/main.rs` 未声明 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`，Rust 在 Windows 默认按 console subsystem 链接。修复方案：入口顶部增加该属性（debug 保留控制台、release 切 GUI 子系统），重新触发 `windows-build` 并真机复验无控制台窗口且主窗口正常；不改业务逻辑/UI/schema/依赖/`Cargo.lock`，遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型。
- **WIN-002（P1，UI 图标/跨平台字体，全应用范围）**：不仅阅读页顶栏三点、底栏搜索/目录/设置、阅读菜单，书架侧栏四项导航、右上角搜索/更多、账户菜单 9 项（书源管理/规则/字典规则/设置/备份/外观/缓存/诊断/应用信息）及发现/书源/订阅/设置抽屉等组件图标均显示为方框；根因是全应用多处 Slint 用 `Theme.font-ui`（Noto Sans CJK SC）文本绘制 `▤ ◉ ▭ ⌂ ☀ ☾ ⋮ ⌕ ☰ ⚙ ▣ ⇧ ◐ ▦ ◈ ⓘ ⇄ ↻ ✦ ⇩ ★ ☆ ¶ ≡ …` 等 Unicode 符号，Windows 字体缺字且未逐字符回退。修复方案：新增 `PaperIcon` 矢量图标组件（Slint `Path` + SVG path，几何对齐最新整合原型内联 SVG），按语义枚举覆盖导航/账户菜单/书架/阅读/设置/搜索/换源/发现/书源/订阅/空态，全量替换非中文符号图标并改造 `PaperIconButton`/`ReaderDockButton`/`ReaderMenuItem`/`AccountMenuItem`/`ShelfMenuItem`/`ShelfIconButton` 等容器，保留命中区/配色/无障碍标签；`ui_gate` 增加禁止 `Text`/`glyph` 承载非中文符号图标的回归检查；不新增依赖、不改 `Cargo.lock`，真机复验书架、账户菜单与阅读页均无方框。
- **WIN-003（P1，交互/返回语义）**：阅读页顶栏「←」点击无法直接返回书架；根因是顶栏返回复用 `root.reader-back()` → `bindings/reader.rs::reader_back`，chrome 展开时首次点击仅收起 chrome、再次点击仅进入 2.5 秒二次确认，第三次才调用 `reader_back_to_shelf`。修复方案：拆出顶栏独立回调 `reader-exit-to-shelf()` 并直连 `reader_back_to_shelf`（结束会话、刷新书架、清浮层、重置路由）；系统返回/Esc 保留既有覆盖层→选区→chrome→二次确认语义；补路由与会话验证，不改保存/续读口径。
- 约束：遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；schema v11、不新增依赖/不改 `Cargo.lock`；修复后统一重新构建 Windows 产物并真机复验。
- 状态：**WIN-001～WIN-003 已登记·待统一修复**；本段仅记录问题与解决方案，不修改业务代码、不宣称已关闭。

### 19.1 Windows 真机问题补充（WIN-004，2026-12-28，仅登记）

- **WIN-004（P1，发现页左栏滚动）**：发现页左栏书源过多时无法滚动查看，超出条目被外层左栏卡片裁掉；根因是 `DiscoverPanels.slint::DiscoverSourcesPanel` 的 `ScrollView` 内直接并列两个按 `compact-list` 条件切换的 `VerticalLayout` 兄弟内容，未形成单一滚动内容布局，视口高度未按内容总高度展开。
- 修复方案：将 `ScrollView` 内容收敛为单一无条件 `VerticalLayout`，循环内按 `compact-list` 切换 `SourceCompactRow` / `SourceAccordionCard`；校验左栏卡片与 `ScrollView` 高度约束（`vertical-stretch: 1`、必要时显式视口/内容高度），保证滚动条与滚轮可用；宽屏/窄屏用 30+ 书源复验滚动到末尾且操作区可点击、右侧书单区不被挤压；不改后端查询/数据结构/schema/依赖/`Cargo.lock`。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win004_discover_source_list_no_scroll.png`（左栏列表在「得奇小说」处被裁切，无滚动条）。
- 状态：**WIN-004 已登记·待统一修复**；本轮不修改业务代码。

### 19.2 Windows 真机问题补充（WIN-005，2026-12-28，仅登记）

- **WIN-005（P1，发现页真实源接入）**：发现页选择真实书源后报「加载分类失败：发现源适配器尚未接入」。根因：`composition/bootstrap.rs` 给 `DefaultExploreRepository` 注入的是仅支持 `fixture://` 的 `FixtureExploreSource`，真实 `http(s)` 书源的 `exploreUrl` 被直接拒绝；新引擎 `xy-reader-source/src/pipeline/search.rs` 已实现 `explore_categories` 与 `explore_books`，但桌面端缺少 `NativeExploreSource` 适配器，`SyncSource` 也只有 `explore_books` 包装。
- 修复方案：新增 `NativeExploreSource` 实现 `ExploreSourcePort`，走新引擎分类解析（JSON/`名称::url`/`@js:`/`<js>`）→稳定 `category_key`→索引→分页书单→`ExploreBook`，用 `detail_key_for` 保持详情/目录/正文链路互通；补 `SyncSource::explore_categories`；`bootstrap.rs` 按 `fixture://` 与真实 `http(s)` 源分流注入；保留缓存、错误归属和中文安全文案。补引擎映射单测与本地 HTTP `.test` 源“发现分类→书单→详情→加书架”集成验证，并在 Windows 真机复验真实源分类/书单/翻页/切源/重试；不新增依赖、不改 `Cargo.lock`、schema v11。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win005_explore_adapter_missing.png`。
- 状态：**WIN-005 已登记·待统一修复**；本轮不修改业务代码。

### 19.3 Windows 真机问题补充（WIN-006，2026-12-28，仅登记）

- **WIN-006（P1，书架搜索入口/行为）**：书架搜索只过滤本机书架，输入「大明」显示「没有匹配的书籍」，无法在线搜书。根因：原型书架搜索按钮 `focusSearch()` 路由到全局搜索页，而当前 `BookshelfPage.slint` 展开了内联 `search-row` 并只调用 `filter-shelf()`；`BookshelfFeature::load_filter_with_query` 仅按本地书架 `name/author/source_name` 包含匹配，不请求书源；全局搜索页与 `NativeBookDiscovery` 已存在但入口未接。
- 修复方案：按原型将书架搜索按钮改为独立回调 `open-search()`，由 Binder 路由到现有 `SearchRoute`/`SearchUi` 并聚焦输入框；移除书架内联 `search-row` 与 `filter-shelf` 顶栏入口及 `query != ""` 空态分支（保留分组页签过滤）；复用现有跨已启用书源搜索→详情→加入书架→返回书架刷新全链路；如需“书架内本地筛选”另立原型/设计确认。验证入口跳转与聚焦、关键词「大明」结果与搜索页直入一致、无结果/网络失败中文提示、返回状态保持及 Windows 真机复验；不改数据/schema/依赖/`Cargo.lock`。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win006_shelf_search_local_only.png`。
- 状态：**WIN-006 已登记·待统一修复**；本轮不修改业务代码。

### 19.4 Windows 真机问题补充（WIN-007，2026-12-28，仅登记）

- **WIN-007（P1，书源导入方式）**：导入书源弹窗只有 JSON 粘贴框，缺少本地文件选择与网络地址导入；当前 `SourcePanels.slint` 仅 `TextEdit` 且提示“文件/网络导入暂未接入”，`bindings/source.rs::on_import_sources` 将输入直接交给 `LegadoBookSourceImport::parse_legado_json`，输入 URL/本地路径按 JSON 解析失败；`xy-reader-platform` 虽有 `windows-sys` 但无文件选择端口，`xy-reader-net` 未接导入。
- 修复方案：按原型补虚线文件区+「选择文件」按钮及已选文件展示；在 `xy-reader-platform` 复用现有 `windows-sys` 实现 Windows 文件对话框（不新增 crate），支持读取本地 `.json`（≤10 MB、BOM/编码处理），并支持路径/`file://` 读取；`http(s)://` 通过既有 `xy-reader-net` 抓取（超时/重定向/大小上限、charset 解码，拒绝非 http(s) scheme）后送同一 `parse_legado_json`；保留校验/成功失败统计/不自动启用坏源口径，错误中文安全文案；验证合法/坏文件、合法/404/超时/非 JSON/超限 URL、粘贴 JSON 回归与 Windows 真机三路径导入；不新增依赖/不改 `Cargo.lock`、schema v11。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win007_import_source_no_file_url.png`（弹窗仅 JSON 输入且提示文件/网络暂未接入）。
- 状态：**WIN-007 已登记·待统一修复**；本轮不修改业务代码。

### 19.5 Windows 真机问题补充（WIN-008，2026-12-28，仅登记）

- **WIN-008（P2，书源管理布局）**：书源管理宽屏右栏「规则校验/校验书源」区块需移到下方。根因 `SourcePanels.slint::SourceDetailPane` 的 `VerticalLayout` 当前顺序为标题/状态 → 规则校验 → 基本设置 → 发现分类 → 重置/保存修改。
- 修复方案：按 标题/状态 → 基本设置 → 发现分类 → 重置/保存修改 → 规则校验（含重新校验与状态胶囊）重排；保持绑定/回调/样式与校验逻辑不变，宽屏右栏内容超出时可滚动、窄屏编辑 Sheet 同步可滚动到校验区，保存/重置不被挤出；不新增依赖/不改 `Cargo.lock`/schema/后端、不抬高行数门禁；Windows 真机复验首屏顺序与重新校验/保存/重置可用。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win008_source_check_order.png`。
- 状态：**WIN-008 已登记·待统一修复**；本轮不修改业务代码。

### 19.6 Windows 真机问题补充（WIN-009，2026-12-28，仅登记）

- **WIN-009（P1，书源管理右栏规则编辑）**：要求右栏增加「基本 / 搜索 / 发现 / 详情 / 目录 / 正文」6 个页签，点击后展示对应字段输入框，缺少的输入框用 `---` 占位。
  - 基本：源URL、源书名、源分组、源注释、登录URL、登录UI、登录检查JS、封面解密、书籍URL正则、请求头、变量说明、并发率、jsLib；
  - 搜索：搜索地址（url）、书籍列表规则、作者规则、分类规则、字数规则、最新章节规则、封面规则、详情页URL规则；
  - 发现：发现地址规则、书籍列表规则、书名规则、作者规则、分类规则、字数规则、最新章节规则、简介规则、封面规则、目录URL规则、允许修改作者名、下载URL规则、关连书籍；
  - 目录：更新之前JS、目录列表规则、章节名称规则、章节URL规则、格式化规则、Volume标识、更新时间、VIP标识、购买标识、目录下一页规则；
  - 正文：正文规则、副文规则、正文下一页URL规则、资源规则、替换规则、图片样式、图片解密、购买操作、callBackJs；
  - 详情：用户未列字段，暂按 Legado `ruleBookInfo` 常见字段占位，待确认。
- 根因：`SourceDetailPane` 只有少量基本字段；模型已有各阶段 `rule_*_json`、`header_json`、`extra_json`、`js_lib`、`concurrent_rate`、`book_url_pattern`、`variable_comment` 等原始字段但 UI 未读写。修复：新增 6 页签与 `SourceRuleForm.slint` 表单（≤400 行，不抬高 `app.slint` 行数门禁）；desktop binding 解析 `rule_*_json` 子字段并用 `serde_json::Value` 合并回写、保留未知键；模型不支持的字段显示禁用输入框 `---` 且不写入；保持保存/重置/切源/滚动与校验，兼容窄屏；不改 schema、不新增依赖、不改 `Cargo.lock`；补字段映射、保存回读、未知键保留、坏 JSON 中文提示与 Windows 真机复验。
- 证据：`docs/test/evidence/windows-real-machine-20261228/win009_source_rule_tabs_request.png`。
- 状态：**WIN-009 已登记·待统一修复**（详情页签字段待确认）；本轮不修改业务代码。

### 19.7 Windows 真机问题补充（WIN-010，2026-12-28，仅登记）

- **WIN-010（P1，字体下载）**：内置字体下载失败且原因未知。核查：`xy-reader-platform/src/fonts/spec.rs` 三款字体 `download_url` 为 `raw.githubusercontent.com` 或 `github.com/.../releases/download/...`，`license_url` 也全为 raw.githubusercontent，`mirrors` 均为空；`bindings/fonts.rs::fetch_and_install_builtin` 单独下载许可证，失败即整体失败；失败只写入 `FontStatus::Failed` 和 stderr，UI 只显示「下载失败：<message>」，无阶段/URL/HTTP 信息，`FONT_FETCH_TIMEOUT_MS=120s` 主地址卡住时体验差。
- 修复方案：为三款字体配置实测可用镜像并默认主地址+镜像按序回退；落地 `XY-PLAN-015` 的应用内镜像源设置；将 OFL 许可证文本内置/失败回退，不把 raw 许可证下载作为必需网络步骤；`fetch`/安装流程记录结构化失败阶段（初始化/请求/HTTP/超时/上限/许可证/哈希/落盘）并在诊断页可查，UI 用中文安全原因并支持重试；保留 SHA-256 校验与原子落盘，镜像内容哈希不符自动换下一源；补超时/404/许可证不可达/哈希不匹配/镜像回退测试及 Windows 真机下载安装与重启保持验证；不新增依赖/不改 `Cargo.lock`、schema v11、不内置字体文件（许可证文本除外）。
- 状态：**WIN-010 已登记·待统一修复**（具体报错待真机日志确认）；本轮不修改业务代码。


## 20. P6 文档收口与最终状态（2026-12-29）

- 本方案覆盖的十批修复已完成并合入 `main`；对应 `XY-PLAN-017` 的 GAP-001～084 与 OBS 项已逐项收口或按用户确认口径保留原型注记。
- 最终汇总报告：`docs/engineering/XY-AUDIT-003_UI改造后端闭环与垂直切片复核最终报告_v1.0.md`；切片/缺口/证据最终状态见 `01_slice_audit_matrix.md §0`、`03_gap_register.md §0`、`04_evidence_index.md §55`。
- 最终验证（2026-12-29）：fmt 0；`ui_gate` 0/0（759）；`engine_gate v1.6` 0/0；`xy-reader-app --lib` 35/0；`xy-reader-store --lib` 25/0；`h_rules` 4/0、`o_explore` 6/0、`q_cache_maintenance` 3/0、`d_subscription` 2/0。
- 真实 UI/Windows 大内存验证清单见 `XY-AUDIT-003 §5`，不宣称真机通过；新问题从 GAP-085 / OBS-052 起登记。
