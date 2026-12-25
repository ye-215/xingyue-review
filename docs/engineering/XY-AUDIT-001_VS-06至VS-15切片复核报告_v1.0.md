# XY-AUDIT-001：VS-06～VS-15 切片逐项复核报告 v1.0

> **修复状态（2026-12-24）**：第一批正确性/数据一致性问题已修复并新增测试，见 [`XY-IMPL-017`](XY-IMPL-017_XY-AUDIT-001第一批修复记录_v1.0.md)；第二批切片计划与文档同步见 [`XY-IMPL-018`](XY-IMPL-018_切片计划与文档同步记录_v1.0.md) 与 [`XY-PLAN-006`](../plan/XY-PLAN-006_剩余切片计划_VS-16起_v1.0.md)。第三批规范与体验整改、以及 VS-16+ 功能切片仍待执行。


> 复核基线：`XY-ARCH-005` v1.1、`XY-DESIGN-004` v1.1、`XY-SPEC-006` v1.0、`XY-SPEC-007` v2.0、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0，以及 `XY-IMPL-007`～`XY-IMPL-016`。
> 复核范围：`crates/xy-reader-core|data|platform|feature|host`、`apps/reader-slice` 中 VS-06～VS-15 的实现、测试与文档。**本轮只审计，不修改代码。**
> 级别：**高** = 功能/数据正确性或硬边界问题；**中** = 明确的规范违背或边界条件缺陷；**低** = 可维护性/一致性问题。

## 1. 总体结论

1. **主链路基本落地**：VS-06～VS-15 的数据库迁移、Core 用例、Data/Platform 实现、Feature、Host 组装、UI 入口与自动化测试均已形成闭环；全量测试 **61 项通过**（Core 10 + Platform 6 + Host 45），schema 版本为 9，备份/恢复与迁移未发现回退或版本错误。
2. **“P1 切片全部完成”的结论不成立**：按 `XY-DESIGN-004` / `XY-ARCH-005`，至少还有 **发现页（P0，无对应切片）**、书架分组管理/多选/拖拽/书籍信息、缓存“查看”、应用外观基础设置、词典查词应用、今日阅读目标（两文档 P1/P2 冲突）未落地或无排期记录。
3. **架构与代码规范存在成片欠账**：`main.rs` 2289 行 / 89 个回调、`app.slint` 1849 行仍在持续膨胀；**43 个文件未通过 `cargo fmt --check`**；仓库中有 **70 处 `let _ =`**，其中多处吞掉业务写入失败；仍有 VS-01/VS-05 时代标题与占位文案。
4. **存在 3 个需要优先修复的正确性问题**：换源进度保存不在事务内且忽略错误；本地 TXT 导入跨仓储非原子且重导后进度不重定位；窗口直接关闭不会结束阅读会话/保存最终进度。
5. **文档同步欠账**：新增的端口、用例、`local_book_files`、诊断导出未回写到 `XY-SPEC-003` / `XY-SPEC-007` / `XY-ARCH-005` 的契约表；切片清单不在任何设计文档中，只有实现记录与索引。

## 2. 复核动作与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host` | 全绿，61 项（10 / 6 / 45） |
| `cargo fmt --all -- --check` | 失败，43 个文件存在格式差异 |
| `cargo clippy`（reader 五 crate，lib 目标） | 仅 1 条 platform 警告（needless borrow），其余通过 |
| 端口/分层依赖检索 | Core 不依赖 infra；Feature 不直接依赖 SQLite；UI 仍直接依赖 `xy-reader-platform::LayoutOptions` / `xy-text` 并在 `main.rs` 组装排版参数（边界瑕疵） |
| 文档对照 | 逐切片对照 `XY-IMPL-007`～`016` 的“范围/不变量/验证”与代码实现 |

---

## 3. 逐切片复核

### VS-06「E2 基础维护」——有条件通过

**符合**：缓存清理只清 `kind = chapter` 元数据与文件；版本化 manifest 备份、二次确认恢复、版本不兼容拒绝、坏备份回滚、恢复后重建统计与清缓存、迁移/备份数据集与 SPEC-007 对齐；测试覆盖空库→最新、版本不符、往返幂等。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 06-1 | 高 | `ContentCacheRepository` / 维护页 | `XY-DESIGN-004` §4.2 要求 P1「缓存管理：查看与清理」，当前只有“清理”，没有缓存条目/容量/占用查看；`XY-SPEC-007` §6 的 `CacheRepository`（缓存范围统计/清理）未实现。切片范围被静默收窄且未在任何文档登记为待办。 |
| 06-2 | 中 | `feature/settings/maintenance.rs` `confirm_restore` | 恢复成功后 `let _ = self.clear_cache.execute()` 吞掉清缓存失败；若清理失败，旧缓存可能归属到新数据，界面仍提示“已恢复”。应在 `MaintenanceState` 给出降级提示或返回错误。 |
| 06-3 | 中 | `platform/backup/file_backup_archive.rs` `latest` | 最新备份按文件名**字典序**取最大；`backup-{ms}` 未补零，跨位数时间戳（如 12 位与 13 位）会选错旧备份；且最新文件损坏时不会回退到上一个可用备份。 |
| 06-4 | 中 | `data/reader/repository/backup_repository.rs` 恢复逻辑 | 备份 JSON 行对象的 **列名直接拼进 SQL**，未按表白名单校验/引用标识符；被篡改的备份文件可造成 SQL 结构注入（表名虽白名单，列名未校验）。 |
| 06-5 | 中 | `host/lib.rs` `app_version()` | 返回 `xy-reader-host` 的 crate 版本 `0.0.1`，而应用 `apps/reader-slice` 版本为 `0.1.0`；备份 manifest 与诊断报告的“应用版本”都不是实际应用版本。 |
| 06-6 | 低 | `feature/settings/maintenance.rs` `open_entry` | 仍返回“书签数据与页面将在后续 P1 切片落地”“规则管理页将在 P1 设计后落地”等过期文案；`e_basic_maintenance.rs` 还在断言这些过期提示，与 VS-08/09 已落地状态矛盾。 |

### VS-07「P1 统计与首页续读」——有条件通过

**符合**：`reading_sessions` / `reading_book_totals` / `reading_daily_stats` 字段与索引同 SPEC-007；会话写入与汇总重建同事务；备份只含会话明细、恢复后重建汇总；首页概览/最近阅读/记录与删书保留历史有测试。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 07-1 | 高 | `apps/reader-slice/src/main.rs` / `feature/reader/feature.rs` | 桌面端没有任何窗口关闭/退出钩子调用 `on_app_background`（该函数全仓无调用）；用户直接关窗时当前阅读会话不落库、当页之后的最后进度也不保存，统计与续读都会丢最后一段。 |
| 07-2 | 中 | `feature/reader/feature.rs` `begin_session`、`switch_book_source.rs` | `book_key` 的 `format!("{}::{}", source_key, book_url)` 在 ReaderFeature 与 Core 用例两处各自拼接，规则变更时易漂移；应下沉为单一模型方法/常量函数。 |
| 07-3 | 低 | `core/reader/usecases/load_reading_home.rs` | 先对 `reading_book_totals` 取 `recent_limit` 再过滤已删除/不存在的书；当最近阅读前几条含已删书时，首页“最近阅读”数量会少于上限。 |

### VS-08「书签」——基本通过

**符合**：`bookmarks` 表/索引/外键与 SPEC-006 一致；同锚点切换幂等、列表排序、跳转、删除、清缓存保留、删书级联、备份往返均有测试；`book_marks` 暂不启用已在记录中声明。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 08-1 | 中 | `main.rs` `on_remove_bookmark` | `let _ = bookmarks_mut().remove(&bookmark_id)` 后立刻 `load_all()`；删除失败时 Feature 写入的 `last_error` 会被随后的成功加载清空，用户看到的是“无变化、无错误”的静默失败。 |
| 08-2 | 中 | `main.rs` `on_open_bookmark` | `let _ = reader_mut().open_at(...)` 忽略打开/跳转失败，随后照常 `begin_session` 并刷新阅读页；无法区分“成功定位”和“跳转失败”。 |
| 08-3 | 低 | 书签定位语义 | 换源或修改 TXT 重新导入后 `chapters` 全量替换，书签的 `chapter_id` 被置空、`chapter_index` 保留旧值；`open_at` 只能按旧序号回退，可能跳到错误章节。进度在 VS-11 有重定位，书签没有对等处理。 |

### VS-09「规则管理」——有条件通过

**符合**：三张规则表字段/索引与 SPEC-006 一致；CRUD、排序、启停、备份恢复、清缓存保留、非法输入拒绝均有测试；`dict_rules.name` UNIQUE 存在；更新不存在的规则会报错而非静默插入。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 09-1 | 中 | `data/source/repository/rule_repository.rs` | 正则/包含范围/排除范围可编译性校验放在 **Data 仓储**而非 Core `SaveRule`；端口契约本身不保证校验，换一个仓储实现即可绕过，违反“业务规则校验归 Core/用例”的分层约束。 |
| 09-2 | 中 | `platform/database/stores/rule_store.rs` `save_dict_rule` | 仅在 INSERT 分支把 `UNIQUE` 约束错误映射为“词典规则名称已存在”；**编辑**为重复名称走 `db_err`，返回英文原始 `Storage` 错误。实现记录所称“重复保存返回明确错误”只对新增成立。 |
| 09-3 | 低 | `feature/rule/feature.rs` | `begin_create` / `begin_edit` / `cancel_edit` 不清空 `last_error`；上一次保存失败的旧错误会带进新的编辑态，直到一次成功 `reload` 才消失。 |

### VS-10「替换净化应用」——有条件通过

**符合**：仅启用规则生效，按 `sort_order` 顺序；字面量/正则（`$1`）/删除、标题与正文范围、包含/排除范围、坏正则运行期跳过、缓存始终原文、过滤后偏移 clamp 均与记录一致；测试覆盖顺序、范围、停用与坏正则。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 10-1 | 中 | `data/reader/replace_filter.rs` | `filter_chapter` 中 `let Ok(rules) = ... else { return unfiltered }`：读取规则表失败时**静默返回未净化正文**，无日志、无状态提示。符合“不阻断阅读”的容错目标，但违反 ENG-001 §7.3“禁止吞异常”；至少应保留可观测信号或在状态中标记“规则未生效”。 |
| 10-2 | 中 | `data/reader/replace_filter.rs` | 字面量分支对空 `pattern` 无运行期保护（保存校验只拦新写入；历史/外部数据可绕过）。`str::replace("", repl)` 会在每个字符间插入替换串，导致正文膨胀。应跳过空模式。 |
| 10-3 | 低 | `data/reader/replace_filter.rs` | 每次加载章节都重新 `Regex::new` 全部启用规则；长章节 + 多规则场景有可测开销，建议按规则 `updated_at/id` 做进程内缓存。`timeout_ms` 未参与执行已在记录声明。 |

### VS-11「换源」——**不通过（需修复）**

**符合**：候选搜索排除当前源与同 URL；书籍元数据 + 目录替换在单事务；同源/空目录/不存在目标拒绝并保持旧数据；`book_id`、书架关系、`read_progress` 行保留并按标题优先/索引回退重定位；阅读页入口与夹具备用源已接通；测试覆盖成功换源与非法目标回滚。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 11-1 | 高 | `core/library/usecases/switch_book_source.rs:115` | 进度重定位在换源事务**之外**执行且 `let _ = self.progress.save_progress(&progress)` 吞掉失败。此时旧章节已删除、`read_progress.chapter_id` 已被外键置 NULL；若保存失败，进度只剩旧 `chapter_index/chapter_url`，可能指向错误章节，与记录“保留进度并重定位锚点”的承诺不一致。应把进度更新并入同一事务或明确返回可重试错误。 |
| 11-2 | 中 | `platform/database/stores/book_store.rs:132`（及 `chapter_store.rs:34`） | `replace_book_with_chapters` 用 `unix_now_ms()` 生成章节时间戳，绕过 Host 注入的 `now_ms`/Clock；同一用例内书籍用传入时间、章节用系统时间，既不确定也违背依赖注入约束。 |
| 11-3 | 中 | `apps/reader-slice/src/main.rs` `on_select_switch_candidate` | 换源成功分支 `let _ = reader_mut().open(&switched.book_id)` 忽略重新打开失败，仍执行 `begin_session(now)` 并进入刷新后的阅读页，可能显示错误态或旧正文；失败分支先 `finish_session` 再 `begin_session(now)` 会重置会话起点（旧段已入库，但切源失败会人为切段）。 |
| 11-4 | 低 | 换源与书签 | 换源把旧书签 `chapter_id` 置空但只保留旧 `chapter_index`，书签跳转不按标题重定位；与进度处理不一致。 |

### VS-12「书架管理」——部分通过

**符合**：置顶/取消置顶、两步确认删除、`manual_order` 模型与排序、删书级联清理、空 ID/不存在校验均有实现与测试；无 schema 变更符合基线已有字段；取消置顶不改 `updated_at` 的实现与记录一致。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 12-1 | 高 | 书架 P1 范围 | `XY-DESIGN-004` §1.2 与 `XY-ARCH-005` §8.1 中书架 P1 的**分组管理（新建/改名/排序/删除）**、**编辑态多选/移动分组/批量删除**、**拖拽排序**、**书籍信息**、**书架入口换源**均未实现；`BookGroupRepository` 只有列表/加载，没有 SPEC-007 §6 要求的“分组 CRUD、书籍与分组归属”写用例。记录以“留待后续”跳过，但后续无新切片，索引 v4.5 又宣称 P1 完成，属于范围遗漏 + 状态自相矛盾。 |
| 12-2 | 低 | `core/library/usecases/set_book_pinned.rs` | 置顶值取 `max(now_ms, 原值+1)`；若两次置顶发生在同一毫秒，两本书 `manual_order` 相同，先后顺序退化为 `updated_at/name` 排序，记录“保证后置顶的排在前”仅在时间戳严格递增时成立。 |
| 12-3 | 低 | `platform/.../book_store.rs` `set_book_manual_order` | 端口带 `now_ms`，Platform 实现以 `_now_ms` 接收后完全不用（接口噪声）；测试未断言“取消置顶后 `updated_at` 不变”这条记录声明。 |

### VS-13「本地导入与添加 URL」——有条件通过

**符合**：迁移 `0009` 与 SPEC-006 `local_book_files` 一致并纳入备份；编码识别复用 `xy-local`；`split_inclusive('\n')` 保证字节偏移含换行、`parse` 区间与 `fetch_text` 切片一致；启用 TXT 规则→内置规则→全文单章的回退顺序正确；删书级联文件映射但保留原文件；URL 解析走 `BookDiscoveryPort` 且幂等；5 项测试覆盖充分。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 13-1 | 高 | `core/library/usecases/import_local_txt_book.rs` | `replace_book_with_chapters` 与 `files.save_local_file` 是两次独立写库、无统一事务；第二步失败会留下“有书有目录、无文件映射”的半成品书（阅读必失败），违反 SPEC-007“一个命令一个原子业务操作”。 |
| 13-2 | 中 | `core/library/usecases/import_local_txt_book.rs` | 同路径重导会整体替换章节（新章节 ID），但**不重定位** `read_progress` 与 `bookmarks`：`chapter_id` 被置空，旧 `chapter_index/offset` 直接沿用到新目录；文件内容变化导致分章变化时会跳错章节。VS-11 已做重定位，这里没有对等处理。 |
| 13-3 | 低 | `platform/local/txt.rs` `LocalTxtFileSource` | 每次取任一章节都整文件读取 + 重新探测编码 + 整本解码，大文件/频繁翻页开销明显（记录已声明）；另只按 `\n` 分行，纯 `\r` 旧文本会整本单章。 |
| 13-4 | 低 | `core/library/usecases/import_local_txt_book.rs` | Core 直接使用 `std::path::Path` 校验扩展名并解析文件名；路径语义属平台关注点，建议由端口返回文件名或由 Core 只按字符串后缀校验。 |
| 13-5 | 低 | `data/search/discovery_fixture.rs:69` | 留有 `let _ = &mut first;` 无意义语句（死代码）。添加 URL 当前仅支持 `fixture://` 夹具地址，记录已如实声明，但 UI 未在入口处提示“仅示例源地址”。 |
| 13-6 | 低 | 重复导入判定 | 以原始路径字符串拼 `book_url` 去重，未做规范化（`./`、相对路径、斜杠差异）时同一文件可能生成两本书。 |

### VS-14「首页补全」——有条件通过

**符合**：推荐来自 `SearchBooks`、支持刷新与推荐源循环；`LoadBookDetailForBook` 从 `books + chapters` 组装详情；推荐进入详情可加书架/开始阅读，最近阅读详情不依赖搜索网络；详情返回按来源回首页/搜索；无 schema 变更；3 项测试覆盖源循环、刷新统计、推荐加书架。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 14-1 | 中 | `feature/home/feature.rs` `refresh` | 搜索失败时清空 `all_recommendations`、`sources`、`active_source`、`recommendations`，且不重置 `loaded`；已加载页面遇到瞬时失败会从“有推荐”变成“空白”，与 SPEC-007 §8.3“刷新失败保旧”的通用原则相悖（同期阅读统计部分则保旧）。 |
| 14-2 | 中 | 首页 P1 文档冲突 | `XY-DESIGN-004` §5.2 将“今日阅读目标设置/进度”标为 **P1**，`XY-ARCH-005` §8.2 将“阅读目标”列为 **P2**；VS-14 直接按 P2 跳过且未在文档中裁决冲突，导致“P1 是否完成”口径不可判。 |
| 14-3 | 低 | `feature/home/feature.rs` | 推荐源筛选用 `source_name`（显示名）匹配，而非稳定 `source_key`；两个同名源会合并筛选，源改名后当前选中项会重置。另 `refresh()` 中 `recommendations.clone()` 无必要。 |
| 14-4 | 低 | `main.rs` `on_read_detail_book` / `on_open_home_book` | 忽略 `reader_mut().open(&book_id)` 的返回状态，打开失败仍 `begin_session` 并 `refresh_after_action` 强制进入阅读页。 |

### VS-15「导出与诊断」——有条件通过

**符合**：`DiagnosticsPort` 只暴露快照与写报告，不含仓储/存储细节；报告含应用版本、schema 版本、11 张业务表计数与最近备份摘要，不含正文/规则；写入独立 `cache/diagnostics`，不触碰权威表；无 schema 变更；空库与有数据 + 备份 2 项测试均验证内容与隐私不含章节正文。

| 编号 | 级别 | 位置 | 问题 |
|---|---|---|---|
| 15-1 | 中 | `XY-ARCH-005` / `XY-DESIGN-004` | 设计文档未同步：`DESIGN-004` 将“日志（调试诊断）”列为 **P2**，且 P1 列表无“诊断导出”；`ARCH-005` 端口表无 `DiagnosticsPort`，`SPEC-003` 接口契约也未更新。VS-15 仅在实现记录和索引中存在，属于未经设计基线登记的新增 P1 能力；索引却写“P1 切片全部完成”。 |
| 15-2 | 中 | `host/lib.rs` `app_version()`（同 06-5） | 诊断报告“应用版本: 0.0.1”取自 host crate，而非阅读应用 `0.1.0`。 |
| 15-3 | 低 | `platform/diagnostics.rs` | 同毫秒重复导出会覆盖同名报告；历史报告无数量上限/清理策略；`DiagnosticService` 放在 Platform 根级单文件，与 `XY-ARCH-007`“按技术能力建目录（backup/ local/）”的组织习惯略不一致。 |
| 15-4 | 低 | `tests/n_export_diagnostics.rs` | 未覆盖写文件失败（目录不可写）与文件名非法分支；核心逻辑可接受但边界未被测试锁定。 |

---

## 4. 横向共性问题（跨切片）

### 4.1 架构与规范

| 编号 | 级别 | 问题 | 依据 |
|---|---|---|---|
| X-1 | 高 | **UI 万能文件持续膨胀**：`apps/reader-slice/src/main.rs` 2289 行、含 89 个 `window.on_*` 回调；`app.slint` 1849 行、89 个 callback，所有页面/表单/导航布尔仍在单文件；`bindings/*.rs` 只是快照映射，未承接回调。 | `XY-ARCH-007` §4.3 明确把二者列为禁止继续扩大的万能文件；§2.6 要求 `main.rs` 只做入口/装配，页面回调归 `bindings/<page>.rs`，每页一个 Slint 文件。 |
| X-2 | 中 | **格式化未执行**：`cargo fmt --all -- --check` 失败，43 个文件存在差异（覆盖 Core/Data/Platform/Feature/Host/测试）。 | `XY-ENG-001` §7.6 要求提交前格式化；`XY-ARCH-007` §4.4 提交前检查。 |
| X-3 | 中 | **错误吞没普遍**：全仓 70 处 `let _ =`；核心业务路径至少 5 处（换源进度、恢复后清缓存、书签删除、书签跳转、换源后重新打开）会导致真实失败不可见或状态不一致。 | `XY-ENG-001` §7.3“禁止空 catch / 吞异常”；“状态必须真实”。 |
| X-4 | 中 | **Feature 超行数阈值**：`feature/reader/feature.rs` 541 行，阅读状态机、会话、偏移/翻页、进度保存集中在单文件；`subscription/feature.rs` 283 行接近上限。 | `XY-ARCH-007` §2.3：单文件建议 ≤300、超过即拆；§4.3。 |
| X-5 | 低 | **过期文案/注释/测试**：窗口标题与书架页副标题仍是“星阅 · VS-05 订阅阅读”；`main.rs` 文件头仍是“VS-01 最小 UI 入口”；`MaintenanceFeature::open_entry` 与 `e_basic_maintenance.rs` 保留已过期的“后续 P1 落地”断言。 | `XY-ARCH-007` §4.4“文件头与文案不得停留在旧切片”；ENG-001 无死代码/过期说明。 |
| X-6 | 低 | **死代码残片**：`discovery_fixture.rs:69 let _ = &mut first;`、`main.rs` `let _ = state_snapshot;`、`let _ = keys;`、`let _ = &window;`、`backup_repository.rs let _ = rows;`。 | ENG-001 无无意义语句/死代码。 |
| X-7 | 低 | **UI 跨层依赖**：`reader-slice` 直接依赖 `xy-reader-platform` 与 `xy-text`，在 `main.rs` 用 `ReaderSettings` 自建 `LayoutOptions`；排版参数应由 Host/Feature 提供。 | `XY-ARCH-005` §6“UI 只依赖 Feature 状态与命令”；ARCH-007 §2.6。 |
| X-8 | 低 | **Core 文件粒度与注释**：`source/rule.rs` 把三类规则聚合与输入塞进一个文件；多个端口（`BookRepository`、`BookmarkRepository`、`RuleRepository`、`BookDiscoveryPort` 等）trait 无 doc comment。 | ENG-001 §4 一文件一主模型、§7.4 公共契约写 doc comment。 |
| X-9 | 低 | **测试辅助越界**：`host.store()` 以 `test-support` feature 暴露，Host 测试大量用其直接播种/篡改数据（如 `j_book_switch.rs` 手动改 `book.source_key/book_url`）；虽不进入生产构建，但测试绕过了用例层，无法验证“通过正式入口获得可换源状态”。 | ARCH-007 §2.5/§2.6 边界；测试应走公开契约。 |

### 4.2 业务正确性与数据一致性

| 编号 | 级别 | 问题 |
|---|---|---|
| D-1 | 高 | **非原子用例**：`ImportLocalTxtBook`（书+目录 / 文件映射）、`SwitchBookSource`（书源目录事务 / 进度）、`AddBookToShelf`（书籍 / 目录 / 分组）均为多次仓储调用；中间失败可留下不一致数据。SPEC-007 §6 要求“一个命令对应一个原子业务操作”。 |
| D-2 | 中 | **时间源不统一**：Platform 的 `book_store.rs:132`、`chapter_store.rs:34`、`connection.rs:66` 直接取系统时间；其余写入走 Host 注入的 `now_ms`。导致同一操作时间来源混杂、测试只能断言业务时间不能断言持久化时间。 |
| D-3 | 中 | **备份恢复信任输入**：备份 JSON 的行列名未做表白名单校验（见 06-4）；`latest_backup` 只看单一最新文件，损坏即不可恢复（无回退/完整性校验）。 |
| D-4 | 中 | **版本号来源错误**：应用版本取 host crate `0.0.1`（见 06-5 / 15-2）。 |
| D-5 | 低 | **同毫秒命名冲突**：备份 `backup-{now_ms}.json` 与诊断 `xingyue-diagnostic-{now_ms}.txt` 均未加序号/随机后缀，同毫秒重复导出互相覆盖。 |

### 4.3 文档同步与可追溯性

| 编号 | 级别 | 问题 |
|---|---|---|
| DOC-1 | 中 | **切片计划无文档载体**：VS-01～VS-15 的编号、范围、验收顺序仅存在于实现记录标题与索引行；设计文档没有切片清单，无法从基线文档判断“P1 应包含哪些切片、哪些已授权延后”。 |
| DOC-2 | 中 | **设计契约滞后于实现**：`XY-ARCH-005` 端口表缺 `DiagnosticsPort`、`LocalTxtParserPort`、`LocalBookFileRepository`、`LocalBookStore`、`RuleRepository`、`BookmarkRepository`、`ReadingSessionRepository`、`ChapterTextFilterPort` 等；`XY-SPEC-007` 端口表未含 `LocalTxt*`、诊断；`SPEC-007` 逻辑表/迁移表未含 `local_book_files`（仅补在 SPEC-006）；`SPEC-003` 未同步新增端口/用例。 |
| DOC-3 | 中 | **P1 结论与事实冲突**：`XY-IMPL-016` 与索引 v4.5 写“P1 切片全部完成”，但 12-1、06-1、14-2 及缺失的发现页（P0）与之矛盾；`XY-IMPL-013` 自称剩余项“归入后续 P1 增强”，实际没有后续切片承接。 |
| DOC-4 | 中 | **基线文档互相冲突**：今日阅读目标在 `XY-DESIGN-004` 为 P1、在 `XY-ARCH-005` 为 P2；未记录裁决。 |
| DOC-5 | 低 | **记录中的局部描述超出代码事实**：VS-09“重复保存返回明确错误”（更新重名不友好）、VS-12“保证后置顶在前”（同毫秒不保证）、VS-15“应用版本”（为 0.0.1）。 |

---

## 5. 切片外交付缺口（对照 `XY-DESIGN-004` / `XY-ARCH-005`）

| 项 | 文档级别 | 当前状态 | 建议 |
|---|---|---|---|
| 发现页（发现源分组、展开分类/书单、发现搜索、源置顶） | **P0** | 无对应 Feature/UI/切片；只有书源 `is_explore_enabled` 字段与“发现/搜索”按钮跳到搜索页 | 必须单独立项切片（如 VS-16），优先于任何 P2 |
| 书架分组管理 CRUD、编辑态多选、移动分组、批量删除、拖拽排序 | P1 | 仅列表与按组筛选；无写用例（12-1） | 立项 VS-17「书架分组与编辑态」 |
| 书籍信息面板、书架入口换源 | P1 | 仅在阅读页可换源；无书籍信息独立面板 | 随 VS-17 或单独切片 |
| 缓存查看（条目数/占用/按类统计） | P1 | 只有清理按钮（06-1） | 补 `CacheRepository` 与 E2 统计展示 |
| 应用外观基础设置、封面/书架设置 | P1 | 无实现（仅有阅读器主题/字体设置） | 立项或明确改判为 P2 并同步 DESIGN-004 |
| 词典查词应用 | P1 | 仅维护规则，无查词入口（VS-10 记录已声明延后） | 明确“选词入口”方案后再做，避免“规则管理=规则应用”误判 |
| 今日阅读目标 | 文档冲突 | 未实现 | 先裁定 P1/P2，再决定是否立项 |
| 书架导出/导入/WebDAV、日志中心 | P2 | 未做（符合 P2 边界） | 不在本轮范围 |

---

## 6. 建议修复顺序

**第一批（正确性 / 数据一致性，高）**
1. 11-1：换源进度更新并入事务或返回可重试错误，禁止 `let _ =`。
2. 13-1：本地导入统一事务（书 + 目录 + 文件映射）；13-2：重导时重定位/清理进度与书签或显式提示。
3. 07-1：桌面窗口关闭钩子调用 `on_app_background`（保存进度 + 结束会话）。
4. 06-5 / 15-2：`app_version()` 取应用包版本（或 Host 注入应用版本）。
5. 06-3 / 06-4：备份按 manifest 时间戳而非文件名字典序选最新；恢复列名按 `PRAGMA table_info` 白名单校验；最新备份损坏时回退并给出错误。

**第二批（范围与文档口径，中）**
6. 新增切片计划文档（VS-16+），承接：发现页（P0）、书架分组/多选/书籍信息、缓存查看、应用外观、词典查词；裁定今日阅读目标级别。
7. 同步 `XY-ARCH-005` 端口表、`XY-SPEC-007` 端口/迁移表、`XY-SPEC-003` 契约；把 `local_book_files`、诊断、本地解析端口补入设计基线。
8. 修正 `XY-IMPL-016` 与索引的“P1 完成”表述为“既定 15 个 P1 切片完成，P1 范围仍有余项待立项”。

**第三批（规范与体验，中/低）**
9. 执行 `cargo fmt --all`；清零 `let _ =`（允许处需注释理由）；修复 10-1 可观测性、10-2 空 pattern、09-1 校验上移 Core、09-2 更新重名错误、14-1 刷新失败保旧、06-2 清缓存失败提示、07-3 最近阅读先过滤后截断、12-2 同毫秒置顶排序。
10. 拆分 `main.rs`（per-page 回调迁入 `bindings/`）、拆分 `app.slint` 页面文件、拆分 `reader/feature.rs`；清理过期标题/注释/测试断言与死代码；UI 去掉对 Platform/`xy-text` 的直接依赖。
11. 补齐失败注入测试（备份窗口/非法列名、导入写失败、换源进度失败、关窗会话、首页刷新失败）。

## 7. 复核说明

- 本报告只记录检查结果，**未改动任何实现代码与测试**；修复项需按切片立项并重新走“实现 → 测试 → 记入文档”的闭环。
- 未覆盖：真机/视觉验收、真实网络书源引擎、性能基准（仅有代码级性能观察）。

---

## 8. 修复状态注记（2026-12-24 第三批）

- 已执行全仓格式化（根 workspace 与 `apps/reader-slice` 两个 `cargo fmt --check` 通过），新基线 `let _ =` 清零（0 处）。
- 已关闭：06-2（恢复后清缓存失败降级提示与测试）、08-1（书签删除失败保留错误）、08-2（书签跳转失败不关闭书签页/不误开会话）、11-3（换源失败不重置阅读会话）；打开书籍/详情/首页统一走 `open_reading`，保存进度/结束会话/订阅刷新/维护导出不再静默吞错。
- 仍待 R-2 大拆分（`main.rs`、`app.slint`、`reader/feature.rs`）与 R-3 失败注入补齐；VS-16 起功能切片见 `XY-PLAN-006`。
- 证据：见 `XY-IMPL-019`（66 项测试通过、UI 构建零告警）。
