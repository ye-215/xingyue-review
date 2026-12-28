# XY-IMPL-004：VS-04「B 找书加书架」实现记录 v1.0

> **历史路径/当前映射注记（2026-12-28，GAP-004/OBS-005 恢复修复）**：本记录写于旧壳阶段，以下旧名称仅作历史变更说明，不改写当时的验收结论与测试数字：
> - `apps/reader-slice` → `apps/reader-desktop`；
> - `xy-reader-core`（剩余用例）+ `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`；
> - `xy-reader-data` → `xy-reader-store`；`xy-reader-platform` 保留，但具体实现由壳层组合根注入；
> - 环境变量 `XINGYUE_SLICE_SEED_SOURCES_DEMO` → `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`；
> - 旧测试命令中的 `xy-reader-core/feature/host` 对应 `cargo test -p xy-reader-app`，`xy-reader-data` 对应 `cargo test -p xy-reader-store`，`reader-slice` 工作目录对应 `apps/reader-desktop`；schema 仍为 v11。


> 性质：垂直切片实现记录（对应主路径 B）
> 依据：`XY-DESIGN-004 v1.1`、`XY-ARCH-005 v1.1`、`XY-SPEC-007 v2.0`、`XY-ENG-001 v1.0`、`XY-IMPL-003 v1.0`
> 切片：B「找书加书架」（P0）
> 日期：2026-12-24
> 基线：延续 VS-01/VS-02/VS-03 新基线，不改旧 `apps/android`

---

## 0. 本轮结论

VS-04 在新分层上完成 B 主路径「找书加书架」的端到端闭环：

```text
书架 → 发现/搜索 → 书籍详情 → 加入书架（单一 UseCase）
→ 书架可见 / 分组定位 / 书架内筛选 → 更新目录（不丢进度）→ 打开阅读续读
```

覆盖：派生搜索结果、详情展示、单一 UseCase 组合写入书籍与初始章节、按 `(source_key, book_url)` 幂等加入、可选分组创建与定位、更新目录并保留 `read_progress`、书架搜索/分组筛选、加入后的书直接进入现有阅读链路、重启持久化。

---

## 1. 分层落地

| 层 | 位置 | 本轮内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | 扩展 `Book` 增加 `cover_url`/`intro`；新增 `BookSearchResult`、`BookDetail`、`ChapterDraft`、`AddBookResult`、`UpdateCatalogResult`、`BookGroup`；`BookRepository` 增加 `find_by_source_url`/`upsert_book`，`ChapterRepository` 增加 `replace_chapters`；新增 `BookDiscoveryPort`、`BookGroupRepository` 端口；新增 `SearchBooks`、`LoadBookDetail`、`AddBookToShelf`（含 `execute_with_group`）、`UpdateCatalog` 用例 |
| Data | `crates/xy-reader-data` | `BookRepositoryImpl`/`ChapterRepositoryImpl` 补齐 B 写入方法；新增 `BookGroupRepositoryImpl`；新增 `FixtureBookDiscovery` Adapter（静态搜索/详情/目录夹具，屏蔽在线规则解析）；`ReaderStore` 增加按源/URL 查书与分组读写方法 |
| Platform | `crates/xy-reader-platform` | SQLite 追加迁移 `0004_create_book_groups`；新增 `book_groups`/`book_group_members`；`books` 读写补 `cover_url`/`intro`；实现分组列表、按名称 ensure、成员 assigning、组内书籍查询；`replace_chapters` 继续在事务内替换目录，依赖 `read_progress.chapter_id ON DELETE SET NULL` 保留进度行与 `chapter_url` |
| Feature | `crates/xy-reader-feature` | 新增 `BookSearchFeature`（`SearchState`）、`BookDetailFeature`（`BookDetailState` / `BookDetailActionState`）；`BookshelfFeature` 增加 `load_with_query`、`load_group_with_query`、`groups()` |
| App Host | `crates/xy-reader-host` | 装配 `BookDiscoveryPort`、`AddBookToShelf`、`UpdateCatalog`、`BookGroupRepositoryImpl`；暴露 `search()`/`search_mut()`、`detail()`/`detail_mut()` |
| UI | `apps/reader-slice` | 书架新增发现/搜索入口、书架内筛选、分组 chip 过滤；搜索页（输入/结果）；详情页（书名/作者/来源/类型/章节数/简介/可选分组/加入书架/更新目录）；新加入书籍使用示例正文回退，可直接进入阅读页 |

依赖方向不变：`Host → Feature/Platform/Data → Core`；Feature 不直接操作 SQLite 或两个 Repository 的底层写细节，加入书架由 Core 单一 UseCase 组合。

---

## 2. 数据与迁移

新增迁移：`0004_create_book_groups`，迁移后 `schema_migrations` 最新版本为 `4`；v1/v2/v3 旧库自动升级，重复打开幂等。

新增/变更：

- `book_groups`：`id TEXT PK`、`group_code TEXT`、`name TEXT NOT NULL`、`cover_key TEXT`、`sort_order`、`is_visible`、`is_builtin`、`is_private`、`created_at`、`updated_at`；`group_code` 部分唯一索引、`name` 唯一索引；
- `book_group_members`：复合 PK `(book_id, group_id)`，FK 均 `ON DELETE CASCADE`；`sort_order`；索引 `idx_book_group_members_group(group_id, sort_order)`；
- `books.cover_url` / `books.intro` 纳入 Core 模型与 Platform 映射/upsert；
- 保持 `books` 的 `uq (source_key, book_url)` 作为加入书架幂等键。

---

## 3. 关键行为

### 3.1 搜索与详情是派生数据

- `SearchBooks` 只调用 `BookDiscoveryPort::search_books`，结果停在内存 Feature 状态，不写 `books`/`chapters`；
- `LoadBookDetail` 同样只取详情与目录草稿；
- 只有用户触发“加入书架”才进入权威表写入。

### 3.2 加入书架由单一 UseCase 组合写入

`AddBookToShelf`：

- 校验书名非空、`source_key`/`book_url` 非空；
- 先按 `(source_key, book_url)` 查询，存在则复用 `book_id` 并刷新元数据（`created=false`），不存在则创建 `Book`（`created=true`）；
- 更新 `name`/`author`/`source_name`/`toc_url`/`book_type`/`cover_url`/`intro`/章节总数/最新章节；
- 有初始目录时构造 `Chapter` 列表并写入；
- 可选分组：非空时 `ensure_group` 创建/复用分组，再写入成员关系；
- 重复加入不产生第二条书架记录，目录按当前详情刷新，`read_progress` 不被清空。

### 3.3 更新目录保留进度

`UpdateCatalog`：

- 读取书籍，按 `book_url` 向发现端口取最新目录；
- 空目录直接拒绝并保留现有目录，避免误清空；
- 事务内替换章节，再更新书籍章节总数/最新章节/更新时间；
- `replace_chapters` 删除旧章节时，`read_progress.chapter_id` 由外键置空，但进度行与 `chapter_url`/`chapter_index`/`chapter_offset` 保留；阅读恢复按 URL 重新定位章节，继续从原字符偏移续读。

### 3.4 书架定位与分组

- 书架全量、书架内搜索（按书名/作者/来源名，不区分大小写）、分组内书籍、分组内再搜索；
- 详情“加入书架”时可选填分组名，留空则只加入书架；
- 书架顶部显示「全部」与已有分组 chip，点击切换当前分组。

### 3.5 UI 流程

1. 书架 →「发现 / 搜索」；
2. 输入关键词 →「搜索」→ 结果列表（派生数据）；
3. 点击结果 → 详情页 → 可选填分组 →「加入书架」→ 提示“已加入书架 / 已写入 N 章”；
4. 点击「更新目录」→ 提示“目录已更新，共 N 章”，不清空进度；
5. 返回书架 → 新书可见；点击分组 chip 或筛选框定位；
6. 点击新书 → 打开阅读页，正文按章节标题生成示例正文，可保存进度/翻页。

---

## 4. 验证证据

### 4.1 自动化测试

命令：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
```

结果：**29 passed, 0 failed**（Core 10、Platform 6、Host 13；Data/Feature 由集成测试覆盖）。

新增覆盖：

- 搜索结果是派生数据：搜索命中后书架仍为空；
- 详情加载不落库；加入书架后书架可见且章节写入；
- 重复加入幂等：`created=false`、同一 `book_id`、书架不重复；
- 可选分组：按名称创建分组，组内查询可见；
- 书架查询过滤：按作者/关键词命中、无匹配返回空；
- 更新目录：章节替换后 `read_progress` 保留，URL/索引/偏移不变，重新打开按 URL 续读且跳过已读偏移；
- 迁移版本到 v4。

### 4.2 UI 构建与冒烟

- `apps/reader-slice`：`cargo check`、`cargo build` 通过；
- `cargo check --workspace` 通过（仅旧 `s3-render` 有既有 unused import 警告）；
- Xvfb 实际点击验证：
  - 启动书架 →「发现 / 搜索」→ 输入关键词 → 显示 1 条结果；
  - 点击结果进入详情 → 填写分组“玄幻” →「加入书架」→ 显示“已加入书架 · 已写入 4 章”；
  - 点击「更新目录」→ 显示“目录已更新，共 4 章”；
  - 返回书架：显示“苍穹剑录”与“星阅示例书”，分组 chip 出现“玄幻”；点击“玄幻”后仅显示“苍穹剑录”；
  - 点击“苍穹剑录”进入阅读页，正文生成并正常分页；
  - 重启应用后，书籍、4 章目录、分组“玄幻”与成员关系均保留；
  - 书架筛选框输入关键词 → 仅显示匹配书籍；
  - 数据库检查：`schema_migrations` 到 v4；`books` 含 2 本；`book_groups` 含“玄幻”；`book_group_members` 1 条；`苍穹剑录` 4 章。

---

## 5. 边界与后续

本次属于 B P0 范围，不包含：

- 真实在线书源的搜索/详情/目录规则抓取：目前用 `FixtureBookDiscovery` 提供静态夹具，规则解析与网络抓取留给后续在线适配器；
- 本地导入、添加 URL 阅读：按 P1 处理；
- 换源、批量下载、系列收纳、首页模块管理；
- 分组重命名/删除/拖拽排序/封面定制：当前仅支持按加入时的名称自动创建与书架 chip 筛选；
- 封面图片渲染与简介富文本：模型与数据库已保留 `cover_url`/`intro`，UI 只展示文本简介；
- 翻页动画/连续滚动排版仍沿用 VS-02 的边界说明。

下一步按切片顺序进入 **VS-05 D「订阅阅读」**。
