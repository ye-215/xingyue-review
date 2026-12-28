# 19 VS-18 缓存查看与维护补全审计（阶段 2，主机 A 只读初检）

- 日期：2026-12-28
- 基线：`task/vs17-audit-a @ e9e8a70`；分支 `task/vs18-audit-a`；工作树 `/home/user/Doubao/chats/38461405970773506-vs18-audit-a-20261228`。
- 范围：`XY-IMPL-023` VS-18「缓存查看与维护补全」及后续 `XY-IMPL-051` 阅读页离线缓存浮层：`CacheKind` 六分类（Chapter/Cover/Image/Audio/Video/Article 与 Other 兜底）、`CacheOverview`/`CacheKindSummary` 统计口径、`DefaultCacheRepository` 概览与按分类/全部清理、失败保留行并报告阶段+key、`MaintenanceFeature` 状态与反馈槽、维护页缓存卡与分 kind 行、账户菜单缓存入口到维护页、阅读页离线缓存浮层章节汇总与当前章状态、`PendingConfirm::ClearCache` 二次确认、清理成功/失败后日志与 toast；叠加 VS-06 初检（GAP-016/017、OBS-012～014）与本片新发现，不重复编号。
- 规范依据：`XY-IMPL-023 v1.0`、`XY-IMPL-051`、`XY-IMPL-020 §7`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 v1.0 §5.2/§11`、`XY-ARCH-011 v1.1 §1.2/§6.1`、`XY-DESIGN-004 v1.2`、`XY-DESIGN-005/006 v1.0 §1.4/§7`、`XY-SPEC-003 v1.5`、`XY-SPEC-006/007 v2.1`、`XY-ENG-001 §7.3`、`XY-ENG-002`（`ui_gate` 上限 760），最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`（账户菜单缓存入口、维护页缓存区/阅读页离线缓存浮层）。
- 约束：只读审计；未修改业务代码/UI/schema/依赖，未改 `main`；未构建当前基线桌面壳真实 UI，真实交互/截图/桌面壳全量测试待主机 B 复核；本片不重复 VS-06 的 GAP-016/017，也不重复 VS-12 GAP-040（删除书架后缓存孤儿）与 VS-11 GAP-039（换源后旧章节缓存孤儿）。

## 1. 结论摘要

- **主链路静态/轻量通过**：缓存概览六分类统计（含 Other 兜底、从未访问/最近访问、字节数格式）、按 kind 精确清理与全部清理、清理前 `PendingConfirm::ClearCache` 二次确认、清理失败保留条目并返回阶段+key、成功/失败后重载真实剩余概览、维护页缓存卡/分项行与空态、阅读页离线缓存浮层诚实说明“逐章明细与缓存全部章节未接入”、清理成功写会话日志并 toast、账户菜单缓存入口到维护页均存在真实接线；T1 定向测试 `q_cache_maintenance` 3/0、`e_basic_maintenance` 7/0、`xy-reader-app --lib` 30/0 全通过。
- **暂不判 A**：新增 4 个 P2 缺口（**GAP-068～071**）与 3 个观察项（**OBS-040～042**）；VS-06 已登记 GAP-016（错误文案直出英文/OS 错误/key/路径）与 GAP-017（跨进页瞬态消息残留）本片仍存在，沿用原编号不重复；待主机 B 真实 UI 复核与用户确认修复批次。
- **核心新发现**：阅读页“当前章 已缓存/未缓存”不是按当前章真实缓存命中判断，而以“本次打开是否命中缓存 (`ChapterContent.cached`) + 章节缓存总条目 >0”推断；首次从源加载已写入缓存却显示未缓存（探针 `fresh_open_content_cached=Some(false), chapter_entries=1, binder_says_cached=false`），清理当前章后若其他章节仍有缓存（或部分失败残留）又显示已缓存（探针 `current_cleared_other_present_content_cached=Some(true), chapter_entries=1, binder_says_cached=true`）。
- **UI 线程约束**：维护页刷新概览、清理全部/分类、打开维护页/阅读页浮层时的概览查询均在 Slint 回调内同步执行 SQLite 查询、逐条删除 blob 文件与 DB 行，违反 `XY-ARCH-011 §1.2` “UI 线程不阻塞（目标 16ms 外必须后台）”与 §6.1 “缓存清理不阻塞主线程”。

## 2. 五层链路复核

| 层 | 位置 | 核对结果 |
|---|---|---|
| 模型/端口 | `crates/xy-reader-model/src/cache/cache_kind.rs`、`cache_overview.rs`、`crates/xy-reader-app/src/features/settings/state.rs`、`crates/xy-reader-store/src/cache/cache_repository.rs`、`crates/xy-reader-store/src/blob/file_blob_store.rs` | `CacheKind` 六变体+Other 兜底（`from_code` 非法→Other、`is_clearable` 仅 5 类）、`CacheOverview::from_entries` 固定六行/总字节/最新访问；`LoadCacheOverview`/`ClearCache` 同步端口可测试；`FileBlobStore::remove` 对缺失文件容忍、路径逃逸拒绝 |
| Feature/状态 | `crates/xy-reader-app/src/features/settings/maintenance.rs:110-203`、`state.rs` | `load()` 触发 `refresh_cache_overview`；`clear_cache(kind)` 成功写 `cache_message`/清 `cache_error`/重载概览，失败清 `cache_message`/写 `cache_error`/尽力重载剩余概览；`refresh_cache_overview` Ok 清 error 但**不触碰旧 message**，Err 只写 error 也**不清旧 message**（GAP-070）；概览/清理全部/删除行均同步（GAP-069） |
| Store/文件 | `crates/xy-reader-store/src/cache/cache_repository.rs:1-258`、`cache_store.rs`、`file_blob_store.rs`、`0010_create_cache_entries.sql` | `list_all`/`list_by_kind` 正确；清理逐条先 `blob.remove` 再 DB 删行，失败保留行并带阶段/key；全部清理遍历未知 kind；`Other` 无单独清理入口但全部清理会删除；schema v11 无新增迁移 |
| Binder/投影 | `apps/reader-desktop/src/bindings/maintenance.rs:118-166,238-298`、`bindings/confirm.rs:74`、`bindings/reader.rs:857-921`、`bindings/bookshelf.rs`/`navigation` | 维护页 `on_refresh_cache`/`confirm_clear_cache` 同步调用；阅读页入口走二次确认，成功刷新浮层+toast+日志；失败只写全局 `error_text`，不投影 `reader-cache-error` 也不重读概览（GAP-071）；`project_reader_cache` 当前章状态口径见 GAP-068 |
| UI/原型 | `apps/reader-desktop/ui/pages/MaintenancePage.slint:245-335`（527 行）、`ui/components/ReaderCacheSheet.slint`（335 行）、`ui/pages/ReaderPage.slint:1445-1474`、`ui/app.slint`（742 行） | 维护页缓存卡（总览/刷新/清理全部/空态/错误/成功/height 累加）、分项行（其他仅展示无清理按钮）、二次确认、阅读页浮层（当前章行/汇总/说明/清理按钮）；文案单行 elide 见 OBS-040；错误条覆盖关系见 GAP-071；原型旧占位文本见 OBS-041 |

## 3. 轻量测试与探针

- `cargo test -p xy-reader-app --test q_cache_maintenance --offline -j 1`：**3 passed / 0 failed**（1.34s）——分类/全部清理不误删用户表与 Explore 缓存、失败保留行并报告阶段、未知 kind 计入 Other 且全部清理可删。
- `cargo test -p xy-reader-app --test e_basic_maintenance --offline -j 1`：**7 passed / 0 failed**（2.32s）——含 `cache_clear_only_clears_chapter_cache_and_keeps_user_data`、`restore_succeeds_with_warning_when_cache_clear_fails`、备份恢复不含缓存。
- `cargo test -p xy-reader-app --lib --offline -j 1`：**30 passed / 0 failed**。
- 临时只读探针 `crates/xy-reader-app/tests/vs18_probe.rs`（运行后已删除，不入库；`host-a/vs18_probe.txt`）：**1 passed / 0 failed**（1.01s），两章夹具书在内存库+临时 cache 目录中：
  - 首次打开（源取正文并 `try_cache` 写入）：`fresh_open_content_cached=Some(false) chapter_entries=1 binder_says_cached=false`
  - 第二次打开（命中缓存）：`second_open_content_cached=Some(true) chapter_entries=1 binder_says_cached=true`
  - 清理全部章节缓存后：`after_clear_content_cached=Some(true) chapter_entries=0 binder_says_cached=false`
  - 清理后写入“其他章节”缓存行模拟部分残留/他章缓存：`current_cleared_other_present_content_cached=Some(true) chapter_entries=1 binder_says_cached=true`
  - 说明：`binder_says_cached` 严格复现 `bindings/reader.rs:907` 条件 `content.cached && chapter_cache_entries > 0`。
- 格式/门禁（探针源码删除后）：根 `cargo fmt --all -- --check` exit 0；桌面 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 members=15 target_crates=11/11 errors=0 warnings=0；schema v11（`0001`～`0011`）。
- 日志：`host-a/vs18_tests.txt`、`host-a/vs18_probe.txt`、`host-a/vs18_format_and_gates.txt`。

## 4. 缺口与观察项

### GAP-068（D+B+UI，P2，探针确认）：阅读页离线缓存浮层“当前章 已缓存/未缓存”口径错误（首次加载与他章残留均误报）

- **位置/证据**：`apps/reader-desktop/src/bindings/reader.rs:898-910` 用 `Some(content) if content.cached && chapter_cache_entries > 0 => ("已缓存", true)` 判断当前章；`ChapterContent.cached` 在 `crates/xy-reader-model/src/library/chapter.rs` 与 `crates/xy-reader-store/src/reader/chapter_content.rs:122-128` 仅表示**本次读取是否命中缓存**，而首次从源取正文成功后会 `try_cache` 写入（`chapter_content.rs:87-110`）仍返回 `cached:false`。`CacheRepository` 只有全量/按 kind 概览与清理，没有“按当前章 `cache_key` 是否存在”的查询，浮层用章节缓存总数推断当前章状态。探针见 §3：首次打开 DB 已有 1 条 `kind=chapter` 行，浮层条件为假显示“未缓存”；清理当前章后仅因库里还有另一章缓存，浮层条件为真显示“已缓存”。`XY-DESIGN-006 §1.4` 第 137 行与 `XY-IMPL-051` 把该推断写成现行口径，属于把缺能力固化为文档。
- **影响**：正常首次读新章时明明刚写入缓存却显示“当前章 未缓存”，用户会误以为缓存未生效；清理当前章后若其他章节还有缓存（或部分清理失败残留），仍显示“已缓存”，与统计项/实际可见状态矛盾；可能诱导用户误点清理或误判缓存已清空。不影响正文与数据安全。
- **修复方向（未实施）**：在 `CacheRepository`/`ContentCacheRepository` 增加只读存在性查询（如 `contains_chapter_cache(cache_key)` 或 `ContentCacheStore::is_cached(book_id, chapter_id)`，复用 `chapter_cache_key`）；`project_reader_cache` 用真实当前章存在性生成 `current_state/current_cached`，不以“本次命中 + 总条目>0”推断；清理成功/失败后按快照重投影；同步修正 `XY-DESIGN-006 §1.4/§7` 与 `XY-IMPL-051` 的状态口径；补探针转正测试（首次加载已缓存/仅其他章残留/全清/部分失败）。不改 schema v11。

### GAP-069（D+E，P2，源码确认）：缓存概览查询与清理在 UI 线程同步执行，未走 AsyncTasks，无在途禁用/进度/取消

- **位置/证据**：`apps/reader-desktop/src/bindings/maintenance.rs:238-247` `on_refresh_cache` 同步调用 `MaintenanceFeature::refresh_cache_overview()`（全表读取缓存行并聚合）；`:120-131` `confirm_clear_cache` 在确认框 `accept_confirm` 的 Slint UI 回调里同步调用 `maintenance_mut().clear_cache(kind)`（对分类/全部逐条执行 `FileBlobStore::remove` 文件系统删除 + SQLite 删行，`CacheRepository` 一次遍历全部条目）；`on_open_maintenance` 的 `load()` 与阅读页 `on_open_reader_cache → project_reader_cache` 同样同步查概览。未使用项目既有 `AsyncTasks`/请求代次（`XY-IMPL-031/032` 工作池模式）；违反 `XY-ARCH-011 §1.2` 硬约束 1（任何可能超过一帧操作必须后台）、§6.1（缓存清理不阻塞主线程）与 `XY-PLAN-017` 异步重任务约束；与 VS-13 GAP-046（P1 导入/URL 同步）、VS-15 GAP-055（P2 诊断导出同步）同族。
- **影响**：缓存条目成千上万时（图片/音频/章节文件），点击“刷新概览/清理全部/清理某类”或打开维护页/离线缓存浮层，UI 线程被同步文件删除与 DB 遍历阻塞，可能数秒无响应；清理无“正在清理”状态、按钮不禁用，用户可重复点击触发二次确认；退出页面/关窗无法取消。
- **修复方向（未实施）**：按 `XY-IMPL-031/032` 模式新增缓存请求代次槽（如 `cache_overview`/`cache_clear`），概览读取与清理移到 `AsyncTasks` 固定工作池，完成后回 UI 线程 `apply_maintenance_snapshot`/`project_reader_cache`、写日志与 toast；清理在途禁用刷新/清理按钮并显示忙态，过期代次结果丢弃；`confirm_restore` 内清理章节缓存同样通过可异步入口或至少在恢复流程后后台执行；保留同步 Host/Feature API 供测试与 CLI。补集成/状态测试并请 host-b 用大量缓存条目测 UI 无卡顿/防重。

### GAP-070（D+UI，P2，源码确认）：刷新/重载概览失败保留旧成功消息，成功与错误并存；刷新成功也不清旧成功消息

- **位置/证据**：`crates/xy-reader-app/src/features/settings/maintenance.rs:125-139` `refresh_cache_overview`：Ok 仅 `cache_error = None`，不触碰旧 `cache_message`；Err 只写 `cache_error`，同样保留旧 `cache_message`。`clear_cache` 成功路径先写 `cache_message` 再 `reload_overview_after_clear(true)`；`reload_overview_after_clear` 失败时（`:183-203`）只写 `cache_error`（若 primary 为空改为刷新错误），也保留成功 `cache_message`。`MaintenancePage.slint:294-307` 同时渲染 `cache-error` 与 `cache-message`（卡片高度各 +30px）。结果：清理成功“已清理全部缓存：N 条…”后，若紧接着点“刷新概览”失败或自动重载失败，页面同屏显示绿色旧成功与红色新错误；刷新成功也不会清掉遗留成功文案直到下一次操作。与 VS-06 GAP-017（跨进页残留）不同，本项是页面内刷新/重载路径，GAP-017 只清 `load()` 不能覆盖；与 VS-13 GAP-048、VS-15 GAP-056、VS-16 GAP-061、VS-17 OBS-039 同族。
- **影响**：用户看到互相矛盾的成功/错误提示，无法判断本次刷新是否成功；旧成功文案保留到下一次清理，可能被误认为当前概览是最新结果。
- **修复方向（未实施）**：统一缓存反馈槽——`refresh_cache_overview` 开始/成功/失败都清理旧的瞬态 `cache_message`（或清理成功后只保留下一次操作前的提示但任何 error 必须清 message）；`reload_overview_after_clear` 失败时清 `cache_message` 仅保留 error（可合并“已清理但概览刷新失败”的明确措辞）；UI 至多渲染一条反馈或明确错误优先；补 mock CacheRepository 失败路径测试（成功→刷新失败→仅 error；失败→成功→仅成功）。与 VS-06 GAP-016/017 同批回归。

### GAP-071（D+UI，P2，源码确认，待 host-b 真实 UI 确认重叠/遮挡）：阅读页离线缓存浮层清理失败不投影浮层错误与最新概览，改走全局错误条并与浮层重叠

- **位置/证据**：`apps/reader-desktop/src/bindings/maintenance.rs:132-164` 当路由为 Reader 时，清理成功分支调 `project_reader_cache`（刷新浮层统计/当前章并清 `reader-cache-error`），但 **Err 分支**只取 `snapshot.cache_error` 写会话日志并 `window.set_error_text(message)`，不调用 `project_reader_cache`，也不 `set_reader_cache_error`；`ReaderCacheSheet` 的错误区绑定 `root.cache-error`（`ReaderPage.slint:1453` ← `ReaderUi.reader-cache-error`），因此失败时浮层内错误区仍为空/旧值，且部分清理已删除的剩余概览也不重投影到浮层（仍显示旧条目数/旧当前章状态）。同时 `ReaderPage.slint:1469-1474` 把全局 `error-text` 绝对定位在 `y = height - 220px`、高 42px，`ReaderCacheSheet` 面板高 `min(height-40,436,height-108)` 居中（`XY-DESIGN-006 §1.4`）：1280×800 时面板 y≈182..618、全局错误 y=580..622 覆盖面板底部按钮区；720×520 时面板 y≈54..466、全局错误 y=300..342 覆盖面板中部，且错误 `Rectangle` 声明在浮层之后绘制在其上层。源码可确认错误写到了错误控件；真实视觉重叠/是否遮挡清理/关闭按钮待 host-b 截图确认。
- **影响**：用户在阅读页离线缓存浮层点“清理章节缓存”失败时，浮层内看不到失败原因（可能看到残留旧错误），错误反而以全局横幅压在浮层上，窄屏/宽屏位置错乱并可能遮挡底部按钮；浮层剩余条目统计/当前章状态与维护页快照不一致；若此前有旧 `reader-cache-error` 会继续误显示。与 GAP-016（错误文案内容）不同，本项是错误投影通道/布局问题。
- **修复方向（未实施）**：将清理失败错误与最新概览投影到阅读页浮层自有槽（`reader-cache-error`/`reader-cache-subtitle`/`pill`/`current-state`/`total-line`），避免在浮层打开时把缓存错误写到全局 `ReaderUi.error-text`；注意 `project_reader_cache` 当前会再次调用 `refresh_cache_overview` 并在成功时清 `cache_error`，需提供“从现有快照投影”的只读函数或在 `MaintenanceState` 区分清理失败错误与刷新错误，防止错误被后续刷新清掉；成功分支同步收敛；`ReaderPage` 全局错误条在 `cache-open` 时隐藏或让位于浮层；host-b 在 1280×800/720×520 用失败缓存夹具验证错误可见、不遮挡按钮、不丢旧概览。

### VS-18 观察项

- **OBS-040（P3，UI 可读性/布局，待 host-b 实测）**：`MaintenancePage.slint:294-307` 缓存错误/成功均单行 `overflow: elide`，卡片高度按 message/error 各 +30px 计（`:251-255`）；现状错误文本含 `清理{X}缓存失败：storage error: 清理缓存失败（{阶段}，key=…）` 较长（GAP-016 同源），在 720×520 会被截断，用户看不到完整阶段/key/原因；成功文案也较长可能被截断。若后续改 `wrap` 多行，固定 30px 高度会不够；建议修改为弹性行高 + 内部可读文本/详情展开，并配合 GAP-016 输出安全短中文；host-b 实测长错误/长成功在 1280×800 与 720×520 的截断与卡片高度。
- **OBS-041（P3，最新原型/文档漂移，非缺功能）**：最新整合原型账户菜单缓存说明仍写“可清理章节缓存与封面缓存；…缓存查看将在 VS-18 补齐”（`ui-prototype-paper-ink-integrated-v1.html:3441`），模态仅“关闭/清理缓存”（`:3448`）；当前维护页已实现六分类概览（5 类可清理+其他仅展示）、刷新概览、按类清理、清理全部并汇总释放字节，能力超出原型旧占位文本。阅读页离线缓存原型 `irCacheLayer`（`:2922-2935`, `:7505-7530`）有逐章缓存/清理与“缓存全部章节”，当前 `ReaderCacheSheet` 按 `XY-IMPL-051` 诚实说明未接入、只提供章节汇总与清理全部并写入 current chapter 状态；该边界已登记，不按缺功能判 D。建议在 `XY-DESIGN-006`/`XY-PLAN-016`/最新原型注记“维护页缓存概览已由 VS-18 落地；原型缓存模态为旧占位，阅读页逐章/缓存全部为后续能力”，避免验收时以旧文案判缺失；另 `XY-IMPL-023` 仍记录旧目录 `apps/reader-slice`/旧行数（630/398 等）及旧平台路径，属 GAP-004 旧路径文档族（暂停中），不新增重复编号。
- **OBS-042（P3，清理失败部分进度反馈/文案，随 GAP-016/070 处理）**：`CacheRepository::clear` 失败即停、此前已删条目不可回滚也不计入错误（`XY-IMPL-023 §7.3` 已登记语义）；当前 Feature 失败只写“清理{X}缓存失败：…”并重载真实剩余概览，不告知“已清理 N 条后在第 M 条失败/部分缓存已删除”。用户看到报错可能以为什么都没清，但统计又变少。建议在 `CacheClearError`/Feature 记录已清理条数与失败条目（不改变原子性/不回滚语义），错误或提示中明确“已清理 N 条，剩余清理失败”，且不显示成功文案；或者失败后仅在概览下加一行“部分条目已清理，详见统计”。若改公共错误模型按 `XY-ARCH-005`/端口契约同步文档与测试。
- **C 边界**：`XY-IMPL-023 §7` 已登记——无逐章明细/单章清理接口、无“缓存全部章节”、无 TTL/LRU/配额/命中率统计；`Other` 不提供单独清理只走全部清理；清理失败不回滚已删条目；备份/恢复不含 `cache_entries`；缓存 `byte_size` 为写入时记录值不实时扫描文件；真实桌面 UI/Windows/Android、大量缓存性能/卡顿/主线程耗时、旧库损坏路径行（`relative_path` 非法会导致该行每次清理失败且 UI 无删除单行入口，属数据损坏边界，当前只登记风险不另立缺口）未执行/未测。

## 5. UI 增量矩阵摘要

| 改造项 | UI 页面/控件 | 后端/用例 | 判定 |
|---|---|---|---|
| 维护页缓存概览卡（总数/占用/最近访问/刷新/清理全部/空态） | `MaintenancePage.slint:250-322` | `MaintenanceFeature::load/refresh_cache_overview`、`CacheOverview::from_entries`、`format_bytes` | 真实接线；同步 UI 阻塞 GAP-069；错误/成功同屏 GAP-070；长文案截断 OBS-040 |
| 缓存六分类行/按类清理/Other 仅展示 | `MaintenancePage.slint:324-380`、`on_request_clear_cache` | `CacheKind`/`ClearCache`、`DefaultCacheRepository::clear`、`ConfirmDialog` | 主链路通过；部分失败文案 OBS-042；同步清理 GAP-069 |
| 账户菜单「缓存」入口 | `app.slint` 账户菜单 → `MaintenanceUi.open-maintenance` | `on_open_maintenance`/`load` | 正常跳维护页缓存区域；最新原型旧文案见 OBS-041 |
| 阅读页离线缓存浮层汇总/当前章/清理按钮 | `ReaderCacheSheet.slint`、`ReaderPage.slint:1445-1458`、`project_reader_cache` | `MaintenanceFeature` 概览、`PendingConfirm::ClearCache`、`ReaderFeature.content()` | 汇总/二次确认/成功 toast+日志通过；当前章状态错误 GAP-068；失败投影/全局条重叠 GAP-071；逐章/缓存全部按 C |
| 缓存清理失败保留行与阶段/key | Feature/Repository/Binder | `clear_cache_failure_keeps_row_and_reports_readable_stage` | 后端语义通过；UI 错误文案直出细节沿 GAP-016，部分进度 OBS-042 |

## 6. 主机分工与资源估算

- 主机 A（2 vCPU/3.9 GiB/无 swap）：已完成只读初检/定向测试/探针/门禁/文档，未构建桌面真实 UI；若修 GAP-068（模型/端口+Store 查询+Binder 投影）、GAP-070（Feature 反馈槽+测试）、GAP-071（阅读页投影/错误槽，需 Slint 小改）宜由主机 A 先承担后端/Feature/Binder 小改+定向测试（预计 0.5～1.5 小时，内存峰值 <2 GiB）；GAP-069（AsyncTasks 后台化）改动面跨 `state.rs`/`bindings/maintenance.rs`/`reader.rs`/恢复流程，预计 1～2 小时 + 测试，内存仍 <2.5 GiB，但真实 UI 按压/卡顿验证需主机 B。
- 主机 B（5 vCPU/8.2 GiB，仍不可用/待恢复）：先按既有队列执行 VS-05～VS-13、VS-15、VS-16、VS-17 的 host-b 复核，再基于 `origin/task/vs18-audit-a` 建 `task/vs18-audit-b` 复核本片；真实 UI 构建单任务峰值约 3.0～3.9 GiB/20～40 分钟（视缓存），8.2 GiB 足够，禁止并行多桌面构建；GAP-068 需真实阅读/缓存浮层；GAP-069 需大量缓存条目性能/忙态/防重；GAP-071 需失败缓存夹具在 1280×800/720×520 截图确认错误可见、不遮挡按钮。
- 修复批次建议（待用户确认）：GAP-068+070 可先小批（后端存在性查询/状态投影/反馈槽，风险低、可测试）；GAP-071 与 GAP-069 同属 Binder/阅读页异步化，可与 VS-15 GAP-055、VS-06 GAP-016/017 合并为“维护后台任务/反馈/错误投影”批次；OBS-041/042 随文档与批次收口。

## 7. 主机 B 复核提示词（可直接转发）

```
你在另一台主机复核星阅项目 XY-PLAN-017 阶段 2 的 VS-18「缓存查看与维护补全」只读审计。仓库 origin：git@gitee.com:liangjiahe-gitee/xingyue-review.git，先 fetch，基于 origin/task/vs18-audit-a 新建工作树与分支 task/vs18-audit-b（不要改 main，不要 force，不重写历史；只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs18-b* 证据，不改业务代码/UI/schema/依赖）。若 VS-05～VS-13、VS-15、VS-16、VS-17 的 host-b 队列尚未完成，按顺序先完成它们再执行本片。

先完整阅读：docs/test/evidence/ui-backend-audit-20261227/19_vs18_audit.md（GAP-068～071、OBS-040～042）、08_vs06_audit.md（GAP-016/017、OBS-012～014，不重复编号）、03_gap_register.md 中 VS-06/VS-18 段，以及 XY-IMPL-023、XY-IMPL-051、XY-IMPL-020 §7、XY-ARCH-005/007/008/011、XY-DESIGN-005/006、XY-SPEC-007、XY-ENG-001/002、最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html（账户菜单缓存入口 :3438-3448、阅读页离线缓存 irCacheLayer :2922-2935/7505-7530）与当前 MaintenancePage.slint / ReaderCacheSheet.slint / bindings/maintenance.rs / bindings/reader.rs:857-921。遵守架构文档、UI 架构文档、其他文档规范与最新整合原型；只读复核，不修代码。

任务：
1. 轻量测试与门禁：cargo test -p xy-reader-app --test q_cache_maintenance --offline -j 1、e_basic_maintenance、xy-reader-app --lib；根/桌面壳 cargo fmt --check；python3 tools/ui_gate.py、python3 tools/engine_gate.py；报告真实结果，失败不掩盖。
2. 真实 UI（1280×800 与 720×520，当前基线桌面壳，不用旧构建截图）：账户菜单「缓存」进入维护页，核对缓存概览（总条目/占用/最近访问/空态）、刷新概览、六分类行（5 类可清理、其他仅展示）、按类清理与清理全部二次确认（取消/确认/Esc/遮罩）、清理成功消息与释放字节/统计刷新、失败错误文案与剩余条目、重建重启后缓存仍在/清理后不在；阅读页三点菜单→离线缓存浮层核对副标题/pill/当前章/总览行/说明/清理按钮禁用态与二次确认，成功 toast/日志/浮层刷新，失败路径，关闭重开。
3. 重点复核缺口：
   - GAP-068：首次打开新章（源取正文后应写入缓存）离线缓存浮层当前章是否显示“未缓存”；清理当前章后若其他章节仍有缓存（或只清其他章节）是否仍显示“已缓存”；清空全部后是否“未缓存”；记录浮层当前章与统计是否一致。
   - GAP-069：准备大量缓存条目（例如数百/数千条 chapter/image 等夹具或批量写入缓存表+blob），点击刷新概览/清理全部/分类/打开维护页/打开阅读页离线缓存，观察 UI 是否卡顿/无响应，清理中是否无忙态/按钮可重复点击/无进度；记录主线程阻塞现象与耗时，不要求修改代码。
   - GAP-070：先成功清理一次看到绿色成功消息，再触发概览刷新/重载失败（例如临时改 DB 权限或构造失败缓存夹具），确认旧成功消息是否与新错误同屏；刷新成功是否清旧成功。记录截图。
   - GAP-071：在阅读页离线缓存浮层清理章节缓存失败（例如缓存文件不可删/只读目录/坏行夹具），确认浮层内 `reader-cache-error` 是否为空/残留旧值、剩余统计是否更新，以及全局错误条是否压在浮层上/遮挡清理/关闭按钮（1280×800 与 720×520 各截图）。
   - 既有 VS-06 GAP-016（错误文案直出英文/storage error/阶段/key/绝对路径）与 GAP-017（关闭重进旧「已取消恢复」/瞬态消息残留）确认仍存在，不重复编号；OBS-040（长错误/成功单行 elide 截断与卡片高度）、OBS-041（最新原型旧“缓存查看将在 VS-18 补齐”文案/阅读页逐章与缓存全部未接边界）、OBS-042（部分清理失败未提示已清理 N 条）按实际记录。
4. 新增发现按 GAP-072 起/OBS-043 起编号（先读 03_gap_register.md 确认当前最大编号）；证据写入 docs/test/evidence/ui-backend-audit-20261227/remote-vs18-b.md 与截图/日志（remote-vs18-b*），报告主链路是否通过、缺口复现/未复现结论、新增缺口、未执行项与环境限制。只推送 task/vs18-audit-b；完成后回传分支/提交、证据路径、结论与待用户决定事项。
```

## 8. 文档同步清单（本片仅审计文档）

- 新增：`19_vs18_audit.md`、`host-a/vs18_{tests,probe,format_and_gates}.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/顶部 VS-18 块/§3.16/§20）、`02_ui_delta_matrix.md`（标题/顶部状态/§1.15/§21）、`03_gap_register.md`（标题/顶部 VS-18 块/GAP-068～071 与 OBS-040～042/优先级）、`04_evidence_index.md`（标题/§26）、`docs/plan/XY-PLAN-017_*`（状态/适用基线/切片表/§8.13/changelog）、`README.md`、`00-项目文档总索引.md`（v5.10）、`docs/guide/XY-OVERVIEW-001_*`（补记 31）。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 50b350f`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs18-audit-b`；当前 4 GiB 主机在最新审计链完成静态/源码/轻量自动化复核，真实 UI/桌面壳/根全量列入待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 50b350f`；只读审计，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-023/051`、`XY-IMPL-020 §7`、`XY-ARCH-005/007/008/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006 §1.4/§7`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3/002` 与最新整合原型账户菜单缓存入口/阅读页离线缓存浮层段落。
- 轻量自动化（日志 `host-a/vs18_single_tests.txt`）：`q_cache_maintenance` **3/0**（1.47s）、`e_basic_maintenance` **7/0**（3.01s）、`xy-reader-app --lib` **30/0**。
- 门禁/静态（日志 `host-a/vs18_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs18_single_source_checks.txt`）：
  - **GAP-068 仍存在**：`bindings/reader.rs:898-910` 仍以 `content.cached && chapter_cache_entries > 0` 推断当前章「已缓存」，`content.cached` 仅表示本次读取是否命中；Store 仍只有 `chapter_cache_key` 生成函数，无按当前章 key 的存在性查询；首次从源加载写入缓存仍会显示未缓存、清当前章后他章残留仍会显示已缓存。
  - **GAP-069 仍存在**：`bindings/maintenance.rs:176-205` `on_open_maintenance` 同步 `load()`；`:238-247` `on_refresh_cache` 同步 `refresh_cache_overview()`；`confirm.rs:73-75 → maintenance.rs:120-165` `confirm_clear_cache` 在确认回调同步 `clear_cache(kind)` + `snapshot()`；`bindings/reader.rs:861` 打开离线缓存浮层同步刷新概览；维护 Binder 无 `AsyncTasks`/请求代次/忙态禁用，UI 线程阻塞约束未改。
  - **GAP-070 仍存在**：`MaintenanceFeature::refresh_cache_overview`（`maintenance.rs:125-139`）Ok 只清 `cache_error` 不触碰 `cache_message`、Err 只写 `cache_error` 不清旧 `cache_message`；`reload_overview_after_clear`（`:183-203`）失败保留旧成功消息；`MaintenancePage.slint:294-307` 仍同时渲染 `cache-error` 与 `cache-message`（各 +30px 单行 elide）。
  - **GAP-071 仍存在**：`confirm_clear_cache` 阅读页 Err 分支（`maintenance.rs:151-165`）仍只 `set_error_text(message)`、不调用 `project_reader_cache`/`set_reader_cache_error`，不更新浮层剩余概览；`ReaderPage.slint:1453` 浮层错误仍绑 `cache-error`，而全局错误条仍绝对定位 `y=height-220px` 高 42px 并绘制在浮层之后，重叠/遮挡风险仍在（待真实 UI）。
  - **OBS-040 仍存在**：`MaintenancePage.slint:251-255` 卡片高度按 message/error 各 +30px，`:294-307` 长错误/成功单行 `overflow: elide`，截断与换行高度不足风险仍在。
  - **OBS-041 仍存在**：最新整合原型仍写「缓存查看将在 VS-18 补齐」及阅读页「缓存全部章节」；`XY-IMPL-023` 旧目录/旧行数/旧平台路径滞后未改（旧路径族随 GAP-004 暂停，不重复编号）。
  - **OBS-042 仍存在**：`CacheRepository::clear` 失败即停、不回滚不报告已清理条数；Feature 失败只写「清理{X}缓存失败：…」并尽力重载概览，未提示部分已清理条数。
  - **VS-06 GAP-016/017 仍存在**：错误仍直出 `storage error`/阶段/key/路径；`restore_cancel` 仍写「已取消恢复」等瞬态消息残留模式未改，沿用原编号不重复。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-068～071 与 OBS-040～042、VS-06 GAP-016/017 状态不变（待用户确认修复批次）；**VS-18 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-18）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——账户菜单「缓存」进维护页、缓存概览（总条目/占用/最近访问/空态）、刷新/按类清理/清理全部二次确认（取消/确认/Esc/遮罩）、成功消息与释放字节/统计刷新、失败文案/剩余条目、重启持久；阅读页三点菜单→离线缓存浮层副标题/pill/当前章/总览/说明/清理按钮禁用与二次确认、成功 toast/日志/刷新、失败路径、关闭重开；重点验证 GAP-068 首次新章/他章残留/全清/部分失败状态一致、GAP-069 大量条目（数百/数千）时卡顿/忙态/防重/无进度、GAP-070 成功→刷新/重载失败旧成功同屏与刷新成功清旧消息、GAP-071 失败时浮层错误可见且不遮挡按钮（1280×800/720×520）、VS-06 GAP-016 错误安全文案/GAP-017 跨进页残留、OBS-040 长文案截断、GAP-016 失败夹具；宽窄屏/深色/115% 与 DB 快照。
