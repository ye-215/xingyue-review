# XY-IMPL-015：VS-14「首页补全」实现记录 v1.0

> 依据：`XY-ARCH-005` v1.1 §2.2 / §8.1 / §8.2、`XY-DESIGN-004` v1.1 §5、`XY-SPEC-007` v2.0、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

按 `XY-ARCH-005` §8.1 / §8.2：首页 P1 补推荐入口、刷新、推荐源切换与详情入口；阅读目标、WebDAV 卡片、模块管理、自定义集合不进入本切片。

- **首页推荐入口**：`HomeFeature` 通过 `SearchBooks` 发现用例加载推荐列表，展示书名、作者、来源与类型；
- **推荐源切换**：按推荐结果的 `source_name` 汇总可选源，支持「全部 → 各书源 → 全部」切换过滤；
- **首页刷新**：显式「刷新」按钮重新读取统计、最近阅读、阅读记录与推荐内容（桌面壳以按钮代替下拉手势）；
- **推荐 → 书籍详情 → 加书架 / 阅读**：点击推荐进入详情，详情沿用加入书架/更新目录动作，并新增「开始阅读」按钮；
- **最近阅读 → 书籍详情**：新增 `LoadBookDetailForBook` 用例，直接从书架权威数据（`books` + `chapters`）组装详情，不依赖网络发现源，本地 TXT 书同样可用；
- **详情返回来源**：详情页返回按钮根据进入来源在「← 首页 / ← 搜索」间切换，返回首页后重新加载首页快照。

不做：今日阅读目标（P2）、WebDAV 状态卡（P2）、首页模块管理/自定义集合/Dashboard 个性化（P2）、下拉手势刷新（改为按钮）、推荐算法/分页（当前取发现端口返回列表）。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | 新增 `search/usecases/load_book_detail_for_book.rs`：按 `book_id` 读取 `Book` 与 `Chapter` 组装 `BookDetail`（`detail_key = shelf:{book_id}`），缺失返回 `BookNotFound`；接入 `search/mod.rs` 与 `lib.rs` 导出。 |
| Data | 复用现有 `DefaultBookRepository` / `DefaultChapterRepository` / `FixtureBookDiscovery`，无新增适配。 |
| Platform | 无 schema 变化，沿用迁移版本 9。 |
| Feature | `HomeFeature` 注入 `SearchBooks`，状态新增 `recommendations`、`sources`、`active_source`；新增 `refresh()`、`cycle_source()`；`load()` 委托 `refresh()`；`BookDetailFeature` 注入 `LoadBookDetailForBook`，新增 `load_for_book(book_id)`。 |
| Host | `bootstrap` 组装 `SearchBooks` 给首页、`LoadBookDetailForBook` 给详情 Feature，无新增 Host 访问器。 |
| UI | `app.slint` 首页改为「最近与推荐」：新增刷新按钮、推荐区块、推荐源切换按钮、推荐卡片；最近阅读卡片新增「详情」按钮；详情页返回标签动态化并新增「开始阅读」按钮。`bindings/home.rs` 映射推荐列表与来源标签；`main.rs` 接入 `refresh-home`、`cycle-home-source`、`open-home-detail`、`open-home-book-detail`、`read-detail-book`，并记录详情来源以正确返回。 |

## 3. 数据与不变量

- 首页不写权威数据：推荐来自 `BookDiscoveryPort::search_books("")`，统计/最近/记录来自 `LoadReadingHome`；
- 推荐源切换只过滤已加载列表，不触发额外网络/数据库请求；刷新时若当前选中源已不存在则回到「全部」；
- `load_for_book` 只读 `books` 与 `chapters`，不调用发现端口；详情中的目录与书架目录一致；
- 从首页推荐加入书架仍走 `AddBookToShelf` 幂等逻辑；已经加入的书重复点击不会新增书籍；
- 详情返回：`detail_from_home = true` 时关闭详情回到首页并刷新首页快照；从搜索进入时回到搜索结果页；
- 无数据库迁移，备份格式与 schema 版本保持 9。

## 4. 验证

- 新增 `crates/xy-reader-host/tests/m_home_completion.rs`（3 项）：
  - `home_loads_recommendations_and_cycles_recommendation_sources`：加载 3 条推荐、2 个推荐源；循环切换得到 2 → 1 → 3 条且来源过滤正确；
  - `home_refresh_reloads_stats_and_shelf_detail_comes_from_authoritative_data`：新增阅读会话后 `refresh()` 统计由 2 秒变 5 秒；`load_for_book` 返回 `shelf:{id}` 详情与 2 章目录、缺失书籍报错；
  - `home_recommendation_opens_detail_and_adds_to_shelf`：推荐 `detail_key` 加载详情、加入书架 4 章、书架出现《苍穹剑录》。
- 全量测试：**59 项通过**（Core 10 + Platform 6 + Host 43），无失败；
- UI 构建：`cargo build --manifest-path apps/reader-slice/Cargo.toml` 通过（仅既有未使用导入告警）。

## 5. 交付与后续

- 本记录与 `00-项目文档总索引.md` v4.4 一并交付；
- 下一步：**VS-15 导出与诊断**（P1 收尾切片）；
- 后续 P2：首页模块管理/自定义集合、WebDAV 状态卡。
- **口径更正（2026-12-24，见 `XY-IMPL-018`）**：今日阅读目标经裁定为 **P1**（`XY-DESIGN-004 v1.2` / `XY-ARCH-005 v1.2`），已立项为 **VS-20「首页补缺」**，不是 P2。
