# XY-IMPL-068：XY-PLAN-025 Phase 2 单层正文缓存与一致性实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-068 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1`、`XY-ADR-0019`、`XY-ARCH-010/011`、`XY-SPEC-003 §2.5` |
| 状态 | Phase 2 已实施并通过 Linux 离线测试；Windows 真机/性能基线/Android 未验证；Phase 3–7 未开始 |

## 改动

- **模型/端口**：`ChapterContent` 增加 `cache_source_key: Option<String>`（`serde(default)`）记录写入正文的来源；`ChapterContentPort` 增加带默认实现的 `load_content_force`（强制刷新接口）；`ChapterContent.cache_source_key` 在 `LoadChapter` 中原样传递，不再丢弃。
- **缓存键与单层服务**：新增 `reader::chapter_cache`（`chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`，首版逻辑键为 `chapter_index`）与 `ChapterContentService`：生产唯一持久化写 `chapters/`，读取校验 `byte_size` + FNV-1a 64 位 `content_hash`，损坏视为未命中并回源覆盖；支持同 `book_id` + 逻辑章节键的旧 `source_key` 只读回退并标记来源，禁止跨书/错章；强制刷新绕过读取、成功覆盖当前源键、失败保留旧正文。
- **一致性/配额/清理**：写入顺序为临时文件原子替换 → upsert 元数据 → 清理旧路径，元数据失败仅回滚未被旧行共用的新 Blob；`FileBlobStore` 覆盖已存在目标时先备份旧文件、成功后删除备份、失败恢复旧文件；实现默认 512 MiB 配额、80% 水位 LRU 淘汰并保护当前书/当前章；`enforce_quota` 使用 `cache.settings`；旧 `chapter:<book_id>:<chapter_id>` / `source_content:*` 行与 Blob 幂等清理；`reconcile` 清理临时/孤儿/无文件行；桌面启动后台线程执行 `maintain_background`（不阻塞 UI）。
- **源缓存与发现缓存**：桌面 `HostSourceCache` 改为 `MemorySourceCache`（16 MiB/64 条、空白不写入），不再写 `source_raw/` 或正文 `content_cache_entries`；`CacheStore::touch_cache_entry`/`list_cache_entries_by_book` 与 `BlobStore::list_paths` 提供默认实现；`ExploreCacheStore` 实现过期 KV 条件清理（`expires_at > 0 AND expires_at <= now`），并在发现读仓储机会式触发，失败不阻断读取、不触碰正文缓存。
- **装配/测试**：桌面与 `xy-reader-app` 测试装配注入 `AppSettings` 到正文服务；拆分 `chapter_content` 维护方法/缓存辅助与发现仓储测试文件以满足 `engine_gate` 行数门禁；更新构造 `ChapterContent` 的既有测试与新增 Phase 2 单元测试。
- **文档**：新增本记录与 `docs/test/evidence/plan025/phase2_verification.md`；更新 `XY-PLAN-025` 状态/修订记录、`XY-SPEC-003 §2.5` 接口实现说明、总索引 v5.64。

## 验证（真实执行）

- `python3 tools/engine_gate.py`：errors=0 warnings=0（members=15、target_crates=11/11、shells=2）。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint 文件）。
- `cargo fmt --all -- --check`：通过。
- `cargo test --workspace --offline`：全部通过；`--list` 共 493 项（较 Phase 1 的 485 项新增覆盖）。
- `cargo check -p xy-doctor --offline` 与 `(cd apps/reader-desktop && cargo check --offline)`：通过（仅有既有未使用/dead_code 警告）。
- 详细测试与新增用例见 `docs/test/evidence/plan025/phase2_verification.md`。

## 未完成/待复核

- 未在 Windows 真机验证启动后台对账、原子替换/备份恢复、退出回收与内存表现；未执行 512 MiB 配额压力/真实站点吞吐实测；性能基线留待 Phase 5/验收环境。
- `ChapterCacheExists` 仍按 `book_id + chapter_id` 查询；换源后新 `chapter_id` 与旧源缓存条目的状态联动（以及删书/目录刷新级联清理）归 Phase 4 实施并补测试。
- Android 后台/SAF/前台服务仍归 `XY-PLAN-010` 与后续阶段，未在本轮实现。
- Phase 3 自动/手动缓存调度、Phase 4 换源/删除/目录刷新级联、Phase 5 内存预算、Phase 6 UI、Phase 7 双端验收尚未开始。
