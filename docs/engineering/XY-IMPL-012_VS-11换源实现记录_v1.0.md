# XY-IMPL-012：VS-11「换源」实现记录 v1.0

> 依据：`XY-ARCH-002` v1.0 §换源、`XY-ARCH-005` v1.1 §2.2 / §8.1、`XY-SPEC-006` v1.0 `books` / `chapters` / `read_progress`、`XY-SPEC-007` v2.0 §8、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

- 阅读页新增「换源」入口：加载候选书源（按当前书名搜索并排除当前源+书籍 URL）→ 选择目标源；
- 换源更新来源元数据与目录，但保持 `book_id`、书架关系与 `read_progress` 行不变；
- 目标目录替换与书籍元数据更新在同一个 SQLite 事务内完成，任一失败回滚；
- 阅读进度按章节标题优先匹配新目录，匹配不到才回退旧 `chapter_index`，偏移原样保留，并重定位 `chapter_id/chapter_url`；
- 同源目标、空目录目标、不存在的目标源均拒绝，保留原书源与原目录；
- 发现夹具新增「星阅备用源」作为《苍穹剑录》的可换源目标（5 章），用于真实候选与切换验收。

不做：详情页换源入口、章节相似度模糊匹配、批量换源、自动选源。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `library/source_switch.rs`（`SourceSwitchCandidate` / `SwitchBookSourceResult`）；`BookRepository` 新增 `replace_book_with_chapters`；`FindBookSourceCandidates`、`SwitchBookSource` 用例，后者组合书籍、进度与发现端口。 |
| Data | `BookStore` 新增 `replace_book_with_chapters`；`DefaultBookRepository` 转发实现；`FixtureBookDiscovery` 增加《苍穹剑录》备用源详情与目录。 |
| Platform | `database/stores/book_store.rs` 实现单事务换源写入：upsert 书籍 + 删除旧章节 + 插入新章节，外键级联把旧书签 `chapter_id` 置空而保留书签行。 |
| Feature | 新增 `book_switch/{state,feature}.rs`（`BookSwitchState` / `BookSwitchFeature`），维护候选列表、当前 book_id、提示与错误。 |
| Host | 组装 `FindBookSourceCandidates`、`SwitchBookSource`、`BookSwitchFeature`，提供 `book_switch()` / `book_switch_mut()`。 |
| UI | `app.slint` 阅读页新增「换源」按钮与换源页；`bindings/book_switch.rs` 映射候选；`main.rs` 换源成功后先结束旧会话，再按保留进度重新打开同一 `book_id` 并开始新会话。 |

## 3. 数据与不变量

- 换源不新增或删除 `books` 行，仅更新 `source_id/source_key/source_name/book_url/toc_url/...` 与目录统计，`created_at` 保持；
- `chapters` 整表替换为该 `book_id` 的新目录，旧章节删除触发书签 `chapter_id ON DELETE SET NULL`，书签 `book_id/chapter_index` 保留；
- `read_progress` 保留原偏移；目标目录命中同标题章节时按标题定位，否则按旧索引 clamp；
- 换源事务失败时书与目录均保持旧值；事务成功但进度重定位失败时，旧进度仍可按 `chapter_index` 回退定位；
- 当前换源候选来自 `BookDiscoveryPort` 搜索 + 详情；真实书源引擎替换该端口即可接入。

## 4. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 33（A 1 / B 1 / C 11 / D 1 / E2 4 / P1 3 / VS-08 3 / VS-09 3 / VS-10 4 / VS-11 2）= **49 passed**；
- 新增 `crates/xy-reader-host/tests/j_book_switch.rs` 覆盖：换源后 `book_id`/进度保留、目录替换、新章节可读与偏移续读、非法/同源目标失败回滚保护；
- 更新 `b_find_and_add_book.rs` 搜索夹具断言（原《苍穹剑录》+ 备用源 2 条结果）；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 5. 边界与后续

- 当前只提供阅读页换源入口；详情页换源与书架长按换源留待 VS-12 书架管理或后续补全；
- 候选排序暂按发现端口返回顺序，章节相似度匹配仅做标题精确匹配后回退索引；
- 下一步 VS-12 书架管理 → VS-13 本地导入与添加 URL（含 TXT 目录规则应用）→ VS-14 首页补全。

## 补充注记（2026-12-28）

- P5-C 换源（GAP-035/036/037/039）：`execute_with_options` 落 bit0/1/5/7 选项，关闭进度位落新目录首章偏移 0；真实逐条校验后台任务+代次/防重；校验作者/加载详情/加载目录真实投影；换源成功清旧章节缓存并写日志；选项面板仅 4 项可用、其余禁用（`XY-PLAN-021 §13`）。
