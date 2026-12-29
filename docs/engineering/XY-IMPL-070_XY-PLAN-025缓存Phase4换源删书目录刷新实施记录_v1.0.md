# XY-IMPL-070：XY-PLAN-025 Phase 4 换源、删书、目录刷新与书架身份实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-070 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1` §5/§6/§10 Phase 4、`XY-ADR-0019`、`XY-SPEC-003 §2.5`、`XY-DESIGN-006 §4.2` |
| 状态 | Phase 4 共享层语义与集成测试已实施并通过 Linux 离线测试；Windows/Android 真机与 UI 批量缓存验收未实施；Phase 5–7 未开始 |

## 改动

- **缓存端口（`xy-reader-model`）**：`CacheRepository` 增加带默认实现的 `chapter_cached_by_index(book_id, chapter_index)`（按同书逻辑章节序号查询 v3 缓存，含同书旧源回退）与 `clear_book_source_stale(book_id, source_key, keep_chapter_indices)`（只清理指定书源中不在保留序号内的 v3 章节缓存）。
- **存储层（`xy-reader-store`）**：新增 `cache/cache_scope.rs` 实现上述两项能力：只处理 `chapter:v3:<source_key>:<book_id>:<index>`；目录刷新清理时同书其他 `source_key` 的旧源缓存、其他书籍、`image` 缓存与旧版非 v3 键均不受影响；删除 Blob 后再删索引行；新增 2 项单测覆盖边界与隔离。
- **换源语义（`xy-reader-app`）**：
  - `SwitchBookSource` 默认**保留**正文缓存，不再在换源成功后无条件 `clear_book`；仅当选项勾选 `SWITCH_OPTION_DELETE_CACHE`（bit 128）时清理当前书全部正文缓存。
  - `DEFAULT_SWITCH_OPTIONS` 调整为 `1 | 2 | 32`（进度/分组排序/作者），默认不包含删除缓存；显式选项掩码仍优先。
  - 换源后新源章节优先查当前 `source_key + chapter_index`，未命中时按 Phase 2 已实现的同 `book_id` 逻辑章节键只读回退旧源缓存，并通过 `ChapterContent.cache_source_key` 标明旧源；`ChapterCacheExists` 增加 `ChapterRepository`，直接 `chapter_id` 未命中时按当前章节的逻辑序号查询，换源后新 `chapter_id` 也能正确反映旧源缓存存在。
- **手动刷新当前章**：`LoadChapter` 增加 `execute_with_anchor_force(..., force_refresh)` 内部路径，`ReaderChapterTask` 增加 `force_refresh` 标记；`begin_retry_current`/`retry_current`（阅读页“刷新当前章”入口）改为强制绕过读取缓存并覆盖当前源 v3 缓存，失败保留旧缓存；普通打开/跳转继续走缓存读取。
- **目录刷新**：`UpdateCatalog` 注入 `CacheRepository`；替换目录前读取旧目录，只将「新目录中同逻辑序号且标题、URL、卷标识均未变化」的章节计入保留集合；写入新目录后调用 `clear_book_source_stale(book.id, book.source_key, keep_indices)` 清理当前书源失效/越界/变更章节缓存，不触碰其他书源保留缓存。`UpdateCatalog::new` 参数在组合根同步更新。
- **删书与批量删书**：保持先 `clear_book` 再删书的顺序，删除该书全部 v3 正文缓存行与 Blob；失败返回错误且不继续删书，其他 `cache_entries` 与 `image` 缓存元数据不触碰；既有 `DeleteShelfBook`/`BatchDeleteBooks` 调用链不变。
- **测试**：
  - `xy-reader-store::cache::cache_scope_tests`（2 项）：按逻辑序号查询同书任意来源缓存；当前源 stale 清理只移除越界/变更/非数字逻辑键条目并保留其他源、其他书、旧键与图片缓存。
  - `crates/xy-reader-app/tests/x_cache_phase4.rs`（5 项）：换源默认保留并旧源回退标注来源、手动刷新覆盖新源缓存；显式删除缓存选项清理 v3 行与文件；目录刷新只清当前源 stale 缓存且保留其他源；删书清 v3 缓存保留图片缓存元数据；同书名不同书源在书架共存。
  - 更新 `j_book_switch` 既有“换源加载新源正文”用例为显式勾选删除缓存选项，与新的默认保留口径对齐。
- **文档**：新增本记录与 `docs/test/evidence/plan025/phase4_verification.md`；更新 `XY-PLAN-025` 状态/变更记录、`XY-SPEC-003 §2.5`、总索引 v5.66。

## 验证（真实执行）

- `cargo fmt --all -- --check`：通过。
- `python3 tools/engine_gate.py`：errors=0 warnings=0（members=15、target_crates=11/11、shells=2）。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint）。
- `cargo test --workspace --offline`：全部通过；`--list` 共 509 项可执行测试（Phase 3 为 502 项）。
- `cargo check -p xy-doctor --offline`：通过。
- `(cd apps/reader-desktop && cargo check --offline)`：通过（仅既有未使用/dead_code 警告）。

## 未完成/边界

- 未做 Windows/Android 真机验收；桌面 UI 仍沿用既有“刷新当前章”入口，未新增 Phase 6 所需的缓存批次/范围/暂停 UI 与投影。
- 目录刷新在目录替换成功后执行缓存 stale 清理；若存储/Blob 清理失败会返回错误且目录已更新，后续由对账/重试清理残留，不伪造成功。
- 未做真实外网/大规模缓存目录刷新压测；换源 back 回退和同书名多源书架行为仅通过离线夹具与 SQLite 内存库验证。
- Phase 5 几何/位图内存预算、Phase 6 UI 与原型同步、Phase 7 双端验收未开始。
