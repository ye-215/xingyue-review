# 07 VS-05 订阅阅读阶段 2 审计记录（主机 A 静态与轻量验证）

- 日期：2026-12-27
- 基线：`main 2091113`（VS-04 最终收口）；主机 A 分支 `task/vs05-audit-a`（基于 `2091113`，仅新增审计文档/证据，不改业务代码/UI/schema/依赖）。
- 范围：`XY-PLAN-017` 阶段 2 下一片 VS-05「订阅阅读」（`XY-IMPL-005`），叠加 `XY-PLAN-016` Phase 4 订阅双栏/动态分类/资源详情/内容舞台（`XY-IMPL-048`）与 M5-3 真实 RSS/Atom 抓取（`u_p4_dictionary_feed_host`、`xy-reader-net::feed`）。
- 结论（主机 A 初检，待主机 B 真实 UI 复核）：订阅主链路（源添加/幂等更新、刷新 upsert 保留已读/进度、失败保留旧条目、动态分类、资源列表/网格/分批加载、资源详情、文章分页/媒体占位/进度保存/重启保持）静态五层链路、主机 A 轻量测试均可用（`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`xy-reader-net feed_fetch` 4/0、`xy-reader-app --lib` 30/0、fmt/两门禁 0/0）。**主机 A 初检确认 GAP-013（D-P1 文章「标记已读」无效且虚假成功/单页文章无法标记已读）、GAP-014（D/E-P2 订阅错误文案直出英文前缀/内部细节并持久化）、GAP-015（D/UI-P2 添加订阅成功后弹窗不关闭/不选中新源/筛选可能隐藏新源，偏离最新整合原型）**；登记 OBS-009（添加弹窗文案与真实能力不符）、OBS-010（Alt+Right 前进恢复资源/舞台丢失 article_id）、OBS-011（源行 `state` 仅可访问标签，失败原因重进页面后不可见）。**VS-05 初检阶段暂不判 A**，待主机 B 真实 UI/自动化复核与用户确认修复批次；本轮未改生产代码。

## 1. 文档依据

- `XY-IMPL-005 v1.0`：VS-05 验收点（源 URL 幂等添加、分组去重、刷新事务 upsert、失败保留旧条目并记录状态、文章分页/媒体占位与进度/已读、重启保持）。文中 `apps/reader-slice`、`crates/xy-reader-{core,data,feature,host,platform}` 为旧壳路径，当前映射为 `apps/reader-desktop`、`xy-reader-app/store/model/net`（详见 `XY-IMPL-055/057`；历史文档路径漂移按 GAP-004 暂停项处理，不重复登记）。
- `XY-IMPL-048 v1.0`：Phase 4 订阅双栏、源筛选、动态分类、资源列表/网格/加载更多、资源详情、五类内容舞台、宽/窄屏路由与逐级返回；其 `apps/reader-slice`/`XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO` 旧名同步映射为 `apps/reader-desktop`/`XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO`（GAP-004 同类历史路径暂停项）。§4.1/§6 已登记跨源未读总数不可取时显示「未读 —」并禁用未读筛选、媒体舞台占位、旧路由 7 恢复兼容。
- `XY-PLAN-016`（Phase 4 订阅）与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`：双栏/窄屏钻取、源/资源/详情/舞台区块；原型 `submitAddSubscription()` 添加成功后 `closeModal()`、选中新源、`state.subFilter='全部'`、toast 提示。
- `XY-ARCH-005 v1.2`、`XY-ARCH-007 v2.0 §2.6/§2.8/§4.1/§4.3`、`XY-ARCH-008`（路由 5/6/16/17、返回栈/标题）、`XY-ARCH-009`、`XY-ARCH-011`；`XY-ENG-001 §7.3`、`XY-ENG-002`；`XY-DESIGN-004 v1.2 §3/§5`（订阅主路径 D、P0/P1 边界）、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006`；`XY-SPEC-003 v1.5 §2.13/VS-22`（订阅契约与 10 个回调）；`XY-SPEC-007 v2.0`（订阅表/收藏/阅读记录 P1 边界）。
- M5-3 真实订阅抓取：`xy-reader-net::feed::RealFeedFetch`（RSS 2.0 / Atom 1.0 / RDF，本地回环测试 `feed_fetch` 4/0）与 `CompositeFeedFetch`（`fixture://` 走夹具、其他走真实抓取，失败不回退夹具）；`OPML` 解析/生成在 `xy-reader-net::feed::opml`，当前无订阅导入/导出 UI（C 边界）。

## 2. 当前基线五层链路

| 层 | 入口/文件 | 事实核对 |
|---|---|---|
| 导航/UI | `apps/reader-desktop/ui/app.slint`（路由 5/6/7/16/17）、`ui/routes/{SubscriptionWorkspace,SubscriptionRoutes}.slint`、`ui/pages/{SubscriptionSourcesPage,SubscriptionArticlesPage,SubscriptionReaderPage,SubscriptionResourcePage,SubscriptionStagePage}.slint`、`ui/components/{SubscriptionPanels,SubscriptionAddDialog}.slint`、`ui/page_ui.slint`（`SubscriptionUi`） | 宽屏路由 5 双栏（源列表 + 动态分类/资源列表/网格）；窄屏路由 5 源列表、选源路由 6 资源列表；资源点击进 16 详情，主按钮进 17 舞台；旧路由 7 仅历史恢复；添加弹窗字段 URL/名称/分组/类型四类；资源详情显示分类/类型/来源·时间/摘要/按类型主按钮；舞台按文章/音频/视频/漫画/图片渲染分页或占位/进度/保存/标记已读 |
| Binder/导航 | `apps/reader-desktop/src/bindings/{subscription.rs,restore.rs,mod.rs}`、`src/navigation.rs`、`src/shell/window.rs`、`src/async_tasks.rs`、`src/app_state.rs` | `open-subscriptions` 重置会话状态并加载源/首源条目；宽屏 `select-subscription-source` 留双栏、窄屏 `push` 路由 6；刷新走 `AsyncTasks` + `generations.subscription_refresh` 代次并在回调内丢弃过期结果；`open-subscription-resource`/`open-subscription-stage` 管理 16/17 栈；`close-*` 返回逐级回退并重载；`restore_navigation` 用保存的 `sub_source_id`/`sub_article_id` 恢复 5/6/7/16/17；`navigate_forward` 对 16/17 存在 OBS-010 |
| Feature/用例 | `crates/xy-reader-app/src/features/subscription/{feature,state,media}.rs`、`subscription/usecases/{add_subscription_source,refresh_subscription,list_subscription_sources,list_subscription_articles,load_subscription_article,save_article_progress}.rs`、`feed_router.rs`、`assemble.rs` | `SubscriptionFeature` 持有六用例与源/条目/阅读器三态；`AddSubscriptionSource` trim URL、空名回落 URL、分组去空去重、`upsert_source` 幂等；`RefreshSubscription` 抓取事务外执行、唯一 `article_key` 去重、失败记录 `last_update_error` 并保留旧条目；`LoadSubscriptionArticle` 按保存偏移恢复并用排版端口分页；`SaveArticleProgress` 透传 `is_read`（已读不回退由 SQL 保证）；`CompositeFeedFetch` 双轨无回退 |
| 端口/适配器 | `apps/reader-desktop/src/composition/bootstrap.rs`、`crates/xy-reader-app/src/assemble.rs`、`crates/xy-reader-store/src/subscription/{feed_fixture,article_fixture}.rs`、`crates/xy-reader-net/src/feed/{fetch,mod,html,opml}.rs` | 生产装配 `RealFeedFetch::with_default_http()` + `FixtureFeedFetch` 经 `CompositeFeedFetch` 路由；`FixtureArticleContent` 优先返回条目 `content`，否则按类型生成文章/媒体说明；`RealFeedFetch` 超时 20s、最多 2 次、8 MiB、无 Cookie，解析失败映射结构化 `SourceFailure`（不泄漏响应体/查询串）；演示 seed 仅 `XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO=1` 写入 |
| 持久化/证据 | `crates/xy-reader-store/src/database/stores/subscription_store.rs`、迁移 `0005_create_subscriptions`（schema v11）、测试 `d_subscription`/`u_p4_dictionary_feed_host`/`xy-reader-net feed_fetch`、证据 `ui-redesign-20261226/phase4_subscription.md` 与 18 张 Phase 4 截图 | `subscription_sources` 按 URL 唯一 upsert 保留状态；`subscription_articles` 按 `(source_id, article_key)` 事务 upsert，更新来源字段但保留 `is_read`/`read_progress`；`save_article_progress` SQL `is_read = CASE WHEN is_read = 1 THEN 1 ELSE ?3 END`；失败只写源失败状态；schema v11 无 `0012+` |

## 3. 验收点核对

| 验收点（文档/原型要求） | 链路与证据 | 判定 |
|---|---|---|
| 1. 添加订阅源：URL 非空/trim、同 URL 幂等更新、空名默认、分组去重 | `SubscriptionAddDialog` → `SubscriptionUi.add-subscription` → `bindings/subscription.rs on_add_subscription` → `SubscriptionFeature::add_source` → `AddSubscriptionSource` → SQLite `upsert_subscription_source`；`d_subscription` 断言同 URL 更新不新增、分组 `["资讯"," 技术 "]` 去重；主机 A 探针空 URL 返回 `invalid input: 订阅地址不能为空` | **A（合法路径/幂等/去重）+ GAP-014（空 URL 错误前缀）+ GAP-015（成功弹窗/选中/筛选）+ OBS-009（文案）** |
| 2. 刷新拉取：真实 RSS/Atom 路径、首次新增/再次更新、失败保留旧条目与已读/进度并记录失败状态 | 刷新按钮 → `prepare_refresh_source` 后台 `SubscriptionRefreshTask` + 代次 → `RefreshSubscription` → `CompositeFeedFetch` → `RealFeedFetch`/`FixtureFeedFetch` → `apply_refresh` 单事务 upsert 或 `record_refresh_failure`；`u_p4_dictionary_feed_host` 2/0（本地回环 RSS/Atom/500/坏 XML 保留旧条目）；`d_subscription` 首次 3 新增、二次 4 拉取/1 新增/3 更新且已读偏移保留、失败保留旧条目；`net feed_fetch` 4/0；主机 A 探针失败源返回并持久化 `chapter content unavailable: 模拟订阅抓取失败: fixture://feed/fail.xml` | **A（核心行为）+ GAP-014（失败文案直出并写入 `last_update_error`）** |
| 3. 订阅双栏/窄屏源列表：源筛选（全部/失败）、源徽标/未读、动态分类、资源列表/网格、分批加载/已全部加载 | `SubscriptionSourcePane`/`SubscriptionDetailPane`/`SubscriptionListRoute`；`refresh_subscription_sources` 投影真实 `all_count/failed_count`、选中源已加载未读；跨源未读总数取不到显示「未读 —」且禁用未读筛选（`XY-IMPL-048 §4.1/§6` C 边界）；`project_subscription_list` 按当前源 `group_name` 去重生成「全部+动态分类」，默认每批 4 条与 `has_more`；切分类重置 limit；返回列表保留筛选/分类/视图/limit | **A（主链路）+ C（跨源未读总数未接计数接口）+ OBS-011（源行 state 仅辅助标签）** |
| 4. 资源详情：真实分类/类型/来源·时间/摘要、按类型主按钮；10 个回调均绑定 | `SubscriptionResourcePage.slint`、`SubscriptionResourceRoute`；`open-subscription-resource` → 设 `sub_active_article_id` → `apply_subscription_detail` 查 `articles_state` 投影标题/分类/类型/元信息/摘要/封面/主按钮（「播放视频/阅读漫画/播放歌曲/阅读文章/查看图片」）；`app.slint` 10 个回调均绑定 | **A（静态/投影核对，待 host-b 真实 UI 复核视觉）** |
| 5. 内容舞台：文章分页/进度/末页已读；音频/视频/漫画/图片占位与进度/保存/标记已读 | `SubscriptionStagePage.slint`；`open-subscription-stage` → `SubscriptionFeature::open_article` → `LoadSubscriptionArticle`（偏移 clamp/排版页/`page_for_offset`）→ `apply_subscription_reader`；`on_sub_reader_prev/next` 文章走 `prev_article_page`/`next_article_page`（末页 `is_read=true`），媒体按 25%/漫画图片 1 步进、`save_media_progress` 截断且已读不回退；保存/标记已读回调存在；`d_subscription` 覆盖文章翻至末页已读、音频 50→100+已读、漫画 1→4+已读、重启保持 | **A（文章分页/媒体进度）+ GAP-013（文章手动标记已读无效/单页不可达）+ C（媒体占位，无真实播放/页图）** |
| 6. 重启/恢复：源/条目/已读/进度持久化；路由 16/17 按保存 id 恢复；逐级返回 | `d_subscription` 重开 DB 断言源 4、已读与进度保留；`restore_navigation` 对 5/6/7/16/17 用保存 `sub_source_id`/`sub_article_id` 调 `open_subscriptions`+选源+开资源/舞台；宽/窄屏 `close-resource`/`close-stage` 回退并重载当前源 | **A（主链路/重启/逐级返回）+ OBS-010（Alt+Right 前进恢复 16/17 丢失 article_id）** |
| 7. 添加订阅弹窗交互与最新整合原型 | 原型 `submitAddSubscription()`：校验空 URL toast、添加成功 `closeModal()`、选中新源、`state.subFilter='全部'`、toast；当前 `on_add_subscription` 成功后仅清空 URL/名称/分组、刷新源、写 `sub_message`，**不关闭 `sub-add-open`、不选中新源、不重置筛选**；若当前筛选为「失败」，新源添加后在列表不可见；当前弹窗仍显示「支持 RSS / Atom / 媒体页」「留空则使用站点标题」 | **GAP-015（D/UI，P2）+ OBS-009（E-P3 文案与能力不一致）** |
| 8. 错误反馈：无效输入/刷新失败/打开内容失败/资源加载失败应安全中文、技术细节仅日志 | `SubscriptionFeature` 各方法仍存 `error.user_message()`；`RefreshSubscription` 记录 `error.user_message()`；Binder `添加失败：{error}`、`刷新失败（已保留上次条目）：{error}`、`打开内容失败：{error}`、`加载资源失败：{error}` 直出；Phase 4 失败源截图已有 `chapter content unavailable: 模拟订阅抓取失败: fixture://subscription-demo/fail`；主机 A 探针确认上述字符串 | **GAP-014（D/E，P2）** |
| 9. 异步/取消与切页不串数据 | 刷新走 `AsyncTasks` + `generations.subscription_refresh`；回调先比 token 再 `apply_refresh_source_result`；加载/打开/保存为本地 SQLite/排版同步；打开失败进入 `SubscriptionReaderState::Error` 并在舞台消息条显示；切源/切分类重投影只读当前源 | **A（刷新异步/代次）；回调在代次命中后再次 `load_articles` 属轻微重复读，不判 D** |
| 10. UI 不直连 DB/网络；Binder 只调 Feature/Host | `ui/**` 纯 Slint 模型/回调；`bindings/subscription.rs` 仅访问 `host.subscription()`/`subscription_mut()` 与路由/会话状态，无 `rusqlite`/`reqwest`/`RealFeedFetch`/解析器直连；真实抓取在 `xy-reader-net` 适配器，由组合根注入 | **A（静态通过）** |
| 11. 已知能力边界 | 真实媒体播放/漫画图片渲染/图片加载为占位与进度说明（`XY-IMPL-005 §5`、`XY-IMPL-048 §6`）；跨源未读总数/未读筛选禁用（`XY-IMPL-048 §6`）；源编辑/停用/删除/置顶、搜索源/条目、收藏/阅读记录、OPML 导入导出、规则订阅/登录未落地（`XY-DESIGN-004 §3.3/§5` P1/P2、`XY-IMPL-005 §5`）；「更多」按钮提示「订阅源/当前订阅源更多操作暂不可用」，不伪造菜单；真实外网抓取未在主机 A 执行（仅本地回环 `u_p4`/`feed_fetch`） | **C（已登记边界，不判 D）** |

## 4. 主机 A 实际执行

| 检查 | 结果 | 证据 |
|---|---|---|
| 临时只读探测测试（`crates/xy-reader-app/tests/vs05_probe.rs`，运行后已删除，不入库） | **1 passed / 0 failed**：`empty_add_error=invalid input: 订阅地址不能为空`；`refresh_failure_error=chapter content unavailable: 模拟订阅抓取失败: fixture://feed/fail.xml`；`refresh_failure_stored_error` 同串；`article_manual_mark_read save_ok=true is_read_after=false progress_after=0`；单页文章 `page_count=1 next_ok=false mark_save_ok=true is_read_after=false` | `host-a/vs05_probe.txt` |
| `cargo test -p xy-reader-app --test d_subscription --offline -j 1` | **1 passed / 0 failed / 0 ignored**，exit 0（夹具添加/幂等/两次刷新/失败保留/文章末页已读/音频漫画进度/重启） | `host-a/vs05_d_subscription.txt` |
| `cargo test -p xy-reader-app --test u_p4_dictionary_feed_host --offline -j 1` | **2 passed / 0 failed / 0 ignored**，exit 0（本地回环真实 RSS/Atom 刷新、500/坏 XML 保留旧条目且错误安全） | `host-a/vs05_u_p4_dictionary_feed_host.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored**，exit 0（含 `safe_error_text` 4 项既有单测） | `host-a/vs05_app_lib.txt` |
| `cargo test -p xy-reader-net --test feed_fetch --offline -j 1` | **4 passed / 0 failed / 0 ignored**，exit 0（RSS/Atom 解析、HTTP 失败 4xx 不重试、非 http 拒绝、解析失败安全） | `host-a/vs05_net_feed_fetch.txt` |
| `cargo fmt --all -- --check` / 桌面壳 `--check` | 两者 exit 0 | `host-a/vs05_format_and_gates.txt` |
| `python3 tools/ui_gate.py` | `ui_gate: app.slint=742 行；errors=0 warnings=0` | `host-a/vs05_format_and_gates.txt` |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，errors=0 warnings=0 | `host-a/vs05_format_and_gates.txt` |

未在主机 A 执行：桌面壳完整构建/测试与根 workspace 全量（4 GiB 主机链接内存/时间限制，交主机 B）；真实 UI 截图（交主机 B）；真实外网订阅源（仅本地回环自动化覆盖，外网未验证）；Android NDK、fixture 200 源私有语料、托管 CI 按既往受限处理。

## 5. 缺口与观察项（详见 `03_gap_register.md`）

- **GAP-013（D，P1，主机 A 探针确认）**：文章内容舞台「标记已读」无效且虚假成功。`bindings/subscription.rs on_sub_reader_mark_read` 的 `ArticleReady` 分支只调用 `SubscriptionFeature::save_article_progress_now(now)`，该方法以 `view.article.is_read` 原值保存进度，**从不把 `is_read` 置 true、也不更新 `reader_state.article.is_read`**；`apply_subscription_reader` 状态行仍无「已读」，但消息条显示「已标记已读」。主机 A 探针：未读文章打开后调用该路径 `save_ok=true / is_read_after=false / progress_after=0`；单页文章 `page_count=1` 时「下一页」直接返回 false，绕行末页自动已读也不可达，`mark_save_ok=true / is_read_after=false`。修复方向：在 `SubscriptionFeature` 增加显式文章「标记已读」方法（以当前 offset 保存并 `is_read=true`，同步更新阅读态 `article.is_read` 与数据库），Binder 改为调用该方法；补多页/单页未读文章手动标记已读测试及 Binder/UI 复核。不得只在 UI 改文案或改全局 `ReadingError::user_message()`。
- **GAP-014（D/E，P2，主机 A 探针 + Phase 4 既有截图确认）**：订阅错误文案直出 `ReadingError::user_message()` 英文前缀/内部细节，并把技术串写入 `last_update_error`。可复现：空 URL 添加 `添加失败：invalid input: 订阅地址不能为空`；失败源刷新 `刷新失败（已保留上次条目）：chapter content unavailable: 模拟订阅抓取失败: fixture://feed/fail.xml`（Phase 4 截图 `refresh-failed-1280x800.png` 已出现）；静态同类：`打开内容失败：subscription article not found: …`、`加载资源失败：subscription source not found: …`、`storage error:`。与 GAP-011 修复后的 `safe_error_text` 安全中文口径不一致；`RefreshSubscription` 记录失败状态也直接存 `error.user_message()`。修复方向：复用 `shared::error_text::safe_error_text` 在 Feature/Binder 做动作级安全中文映射（添加/刷新/加载源或资源/打开内容/保存），`RefreshSubscription::execute` 记录失败状态前同样映射（短中文原因可保留；含 `://`/英文前缀/SQL 回落动作级文案，原错误只写日志）；补错误文案测试；不修改全局 `ReadingError::user_message()` 投影，以免破坏既有测试口径。
- **GAP-015（D/UI，P2，主机 A 静态发现，待 host-b 真实 UI 确认）**：添加订阅成功后的交互偏离最新整合原型：`on_add_subscription` 成功后只清空表单、刷新源列表、`set_sub_message("订阅源已添加/已更新")`，**不关闭 `sub_add-open`、不选中新源、不把 `sub_source_filter` 重置为 0**。原型 `submitAddSubscription()` 明确 `closeModal()` + 选中新源 + `state.subFilter='全部'` + toast。若用户当前筛选在「失败」页再添加正常源，源虽写入 DB 但列表仍空（需手动切回全部）；弹窗停留也需用户再点取消；错误消息与成功消息复用 `sub_message`，关闭后主页面仍残留提示条。修复方向：成功分支写库后重置筛选为全部、关闭弹窗、按稳定 id（`draft.source_url.trim()` 在重新加载的 `sources_state` 中定位，不用列表显示下标）选中新源并按宽/窄屏规则加载条目；错误分支保持弹窗打开与表单内容；补 Binder/UI 回归；不改 schema/依赖。
- **OBS-009（E-P3，文案）**：`SubscriptionAddDialog.slint` 名称占位「留空则使用站点标题」与实现不符（`AddSubscriptionSource` 空名回落订阅 URL；原型按 URL hostname 取名）；底部「支持 RSS / Atom / 媒体页」与 `RealFeedFetch` 能力不符（仅 http(s) 的 RSS 2.0 / Atom 1.0 / RDF；随意 HTML「媒体页」解析失败；`OPML` 解析/生成存在于 `xy-reader-net::feed::opml` 但无导入/导出 UI）。建议文案改为「支持 RSS / Atom 订阅地址」「留空则使用订阅地址」，避免承诺不存在的能力；不单独列 D。
- **OBS-010（非阻断，键盘前进恢复边界）**：`shell/window.rs::navigate_forward` 的 `Route::SubscriptionResource | SubscriptionStage` 分支在调用 `invoke_open_subscriptions()` 之后才读取 `sub_active_article_id`，而 `on_open_subscriptions` 已把 `sub_active_article_id` 清空，因此 Alt+Right 前进到 16/17 只会回到订阅首页，无法恢复资源/舞台；正常点击返回/重启恢复（`bindings/restore.rs` 使用 `SavedNavigation::sub_article_id`）不受影响。建议后续清理时先捕获已保存 article_id，或提取与 `restore.rs` 共用的恢复助手。
- **OBS-011（非阻断，UI 可访问性/信息可见性观察）**：`SubscriptionSourceRow` 只显示名称与徽标，`SubscriptionSourceItem.state`（类型·启用·最近刷新成功/失败原因）仅放入 `accessible-label`，屏幕上不可见；刷新失败提示条只在本次操作后显示，切页/重启重进订阅页后只剩「失败」徽标，用户无法从界面查看 `last_update_error` 原因（读屏可读）。`XY-IMPL-005 §3.1` 旧描述称源卡片显示「类型 · 分组 · 最近刷新状态」，`XY-IMPL-048 §4.1` 按最新原型记录为「首字 + 名称 + 徽标」；建议阶段 3/5 明确口径（保留原型徽标但提供详情/辅助入口，或修正历史描述），当前不判 D。
- **C 边界（不判缺口）**：跨源未读总数/未读筛选、媒体真实播放/漫画图片渲染/图片加载、源编辑/停用/删除/置顶、搜索源/条目、收藏/阅读记录、OPML 批量导入导出、规则订阅/登录、真实外网订阅源与 Android NDK/fixture 200 源受限项；按 `XY-IMPL-005 §5`、`XY-IMPL-048 §6`、`XY-DESIGN-004 §3.3/§5` 记录。

## 6. 主机 B 复核清单与分工（提示词见 §7）

- **主机 A（当前主机，2 vCPU / 3.9 GiB 无 swap）已完成**：静态五层链路、`d_subscription`/`u_p4_dictionary_feed_host`/`app lib`/`feed_fetch` 轻量测试、临时只读探针、fmt/两门禁、审计文档与缺口登记；**不跑**桌面壳完整测试/根全量/真实 UI（内存与时间限制）。后续如用户确认修复：主机 A 负责业务/ Binder/UI 修复、轻量测试、方案与文档；主机 B 负责桌面壳/根全量/真实 UI 复核与证据。
- **主机 B（5 vCPU / 8.2 GiB 无 swap）本轮只读复核**：基于 `origin/task/vs05-audit-a` 建 `task/vs05-audit-b`，仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs05-b*` 证据（报告/日志/DB 快照/截图/夹具），不改业务代码/UI/schema/依赖；不碰已暂停项（OBS-003/OBS-004②/GAP-004）与移交 VS-16 的 GAP-012。
- **自动化**：桌面壳 `cargo test`（`apps/reader-desktop`）、根 workspace `--no-fail-fast --offline -j 1`（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` 用同一二进制 `nobody` 复验如实登记，不宣称 root 全绿）、`d_subscription`、`u_p4_dictionary_feed_host`、`xy-reader-net feed_fetch`、`xy-reader-app --lib`、`xy-doctor`、根/桌面 fmt、`ui_gate`、`engine_gate`、schema v11 无 `0012+`。
- **真实 UI（Xvfb+openbox，宽 1280×800 / 窄 720×520，独立隔离数据目录）**：
  1. 订阅双栏/窄屏钻取主链路：`XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO=1` 启动 → 源列表（全部 3/失败 1，未读 — 禁用）→ 源切换/失败筛选 → 动态分类（全部/推荐/视频/播客/漫画）→ 列表/网格切换 → 加载更多（4→8）→ 资源详情（文章/音频/视频/漫画/图片五类）→ 舞台 → 逐级返回保留筛选/分类/视图/limit → 完全重启保持。
  2. 添加订阅（GAP-014/015/OBS-009）：打开弹窗，空/纯空格 URL 点击添加记录文案（预期 `添加失败：invalid input: 订阅地址不能为空`）；合法夹具 URL/名称/分组添加，记录弹窗是否关闭、是否选中新源、失败筛选下是否可见、主页面/toast 文案；同 URL 再次添加观察幂等更新与提示；名称留空验证实际名称来源。
  3. 刷新与失败（GAP-014/OBS-011）：成功源刷新显示拉取/新增/更新数；二次刷新 3→4 且已读/进度保留；失败源（`fixture://feed/fail.xml` 或 seed 失效源）刷新记录原始英文前缀/URL 文案与旧条目保留；查看 DB `last_update_error`；切页/重启重进后检查失败源是否只剩「失败」徽标、错误原因是否可见/可访问。
  4. 文章已读（GAP-013）：打开未读文章（如「冬日读书笔记」或新夹具源条目）→ 记录初始未读与进度 → 点击「标记已读」→ 记录消息条「已标记已读」但状态行/返回重开/DB `is_read` 是否仍为 0；再翻到末页验证自动已读，验证保存进度/前后翻页/重启恢复；有条件用短正文单页源验证单页文章无法通过下一页转已读。
  5. 媒体舞台：音频/视频/漫画/图片分别进详情/舞台，检查标题/类型/来源/摘要/主按钮与占位说明、进度步进/保存/标记已读/重启保留；窄屏 720×520 弹窗/详情/舞台按钮不裁切与逐级返回。
  6. 可选本地回环真实抓取：用本机 `127.0.0.1` 临时 HTTP 服务提供 RSS/Atom/坏 XML，添加 `http://127.0.0.1:<port>/...` 源并刷新，验证真实抓取解析成功与失败文案安全中文（不访问外网）。
  7. 导航/恢复边界：检查 OBS-010（Alt+Left/Alt+Right 到资源/舞台是否回订阅首页）、OBS-011，并探索是否有主机 A 静态未覆盖的新问题（UI 布局/黑屏/错位/文案/状态残留/窄屏裁切/重启恢复）。
- **回传**：仅推送 `task/vs05-audit-b`（基于 `origin/task/vs05-audit-a` 最新提交），禁止 force push/改写已推送历史/推 main；报告 `remote-vs05-b.md`，日志 `remote-vs05-b-*.txt`，截图 `remote-vs05-b-screenshots/`，DB 快照 `remote-vs05-b-db-*.txt`，夹具（如需要）仅 `.test` 假域名；给出自动化/真实 UI 结论、GAP-013/014/015 是否确认、新增问题（N 编号由主机 A 汇总）、受限未执行项；不得把受限项写成通过。

## 7. 可直接转发主机 B 提示词

```text
你负责星阅项目 VS-05「订阅阅读」阶段 2 只读复核（主机 B）。仓库 git@gitee.com:liangjiahe-gitee/xingyue-review.git，分支基于 origin/task/vs05-audit-a 最新提交创建 task/vs05-audit-b；只允许推送 task/vs05-audit-b，禁止 force push、改写已推送历史或推送 main。

先读：docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md、docs/test/evidence/ui-backend-audit-20261227/07_vs05_audit.md、03_gap_register.md、01_slice_audit_matrix.md、02_ui_delta_matrix.md、04_evidence_index.md、docs/engineering/XY-IMPL-005_VS-05订阅阅读实现记录_v1.0.md、XY-IMPL-048_UI改造Phase4订阅完整流程实现记录_v1.0.md、XY-ARCH-005/007/008/009/011、XY-DESIGN-004/005/006、XY-PLAN-016、XY-SPEC-003 v1.5，以及最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html 的订阅部分。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项和已移交 VS-16 的 GAP-012。

本轮目标：验证 VS-05 订阅阅读主链路、宽/窄屏与重启恢复，复核主机 A 初检登记的 GAP-013（文章「标记已读」无效且虚假成功）、GAP-014（订阅错误文案英文前缀/内部细节 + last_update_error）、GAP-015（添加订阅成功不关闭弹窗/不选中新源/筛选可能隐藏新源）、OBS-009/010/011，并探索新问题；初检阶段只回传证据，不直接修复。

环境：5 vCPU / 8.2 GiB，CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target，PATH="$HOME/.cargo/bin:$PATH"，cargo 一律 --offline -j 1；真实 UI 用 Xvfb+openbox，宽 1280×800 / 窄 720×520，独立隔离数据目录，仅本地夹具或 127.0.0.1 回环，不访问外网。

自动化（真实运行并保存日志）：
- 桌面壳：cd apps/reader-desktop && cargo test --offline -j 1；
- 根 workspace：cargo test --workspace --no-fail-fast --offline -j 1；若既有 root 权限项 e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails 失败，用同一二进制 nobody 复验 7/0 并如实登记，不宣称 root 全绿；
- 目标：cargo test -p xy-reader-app --test d_subscription --offline -j 1；cargo test -p xy-reader-app --test u_p4_dictionary_feed_host --offline -j 1；cargo test -p xy-reader-net --test feed_fetch --offline -j 1；cargo test -p xy-reader-app --lib --offline -j 1；cargo test -p xy-doctor --offline -j 1；
- fmt：根 cargo fmt --all -- --check 与桌面壳 --manifest-path apps/reader-desktop/Cargo.toml -- --check；python3 tools/ui_gate.py；python3 tools/engine_gate.py；桌面壳 cargo build --offline -j 1；核对 schema 仍 v11 无 0012+。

真实 UI（至少 30～40 张截图 + DB 快照 + 报告）：
1) 主链路：XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO=1 隔离数据目录启动 → 1280 双栏（全部 3/失败 1、未读 — 禁用）→ 切换源/失败筛选 → 动态分类（全部/推荐/视频/播客/漫画）→ 列表/网格切换 → 加载更多 4→8 → 切分类重置/返回保留 → 五类资源（文章/音频/视频/漫画/图片）详情与舞台 → 返回逐级回退保留筛选/分类/视图/limit → 完全重启保持；720×520 源列表→路由 6 资源列表→详情→舞台→逐级返回。
2) 添加订阅（GAP-014/015/OBS-009）：打开弹窗；空/纯空格 URL 添加，记录“添加失败：invalid input: 订阅地址不能为空”及弹窗/表单状态；填写夹具 URL（如 fixture://feed/audit.xml）、名称留空或自定义、分组重复项，添加后记录弹窗是否关闭、新源是否被选中、当前筛选为「失败」时新源是否不可见、提示条与主页面残留；同 URL 再次添加验证幂等更新；观察名称留空实际名称与「留空则使用站点标题」「支持 RSS / Atom / 媒体页」文案是否一致。
3) 刷新/失败（GAP-014/OBS-011）：成功源首次/二次刷新（3→4，新增/更新数，已读与进度保留）；fixture://feed/fail.xml 或 seed 失效源刷新，截图原始英文前缀/完整 URL 文案，验证旧条目保留并查 DB last_update_error；切页/重启重进订阅页检查失败源是否只有失败徽标、错误原因在界面是否可见/读屏可访问。
4) 文章已读（GAP-013）：选未读文章（如冬日读书笔记或新夹具源条目）打开舞台，记录初始状态行/进度 → 点击「标记已读」→ 记录提示是否“已标记已读”但状态行无已读、返回列表/重开/DB is_read 是否仍 0 → 再翻到末页验证自动已读、保存进度/前后翻页/重启恢复；如可行用短正文单页源验证单页文章下一页不可用且手动标记已读仍不生效。
5) 媒体：音频/视频/漫画/图片分别详情+舞台，检查标题/类型/来源/摘要/主按钮与占位说明、进度±/保存/标记已读/重启保留；窄屏弹窗/舞台/按钮不裁切；错误态/空态（无源/空源）诚实。
6) 可选本地回环真实抓取：用 127.0.0.1 临时 HTTP 服务提供 RSS/Atom/500/坏 XML，添加 http 源刷新验证真实解析成功与失败安全中文（不访问外网）。
7) 导航/恢复：检查 OBS-010（返回后 Alt+Right 前进到资源/舞台是否掉回订阅首页）、OBS-011，并观察是否还有布局/文案/状态残留/重启恢复/窄屏裁切等新问题（新增问题单列现象、截图、复现、根因初判）。

回传要求：仅提交并推送 task/vs05-audit-b（基于 origin/task/vs05-audit-a），只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs05-b* 证据（报告 remote-vs05-b.md、remote-vs05-b-*.txt 日志、remote-vs05-b-screenshots/ 截图、remote-vs05-b-db-*.txt 快照/必要时 .test 夹具）；报告中列出每个自动化命令真实结果、GAP-013/014/015 确认或未复现、新增问题、受限未执行项（Android NDK、fixture 200 源私有语料、托管 CI、真实外网源需如实登记）。不要修代码、不要推 main、不要假称未执行项通过。
```
## 8. 主机 B 真实 UI/自动化复核结果（2026-12-28）

- 复核分支：`origin/task/vs05-audit-b @ ce83683`（基于 `task/vs05-audit-a @ 5fa9943`，仅新增 `remote-vs05-b*` 证据：报告 `remote-vs05-b.md`、53 张截图 `remote-vs05-b-screenshots/`、日志/DB 快照）；未改业务代码/UI/schema/依赖。
- 自动化真实结果：桌面壳 build exit 0；桌面壳 **34 passed / 0 failed / 2 ignored**；根 **418 passed / 1 failed**（既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`，同一二进制 `nobody` 7/0 有效 **419/0**，不宣称 root 全绿）；`d_subscription` 1/0、`u_p4_dictionary_feed_host` 2/0、`feed_fetch` 4/0、app lib 30/0、`xy-doctor` 7/0；根/桌面 fmt、`ui_gate` 742 0/0、`engine_gate` v1.6 0/0；schema v11 无 `0012+`。
- 真实 UI 主链路：宽屏双栏（全部 3 / 未读 — 禁用 / 失败 1）、源切换/失败筛选、动态分类、列表/网格/加载更多 4→8→9、五类资源详情与舞台（文章分页、音频/视频/漫画/图片占位与进度/已读）、窄屏 720×520 钻取、127.0.0.1 回环 RSS 解析与 HTTP 500 安全中文、逐级返回筛选/分类/视图/limit 保留、完全重启保持，均通过。
- 缺口复核：**GAP-013（D-P1）确认**（文章手动「标记已读」提示成功但 `is_read=0`；单页文章「下一页」不可用且手动仍无效；媒体「标记已读」正常）；**GAP-014（D/E-P2）确认**（空 URL 直出 `invalid input: 订阅地址不能为空`，失败源刷新直出 `chapter content unavailable: … fixture://subscription-demo/fail` 并写入 `last_update_error`；回环 HTTP 500 已是中文安全文案）；**GAP-015（D/UI-P2）确认**（添加成功弹窗不关闭、不选中新源、失败筛选下新源不可见；同 URL 幂等更新）；**OBS-009/010/011 全部确认**。
- 新增问题（由主机 A 汇总编号）：
  - **GAP-072（D+UI-P2，原 N1）**：任意舞台点击「标记已读/保存进度/下一页」产生消息条后，底部四个操作按钮被推出 1280×800 视口，720×520 同样出现（截图 `16/17/21/51`）；根因是消息条占用垂直布局高度但父容器未预留空间/未保持按钮可见。
  - **GAP-073（D+E-P2，原 N2）**：多页文章翻到末页自动已读（`is_read=1, read_progress=937`）后点「上一页」→「保存进度」，`read_progress` 被覆盖回 0（`is_read` 仍 1），重进回到第 1 页（截图 `59/60`、DB 快照）；根因是 `SaveArticleProgress` 直接写当前 offset，SQL 只保护 `is_read` 未保护已读文章进度。
- 判定与下一步：VS-05 主链路可用但 **暂不判 A**，待用户确认 GAP-013/014/015、GAP-072/073（OBS-009～011 随批次或后续处理）修复方案，再由主机 B 真实 UI 复验。受限未执行：Android NDK、fixture 200 源私有语料、托管 CI、真实外网源、真实屏幕阅读器验证。
