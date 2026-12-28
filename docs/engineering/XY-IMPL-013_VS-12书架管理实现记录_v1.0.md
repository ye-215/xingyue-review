# XY-IMPL-013：VS-12「书架管理」实现记录 v1.0

> 依据：`XY-ARCH-005` v1.1 §2.2 / §8.1、`XY-DESIGN-004` v1.1 §1.2、`XY-SPEC-006` v1.0 `books` / `book_groups`、`XY-SPEC-007` v2.0 §8、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

按 `XY-DESIGN-004` §1.2「首版可先做删除/置顶」收窄：

- 书架卡片新增「置顶 / 取消置顶」：置顶后排在书架最前，取消后恢复原顺序；
- 书架卡片新增「删除」：两步确认（点「删除」变为「确认删除」，再点才真正删除，可点「取消」撤销）；
- 删除清理：删除 `books` 行，由 SQLite 外键级联清理 `chapters`、`read_progress`、`bookmarks`、`book_group_members`；
- 书架列表与分组内列表统一按 `manual_order DESC` 优先排序，随后按原业务顺序；
- 置顶与删除操作成功后给出页面提示，错误显示在统一错误区。

不做（后续切片）：分组管理（新建/改名/排序/删除）、编辑态多选/移动分组/批量删除、拖拽排序、详情页换源入口、书籍信息独立面板。换源仍由阅读页入口承担。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `Book`、`BookSummary` 增加 `manual_order: i64`；`BookRepository` 增加 `set_book_manual_order`、`delete_book`；新增用例 `SetBookPinned`（置顶写入递增时间戳，取消写 0，书不存在报 `BookNotFound`）与 `DeleteShelfBook`（空 ID 拒绝，返回是否删除成功）；`library/mod.rs`、`lib.rs` 导出。 |
| Data | `BookStore` 增加 `set_book_manual_order`；`DefaultBookRepository` 转发两个新端口方法；`EmptyBooks` 测试替身补齐实现。 |
| Platform | `book_mapper` 的 `BOOK_COLUMNS` 与字段映射加入 `manual_order`；`book_store` 列表排序改为 `manual_order DESC, updated_at DESC, name ASC`，`set_book_manual_order` 只更新 `manual_order`（不改 `updated_at`，保证取消置顶恢复原序）；`book_group_store` 分组查询补 `manual_order` 列并按 `b.manual_order DESC, m.sort_order ASC, b.created_at ASC` 排序。 |
| Feature | `BookshelfFeature` 注入 `SetBookPinned`、`DeleteShelfBook`，新增 `set_pinned` / `delete_book` 方法。 |
| Host | `bootstrap` 组装两个用例并注入书架 Feature。 |
| UI | `ShelfBookItem` 增加 `pinned`；新增 `shelf-message`、`shelf-confirm-delete-index` 状态；书架卡片改为「打开区 + 置顶/删除操作区」，删除需二次确认；`bindings/bookshelf.rs` 映射置顶标记与「已置顶」副标题；`main.rs` 接入 `on_pin_book`、`on_delete_shelf_book`，操作后刷新书架并清空确认态。 |

## 3. 数据与不变量

- 不新增数据库迁移：`books.manual_order` 已在 `0001` 基线定义（默认 0），分组表沿用 `0004`；
- `manual_order > 0` 视为置顶；置顶顺序取 `max(now_ms, 原值+1)`，保证后置顶的排在前；
- `set_book_manual_order` 不修改 `updated_at`，取消置顶后回到原有 `updated_at` 排序位置；
- 删除只在 UI 二次确认后触发；数据层删除保持单语句，外键级联与备份数据集 `books/book_groups/book_group_members/read_progress/bookmarks` 现有定义兼容；
- 删除后 `load/load_group_with_query` 重新查询，`shelf_ids`、`shelf_pinned` 同步刷新，避免索引错位。

## 4. 验证

- 新增 `crates/xy-reader-host/tests/k_bookshelf_management.rs`（2 项）：
  - `pin_moves_book_to_top_and_unpin_restores_original_order`：置顶排序、二次置顶顺序、取消置顶恢复、持久化 `manual_order`、缺失书籍报错；
  - `delete_book_removes_shelf_entry_and_cascades_progress_and_bookmarks`：删除后书架/书籍/目录/进度/书签全部清理，其余书保留；重复删除返回 false，空 ID 拒绝。
- 全量测试：**51 项通过**（Core 10 + Platform 6 + Host 35），无失败；
- UI 构建：`cargo build --manifest-path apps/reader-slice/Cargo.toml` 通过（仅既有未使用导入告警）。

## 5. 交付与后续

- 本记录与 `00-项目文档总索引.md` v4.2 一并交付；
- 剩余 P1 切片：VS-13 本地导入（含 TXT 目录规则应用）、VS-14 首页补全、VS-15 导出与诊断；
- 书架分组管理、编辑态多选、拖拽排序归入后续 P1 书架增强，按新的垂直切片单独立项，不混入本切片。
- **口径更正（2026-12-24，见 `XY-IMPL-018`）**：上述增强已正式立项为 **VS-17「书架分组与编辑态」**，见 `XY-PLAN-006 v1.0`。

## 补充注记（2026-12-28）

- P5-C 书架（GAP-040/063/066/067）：删书/批量删书清理章节缓存文件与索引；信息弹层换源后全字段刷新；分组限长 12 字、删除按本数提示；遗留真实内置行只读归一为普通自定义分组，schema v11 不变（`XY-PLAN-021 §13`）。
