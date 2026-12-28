# 17. VS-16 发现页（发现/来源栏/分类书单）主机 A 只读初检报告（2026-12-28）

> 审计基线：`task/vs15-audit-a @ bbd1ded`；工作树 `/home/user/Doubao/chats/38461405970773506-vs16-audit-a-20261227`；分支 `task/vs16-audit-a`。只读排查：仅新增审计文档与证据，未改生产代码/UI/schema/迁移/依赖，未推 `main`。主机 B 仍不可用。
> 规范依据：`XY-PLAN-006`（VS-16 P0）、`XY-PLAN-007`、`XY-PLAN-016`、`XY-ARCH-005 §2.1/2.2/3/4.1/4.2/5`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 §4.3/§5.2/§11.1`、`XY-ARCH-009/011`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5 §2.12/2.13`、`XY-SPEC-006 v1.0 §2.6`、`XY-SPEC-007 v2.1 §7.2`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 发现页段落（约 2125-2155、2500-2538、6400-6485）。

## 1. 范围与不变量核对

- 范围：`XY-IMPL-021_VS-16发现页实现记录_v1.0.md` + 当前新基线发现页五层链路：`crates/xy-reader-model/src/explore/{explore_entry.rs,ports/explore_repository.rs}` → `crates/xy-reader-store/src/explore/{repository.rs,explore_source_port.rs,explore_cache_store.rs,fixture_explore_source.rs}` + `source_store.rs` → `crates/xy-reader-app/src/explore/usecases/{load_explore_entries,load_explore_categories,load_explore_books,set_explore_source_pinned,update_explore_source}.rs` → `crates/xy-reader-app/src/features/explore/{feature.rs,state.rs,error_text.rs}` → `apps/reader-desktop/src/bindings/{explore.rs,explore_projection.rs,search.rs,restore.rs,confirm.rs}` + `ui/pages/{DiscoverPage.slint,ExploreBooksPage.slint}` + `ui/components/DiscoverPanels.slint` + `ui/explore_ui.slint` + `ui/routes/DiscoverRoute.slint` + `ui/routes/SearchRoute.slint` + `ui/app.slint`；装配 `composition/bootstrap.rs`、`test_support/bootstrap.rs`；迁移 `0010_create_cache_entries.sql`；集成测试 `crates/xy-reader-app/tests/o_explore.rs`。
- 不变量：当前历史边界保留——发现入口仅 `is_enabled && is_explore_enabled`；置顶 `manual_order <= SOURCE_PIN_BASE`；真实网络/JS 规则发现源、超时/取消/并发去重归后续源适配阶段（`XY-ARCH-010`）；源删除/禁用/登录、P2 右上 M3 8 项筛选、当前筛选副标题不在 VS-16；示例源默认关闭（`XINGYUE_SLICE_SEED_SAMPLE=1` + `bootstrap.sample_source_seeded`）；`cache_entries` 为非权威派生表、不进备份；`XY-IMPL-021` 旧路径/schema 10/`app.slint=819`/78 passed/旧 12 App 单测为历史写法，不单判 D；`OBS-003/OBS-004②/GAP-004` 暂停；`OBS-005/006/007` 未纳入。
- 当前基线：schema v11（`0001`～`0011`，22 张表）；`ui_gate` `app.slint=742` 行 0/0；`engine_gate` v1.6 0/0；未改 `Cargo.lock`。

## 2. 五层链路静态核查

| 层 | 结论 | 关键事实 |
| --- | --- | --- |
| 模型/接口 | 基本对齐 | `ExploreEntry { source_id,name,source_type,source_url,explore_url,comment,group_names,is_pinned,is_enabled,is_explore_enabled }`、`ExploreCategory.source_id/category_key/title/order`、`ExploreBook.detail_key/source_key/name/author/source_name/book_type/cover_url/intro`、`ExploreBookPage.page/page_size/has_more`；`ExploreRepository::{list_entries,load_categories,load_books}` |
| Store/缓存 | 主链路可用；缓存失效有缺口 | `DefaultExploreRepository` 过滤 enabled+explore，置顶判定 `manual_order <= SOURCE_PIN_BASE`；`load_categories` key `explore:categories:{source_id}`，`load_books` key `explore:books:{source_id}:{category_key}:{page}:{page_size}`；TTL 30 分钟、`expires_at=0` 永不过期、旧缓存过期或 JSON 损坏当未命中；`load_books` 校验分类存在；`FixtureExploreSource` 仅 `fixture://`，未配置/未接入返回中文安全原因；`set_source_pinned` 未找到书源返回 `book source not found: id`（经 `safe_error_text` 回退安全文案） |
| 用例 | 主链路可用 | `LoadExploreEntries/Categories/Books`、`SetExploreSourcePinned`（置顶/取消 + `reload_entries_after_write`）、`UpdateExploreSource`（校验书源存在，更新名称/备注/分组/探索开关并保留 `source_url/is_enabled`，写后 reload） |
| Feature 状态 | 主链路可用；多项状态清错/筛选缺陷 | `ExploreFeature` 持有 5 个用例与 `ExploreState`；`load/select_source/refresh_source/select_category/load_more_books/set_pinned/update_source/open_search` 均有真实数据调用；错误统一 `err_text`→`safe_error_text`；`apply_entries` 清理不可见源展开/分类/书单并清失效选中；失败保留旧数据并置 `error/stale`；但旧错误/旧成功消息跨动作/跨源残留、`refresh_source` 吞书单失败、分组筛选滞留（见 §4） |
| Binder/UI | 真实接线；投影/交互有缺口 | 所有发现回调经 `host.explore_mut()` 同步驱动（当前仅内存/夹具，未接网络；未来真实源须按 `XY-IMPL-031/032` 走 `AsyncTasks`+代次）；详情来源 `DetailOrigin::Discover`，返回栈保留 `[Shelf, Discover, ExploreBooks, BookDetail]`；页面保留 `search-submit`→Search 页，`close_search` 回发现并重投影（未重新调用 load，保留来源展开状态）；宽屏双栏、窄屏手风琴/独立书单页；`entries_message`/`entries_stale` 未接入任何 UI，编辑弹层缺遮罩拦截/自适应，放弃编辑确认不继续原意图（见 §4/§5） |

## 3. 验证与证据（全部真实执行）

- 定向测试（`host-a/vs16_tests.txt`）：`cargo test --offline -j 1 -p xy-reader-app --test o_explore` **6 passed / 0 failed / 0 ignored**（1.79s）；`cargo test --offline -j 1 -p xy-reader-app --lib` **30 passed / 0 failed / 0 ignored**。
- 临时只读探针（`host-a/vs16_probe.txt`）：`crates/xy-reader-app/tests/vs16_probe.rs` **1 passed / 0 failed**，运行后源码已删除不入库。关键输出：
  - `gap012_good_status=Some(Ready)`、`gap012_good_error=Some("该源未配置发现入口")`、`gap012_good_stale=true`；
  - `group_filter_after_edit=Some("玄幻")`、`group_options_after_edit=["全部", "都市"]`、`visible_entries_after_edit=0`、`entries_status_after_edit=Ready`；
  - `msg_after_edit=Some("已保存发现源「星阅示例源」")`、`msg_after_load=Some("已保存发现源「星阅示例源」")`、`refresh_books_error=Some("发现源不存在或未启用")`、`refresh_books_msg_still=Some("已保存发现源「星阅示例源」")`；
  - `before_url=fixture://xingyue rows_explore_url=""`、`cats_after_load=Some(3)`、`books_after_load=Some(2)`、`cache_cats=true`、`cache_books=true`、`error_after_load=None`；
  - `refresh_partial_error=None`、`refresh_partial_stale=false`、`refresh_partial_message=Some("已刷新发现源")`、`refresh_partial_books_status=Ready`、`refresh_partial_books=Some(1)`。
- 格式与门禁（`host-a/vs16_format_and_gates.txt`）：根 `cargo fmt --all -- --check` exit 0；桌面壳 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 0/0；迁移 `0001`～`0011`。
- 未执行：当前基线桌面壳真实构建与 UI 截图（交主机 B）、桌面壳完整测试、根 workspace 全量、真实外网发现源、Android/Windows 实机、托管 CI。

## 4. 缺口（GAP）

> 续编号从 GAP-057 起；`GAP-012` 为 VS-04 移交项，本片核对后未关闭，不重复编号。

- **GAP-012（既有，D+UI-P2，移交 VS-16 后本片确认仍未修复）**：跨源旧错误/stale 残留。`features/explore/feature.rs` 的 `select_source` 在选中坏源失败写入 `error`/`stale=true` 后，再选中正常源（`load_categories_for` 成功置 Ready）既不清 `error` 也不清 `stale`；探针 `gap012_good_status=Some(Ready)` 同时 `gap012_good_error=Some("该源未配置发现入口")`、`gap012_good_stale=true`。共享单 `error/stale` 也导致源切换/分类加载/刷新彼此覆盖跨源状态。修复方向：`ExploreState` 按源/分类作用域保存错误与 stale，或至少在当前操作成功（`load`/`select_source` 成功、`load_categories_for` 成功、`load_books_page` 成功、`set_group_filter`/`clear_selection` 成功后重新投影当前作用域）时清理对应错误并正确复位 `stale`；补“坏源→好源”“失败→重试成功”回归。

- **GAP-057（D+UI-P2，新增）**：`refresh_source` 吞掉当前选中分类书单刷新失败并虚假报成功。`features/explore/feature.rs::refresh_source` 在 `load_categories_for(source_id, true)` 成功后，`let _ = self.load_books_page(...)` 忽略结果，随后无条件 `message=Some("已刷新发现源")`、`error=None`、`stale=false`。探针：分类成功、书单强制刷新失败（`ContentUnavailable("模拟书单刷新失败")`）后得到 `refresh_partial_error=None`、`refresh_partial_stale=false`、`refresh_partial_message=Some("已刷新发现源")`、`refresh_partial_books_status=Ready`、`refresh_partial_books=Some(1)`（旧书保留却宣称成功）。若刷新后选中分类被源移除（`发现分类不存在`）同样被吞。违背 `XY-PLAN-006` VS-16 “刷新发现源/分类，失败保留旧内容并给出状态提示”与 `XY-ENG-001 §7.3`；修复：检查 `load_books_page` 返回值，失败时保留 `load_categories_for` 产生的 `error`/`stale` 且不写成功消息；若分类已被移除则清选中分类/书单并给出明确中文提示；只有分类与当前分类书单均成功才置成功 `message`；补失败/分类消失回归。

- **GAP-058（D+UI-P2，新增）**：当前分组筛选在所属来源分组改名/移除后滞留，列表空白且“全部”未选中。`apply_entries` 只清理不可见的 `selected_source_id`，不校验 `group_filter` 是否仍存在于 `group_options`；`update_source` 引发 `reload_entries_after_write` 后亦不校正。探针：两源分组 `玄幻`/`都市`，筛选 `玄幻` 后把甲源改为 `都市`，得 `group_filter=Some("玄幻")`、`group_options=["全部","都市"]`、`visible_entries=0`、`entries_status=Ready`；UI 只剩未选中的「全部」chip 和空白列表，无空态/错误提示。修复：`apply_entries`/`load`/`update_source` 后若 `group_filter` 不在当前分组集合，重置为 `None`（“全部”）并保留/校正选中源；同时在 `DiscoverSourcesPanel`/`DiscoverPage` 对 `entries_status=Ready && visible_entries.len()==0` 增加安全空态兜底；补“改分组后筛选自动回落”“删除最后分组来源”回归。

- **GAP-059（D+UI-P2，新增，待 host-b 真实 UI 确认穿透/裁切表现）**：发现页编辑来源弹层 `SourceEditorOverlay` 缺遮罩指针拦截与高度自适应。`DiscoverPage.slint:44-165` 外层仅为背景 `Rectangle`，无全屏 `TouchArea` 拦截/无内层 `TouchArea` 吞事件（对比 `SourcePage.slint` compact 模态、`SubscriptionAddDialog.slint` 均有遮罩/面板 `TouchArea`），与 VS-12 GAP-044 同类，点空白/面板可穿透触发下层来源行、置顶/编辑/刷新按钮或分类；同时无遮罩点击取消/Esc 仅走全局返回；`height:396px` 固定且 `y=Math.max(24px,(parent.height-396)/2)`，`SourceRowEdit` 出现错误提示时纵向内容可能超过 396，720×520 窄屏/错误态有挤压/裁切风险。修复方向：按 `SubscriptionAddDialog` 模式增加全屏 `TouchArea`（空白点击→取消，脏表单走确认）与面板内吞事件 `TouchArea`；高度用 `Math.min(parent.height - 32px, 452px)` + 内部 `ScrollView`/紧凑间距；host-b 在宽 1280×800、窄 720×520 实测点击穿透与错误态。

- **GAP-060（D+UI-P2，新增，待 host-b 真实 UI 复核）**：放弃编辑确认不继续原意图，且无脏改动也弹确认。`bindings/explore.rs::on_open_sources` 只要 `explore_form_baseline.is_some() && edit_visible` 就直接打开 `PendingConfirmKind::DiscardExploreSource`，未调用 `is_explore_form_dirty`；`confirm.rs` 的 `DiscardExploreSource` 接受分支只调用 `discard_explore_source_edit(state, window, true)`（关闭弹层清表单），没有继续跳转书源管理或执行关闭发现页；`on_close_discover`/navigate_back 同样。用户点「管理书源」或返回后确认「放弃修改」，仍停在发现页，需要再点第二次；干净打开弹层点「管理书源」也会被多余确认。修复：`PendingConfirm` 携带后续动作（`OpenSources`/`CloseDiscover`/`None`），确认后先丢弃再执行对应动作；打开/关闭入口先判 dirty，未脏直接关闭并继续；补状态机/UI 回归。

- **GAP-061（D+UI-P2，新增）**：成功 `message` 与 `stale` 投影未接入 UI，且旧成功消息不清理。`explore_projection.rs` 已把 `snapshot.message`/`snapshot.stale` 写入 `ExploreUi.entries_message`/`entries_stale`，但 `DiscoverRoute.slint`/`DiscoverPage.slint`/`DiscoverPanels.slint` 全程未绑定/显示这两个字段（仅 `search.rs` 回填搜索页 `search_back_label` 等）；结果置顶/取消置顶/编辑保存/刷新成功 UI 无任何反馈，`stale=true` 也无“显示旧数据”提示，与 `XY-IMPL-021`/`XY-PLAN-006` “失败保留旧内容并给出状态提示”不符。另一方面 Feature `refresh_source`/`update_source` 成功后写 `message`，后续 `load()` 成功不清、`refresh_books` 失败只写 `error` 不清 `message`（探针 `msg_after_load` 仍为旧成功、`refresh_books_msg_still` 旧成功与 `error=Some("发现源不存在或未启用")` 并存），若 UI 直接绑定会重现 GAP-048/056 同类双提示。修复：在发现页左栏/详情页接线 `entries_message` 为短暂 toast/状态条、`entries_stale` 为醒目旧数据提示；所有新动作开始/成功/失败路径统一清理上一条成功消息，失败时保留当前错误与 stale；补“成功→失败无旧成功残留”“刷新失败旧数据提示可见”UI 回归。

- **GAP-062（D+B+E-P2，新增）**：书源更新/导入改变 `explore_url`/规则后，发现分类与书单缓存不失效。`DefaultExploreRepository` 缓存 key 只含 `source_id`（`explore:categories:{source_id}`、`explore:books:{source_id}:{category_key}:{page}:{page_size}`），不含 `explore_url`/`updated_at`/规则版本；`UpdateBookSource` 与 `upsert_book_source_draft` 不清理 `cache_entries`；`ExploreFeature::load` 的 `apply_entries` 对仍可见源保留 `categories_by_source`/`books_by_category` 内存缓存。探针把示例源 `explore_url` 改为空（模拟书源管理/导入更新）后调用 `load()`：`rows_explore_url=""`、`cats_after_load=Some(3)`、`books_after_load=Some(2)`、`cache_cats=true`、`cache_books=true`、`error_after_load=None`，即源已不可用仍展示旧分类/书单且无错误；真实 TTL 30 分钟内同样。修复方向：缓存 key 加书源 `updated_at`（或 explore 规则指纹）并在 `UpdateBookSource`/导入 upsert 时清理该源 `explore:%` 前缀缓存；`ExploreEntry` 带版本/updated_at，`apply_entries` 检测版本变化时清对应内存分类/书单/展开状态；刷新源时对已失效分类清理；补“更新 explore_url/规则后重载不命中旧缓存”回归。

## 5. 观察项（OBS）与边界（C）

- **OBS-034**：`XY-IMPL-021` 文档滞后——旧路径 `crates/xy-reader-core/data/feature/host`/`apps/reader-slice`、schema 10、`app.slint=819`、78 passed、旧 12 App 单测，与当前 `xy-reader-app`/`xy-reader-store`/`reader-desktop`、schema v11、`app.slint=742`、`app lib=30` 不符；另 `bindings/search.rs:208` 声称 `close_search` 回发现“重新加载 Explore”，实际未调用 `load()`（保留源展开/筛选更符合返回预期，但注释/实现记录需对齐）。
- **OBS-035**：UI 原型与实现差异——最新整合原型发现页来源行仅名称 + 箭头（右侧无操作按钮），当前 `SourceRow`/`SourceCompactRow` 增加分组/类型副标题与置顶/编辑/刷新 3 个小按钮（82px 操作区），窄 720 左栏更拥挤；原型右侧默认选中源与“全部”分类直接显示书单，当前需再点分类且 `ExploreBooksPage` 声明的 `books-page-label` 未渲染、宽屏右栏无单独「刷新书单」按钮（刷新源可刷新当前分类）；这些属实现扩展/原型差异，待 host-b 真实 UI 评估是否影响窄屏可读性与原型一致性，不单独判 D。
- **OBS-036**：`DefaultExploreRepository::list_entries` 对每个可见源逐个 `list_book_source_group_names` 查询（N+1）；`write_cache` 失败会让已成功抓取分类/书单整体失败；`apply_books_page(append)` 不按 `detail_key` 去重，真实源若分页重叠可能重复卡片；`load_categories`/`load_books` 读缓存未按源 `updated_at` 失效（见 GAP-062）；`update_source`/`set_pinned` 已写库但 `reload_entries_after_write` 失败时返回失败（真实写入已生效但 UI 报失败，与 VS-15 GAP-056 同类临界）；`refresh_source` 只强制刷新当前选中分类页 1，其它分类缓存保留至 TTL。
- **C 边界**：真实网络/JS 发现源、超时/取消/并发去重归后续源适配（`XY-ARCH-010`）；源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题不在 VS-16；`cache_entries` 不进备份/不参与 `CacheRepository`；源编辑仅四字段（名称/备注/分组/探索开关）、不编辑 URL/规则；只读边界不建真实网络源。
- 与既有缺口关系：`GAP-012` 更新为“确认仍存在，待 VS-16 批次修复”；`GAP-048/056` 同族的“旧成功消息+错误并存”在发现页投影未接入 UI 时当前不可见，但状态层已成立，纳入 GAP-061；`GAP-044` 遮罩穿透同族纳入 GAP-059；其余 VS-05～VS-13/VS-15 不重复编号。

## 6. UI 与最新整合原型对照摘要

- 入口与布局：发现页顶部搜索框 + 回车触发全局搜索（`open_search_from_discover` → Search 页，空词提示），右上「管理书源」真实跳转；宽屏双栏（左来源/分组 chips，右分类 chips/视图切换/书单/加载更多），窄屏手风琴来源+分类，点击分类进入 `ExploreBooksPage`；与最新原型总体结构一致；来源行增加 3 个操作按钮、分组/类型副标题属实现扩展（OBS-035）。空源提示/「管理书源」按钮与空态占位已在 VS-04 N2 修复，当前 `DiscoverPanels` 空态居中且 chips 固定。
- 交互反馈：失败保留旧数据、错误横幅+重试真实存在，安全中文由 `safe_error_text` 保证；但成功操作无 UI 反馈、`stale` 不可见（GAP-061），刷新源可吞书单失败（GAP-057），分组筛选可滞留空白（GAP-058），编辑弹层遮罩与高度待实测（GAP-059），放弃编辑确认不续动作（GAP-060）。
- 详情/返回/搜索返回：`DetailOrigin::Discover` 来源栈与 `navigation.rs` 测试存在，`restore.rs` 处理 `explore_source_id/explore_category_key` 恢复；`close_search` 回发现直接重投影保留状态（OBS-034 记录文案滞后）；宽屏恢复 `Route::ExploreBooks` 会归一为 Discover 双栏，符合宽屏形态。
- 文案：`ExploreBooksPage` 说明与页码 `books-page-label` 未显示（OBS-035）；其余安全错误与主链路文案无英文前缀/内部 ID 直出（探针中源未配置/未启用均为中文）。

## 7. 主机 B 可转发提示词（VS-16 只读复核）

```text
请基于主机 A 已推送的 `origin/task/vs16-audit-a` 新建独立工作树与分支 `task/vs16-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-16「发现页」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs16-b.md` 与 `remote-vs16-b*` 证据文件，并提交推送 `task/vs16-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/17_vs16_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-021*`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003 v1.5`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-ENG-001 §7.3`、`XY-PLAN-006`（VS-16 P0）与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 发现页/来源栏/分组 chips/分类/书单/加载更多段落（约 2125-2155、2500-2538、6400-6485）。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与其它 VS 已登记缺口；真实网络/JS 发现源、源删除/禁用/登录、右上 M3 8 项筛选、当前筛选副标题按 C 边界不判 D；`XY-IMPL-021` 旧路径/旧数字仅记 OBS。

复核目标：
1. 静态核对当前基线 `crates/xy-reader-model/src/explore/*`、`crates/xy-reader-store/src/explore/{repository.rs,explore_source_port.rs,explore_cache_store.rs,fixture_explore_source.rs}` 与 `source_store.rs`、`crates/xy-reader-app/src/explore/usecases/*`、`crates/xy-reader-app/src/features/explore/{feature.rs,state.rs,error_text.rs}`、`apps/reader-desktop/src/bindings/{explore.rs,explore_projection.rs,search.rs,restore.rs,confirm.rs}`、`apps/reader-desktop/ui/pages/{DiscoverPage.slint,ExploreBooksPage.slint}`、`ui/components/DiscoverPanels.slint`、`ui/explore_ui.slint`、`ui/routes/DiscoverRoute.slint`、`ui/routes/SearchRoute.slint`、`ui/app.slint`、`crates/xy-reader-app/tests/o_explore.rs`、迁移 `0010_create_cache_entries.sql`；确认主机 A 行号、GAP-012/057～062/OBS-034～036 结论（确认/否定/需补充），不重复编号。
2. 在当前基线构建桌面壳真实 UI（宽 1280×800、窄 720×520，隔离数据目录；可用 `XINGYUE_SLICE_SEED_SAMPLE=1` 开启示例源，空源另行测试）复现：
   - 主链路：发现页空源态/示例源列表/分组 chips/展开与收起/懒加载分类/宽屏双栏选中与窄屏 `ExploreBooksPage`/分类书单分页（夹具 `BOOK_PAGE_SIZE=2`，3 本两页：加载更多、到底、空/错重试）/点击书进详情并返回保留来源展开筛选/搜索框回车进 Search 与返回「← 发现」/置顶与取消置顶/编辑来源（改名称/备注/分组/探索开关保存与取消）/刷新发现源/清空或全部禁用源场景；核对每次操作真实写库/重读保持与 UI 状态一致。
   - GAP-012：在来源管理中放入未配置/未接入发现源的坏源与正常夹具源，先选坏源触发分类错误，再切正常源，截图/核对旧错误横幅是否残留/是否错误标 stale；记录当前 UI 是否显示 `entries_stale`/`entries_message`。
   - GAP-057：让当前源分类刷新成功但书单刷新失败（可用源规则/夹具或隔离 DB/适配方式，禁改业务代码），观察是否仍显示「已刷新发现源」成功且旧书单无错误、`error/stale` 是否被清；如无法自然触发，结合静态代码与单测记录受限项。
   - GAP-058：两源分属不同自定义分组，选中租户分组筛选后编辑其中/全部来源改分组或源管理禁用/改分组返回发现，观察分组 chips 是否还显示旧组、列表是否空白且“全部”未选中、有无空态。
   - GAP-059：打开编辑来源弹层，分别点空白遮罩、弹层内空白、底层来源行/置顶/编辑按钮，核对是否穿透触发下层操作；在 720×520 触发字段错误（空名称/重复名等）观察 396 固定高是否挤压/裁切/按钮不可点；Esc/遮罩点击行为。
   - GAP-060：打开编辑弹层，①不修改直接点「管理书源」/返回；②修改后点「管理书源」/返回出现「放弃修改」确认点确定，观察是否继续打开书源管理或关闭发现页，还是仅关闭弹层停在原页；核对是否需二次点击。
   - GAP-061：置顶/取消置顶/保存编辑/刷新成功后观察 UI 是否有任何成功提示；触发刷新/分类失败后观察旧成功消息是否与错误并存（若已绑定）；`entries_stale=true` 是否有可见旧数据提示。
   - GAP-062：示例源加载分类与书单后，在书源管理修改其发现入口/规则（或隔离 DB 更新 `explore_url`）返回发现/重启，观察旧分类/书单是否仍展示且无错误；记录 TTL 内表现与手动刷新后行为。
   - OBS-034～036：对照 `XY-IMPL-021` 文档滞后、最新整合原型来源行/默认分类/右栏刷新/窄屏操作区拥挤与 `books-page-label` 未显示；统计 N+1/刷新局部缓存/追加分页重复等观察项，不单独判 D，除非产生可见功能错误再按 GAP-063+ 登记。
3. 复跑定向验证（4 GiB 单线程约束用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test o_explore --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、根与桌面壳 `cargo fmt --check`；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 交付 `remote-vs16-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题（GAP-063+/OBS-037+，勿重复既有编号）、受限未执行项、提交哈希与推送分支；同步仅追加 01/02/03/04 VS-16 复核结论（不改写主机 A 初检证据）。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`17_vs16_audit.md`、`host-a/vs16_tests.txt`、`host-a/vs16_probe.txt`、`host-a/vs16_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题/状态行/VS-16 行/§3.14/§4/§18）、`02_ui_delta_matrix.md`（标题/状态行/§1.13/§3/§19）、`03_gap_register.md`（顶部状态、VS-16 段 GAP-012 更新 + GAP-057～062/OBS-034～036、优先级建议）、`04_evidence_index.md`（§24）、`docs/plan/XY-PLAN-017*`（状态/适用基线/切片表/§8.11/changelog）、`README.md`（顶部块）、`00-项目文档总索引.md`（v5.08）、`docs/guide/XY-OVERVIEW-001*`（补记 29）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`；探针源码已删除。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ bc5ebea`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs16-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ bc5ebea`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-021`、`XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型发现页段落。
- 轻量自动化（日志 `host-a/vs16_single_tests.txt`）：`o_explore` **6/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs16_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs16_single_source_checks.txt`）：
  - **GAP-012 仍存在**：`select_source` 切换源只更新 `selected_source_id`/懒加载分类，不清理共享 `state.error`/`stale`；`load_categories_for` 成功分支不清 `error/stale`；仍有失败源→正常源旧错误与 `stale=true` 残留风险。
  - **GAP-057 仍存在**：`refresh_source` 仍 `let _ = self.load_books_page(...)` 忽略当前分类书单刷新结果，随后无条件 `message=Some("已刷新发现源")`、`error=None`、`stale=false`。
  - **GAP-058 仍存在**：`apply_entries` 仍只 retain 可见源相关状态，未校验 `group_filter` 是否仍在当前分组集合；改分组后旧筛选仍可滞留致列表空白。
  - **GAP-059 仍存在**：`DiscoverPage.slint:15-79` 编辑来源弹层仍为固定高/固定 `y`、无全屏遮罩 `TouchArea` 与面板内吞事件拦截（待真实 UI 复核穿透/裁切）。
  - **GAP-060 仍存在**：`discard_explore_source_edit` 的取消路径已先判 dirty，但 `on_open_sources`（`explore.rs:665-681`）仍只要 `baseline.is_some() && edit_visible` 就直接弹 `DiscardExploreSource`（干净表单也弹）；`confirm.rs:64-66` 确认分支仍只 `discard_explore_source_edit(..., true)` 关闭弹层，不继续 `invoke_open_sources`，`on_close_discover` 同样未继续关闭发现页。
  - **GAP-061 仍存在**：`entries-message`/`entries-stale` 仍只在 `explore_ui.slint` 声明，`DiscoverRoute.slint`/`DiscoverPage.slint`/`DiscoverPanels.slint`/`explore_projection.rs` 无绑定/显示；Feature 成功 `message` 在后续 `load()` 成功时仍不清，失败时仍不清旧消息。
  - **GAP-062 仍存在**：缓存 key 仍仅 `explore:categories:{source_id}`/`explore:books:{source_id}:{category_key}:{page}:{page_size}`，无源 `updated_at`/规则指纹；书源更新/导入路径无 `explore:` 前缀清理；`apply_entries` 对仍可见源保留内存分类/书单缓存。
  - **OBS-034/035/036 仍存在**：`XY-IMPL-021` 旧路径/schema/行数描述滞后；来源行扩展操作区/原型差异/`books-page-label` 未显示仍待评估；N+1 查询、缓存写失败放大失败、追加分页未按 `detail_key` 去重、写后重载失败临界等观察项未改。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-012 确认仍未关闭，GAP-057～062 与 OBS-034～036 状态不变（待用户确认修复批次）；**VS-16 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-16）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——空源态/示例源（`XINGYUE_SLICE_SEED_SAMPLE=1`）/分组 chips/展开收起/懒加载分类/宽屏双栏与窄屏 `ExploreBooksPage`/分页加载更多到底/进入详情与返回保状态/搜索与返回/置顶取消/编辑来源保存取消/刷新；坏源→正常源旧错误与 stale 残留；分类成功书单失败仍虚假报「已刷新发现源」；改分组后筛选滞留空白；编辑弹层点遮罩/面板底层是否穿透、720×520 错误态固定高裁切；干净/脏编辑点管理书源或返回确认后是否续动作/是否二次点击；置顶/编辑/刷新成功无提示、旧成功消息与错误并存、stale 不可见；更新 `explore_url` 后 TTL 内仍显示旧分类/书单；原型来源行/默认分类/右栏刷新/`books-page-label` 与窄屏拥挤；宽窄屏/深色/115% 与 DB 快照。
