# XY-PLAN-025：缓存体系与阅读内存优化实施方案 v1.0

> 归档说明：本文原编号为 `XY-PLAN-017 v1.0`，2026-12-29 迁移至集成仓库时因与《UI 改造后端闭环与垂直切片复核排查方案》编号冲突，重编号为 `XY-PLAN-025`；内容保持历史版本口径。

> 文档编号：XY-PLAN-025；版本：v1.0（2026-12-29）；状态：**方案稿·待用户确认（未实施）**。  
> 适用基线：`apps/reader-slice`（Win 桌面壳）+ `xy-reader-*` 共享 crate，schema v11，HEAD `8d03301`（docs 同步前；执行前以实际 HEAD 复核对齐）。  
> 前置关系：`XY-PLAN-014 M5-4`（`xy-reader-text/local/render` 迁移与 `xy-reader-store::compat` 过渡清理）当前待确认；本计划未实施前不改代码、不动 schema。  
> 合并来源：上一轮《Win 缓存现状与建议方案》+ 阅读器内存优化分析（含微信读书产品级目标参考；微信读书闭源，无公开内部实现，不能作为源码依据）。

---

## 1. 背景与事实基线

以下为 2026-12-29 对当前仓库代码的核对结果，作为后续 Phase 0 测量的基线。

### 1.1 持久化缓存

| 现状 | 代码位置 | 问题 |
|---|---|---|
| 在线章节存在**两层持久化正文缓存**：源引擎 `HostSourceCache` 写 `source_content:<book_url>:<chapter_url>`、`source_raw/<hash>.txt`，`kind=chapter`；阅读层 `ChapterContentService` 写 `chapter:<book_id>:<chapter_id>`、`chapters/<safe>.txt`，`kind=chapter` | `apps/reader-slice/src/composition/native_source/cache.rs`、`crates/xy-reader-store/src/reader/chapter_content.rs` | 同一章正文通常落盘两份；两套键/生命周期不一致，统计与清理都被合并为章节缓存 |
| `content_cache_entries` 使用 schema v11 已有列：`cache_key/kind/book_id/chapter_id/relative_path/content_hash/etag/byte_size/fetched_at/last_accessed_at/expires_at` | `crates/xy-reader-store/src/database/migrations/`、`.../database/stores/cache_store.rs` | 已有字段未被完整使用：阅读层写作 `content_hash=None`、`expires_at=None`；无配额/LRU 淘汰；读取不校验文件大小/哈希 |
| `FileBlobStore::read/write/remove` 直接操作目标文件；`write` 直接 `std::fs::write` | `crates/xy-reader-store/src/blob/file_blob_store.rs` | 非原子写，异常中断可能残留半截文件；读侧未自愈 |
| 维护页缓存概览/清理只聚合、删除 `content_cache_entries` 与对应 blob；先删文件后删行，失败停止并保留该行 | `crates/xy-reader-store/src/cache/cache_repository.rs` | 只覆盖内容缓存；不覆盖内存页图/瓦片；无配额上限 |
| 发现页缓存存 `cache_entries`，TTL 30 分钟；`ExploreCacheStore` 无过期清理调用 | `crates/xy-reader-store/src/explore/repository.rs`、`.../database/stores/explore_cache_store.rs` | 过期行长期积累、只在下一次写覆盖；按 `XY-SPEC-006` 不应混入内容缓存清理 |
| “刷新当前章”走 `begin_retry_current` → `LoadChapter::execute` → `ChapterContentPort::load_content` | `apps/reader-slice/src/bindings/reader.rs`、`crates/xy-reader-app/src/reader/usecases/load_chapter.rs` | 若章节已缓存，刷新实际命中缓存，未真正回源；刷新语义不成立 |
| 本地 TXT 章节读取每次 `std::fs::read` 整本文件并解码，再切章节区间 | `crates/xy-reader-store/src/compat/local_txt.rs`（`LocalTxtFileSource`） | 大文件每章重复读盘+解码，内存与 I/O 峰值高 |

### 1.2 阅读页内存

| 现状 | 代码位置 | 问题 |
|---|---|---|
| 分页 `PageCache` 默认 40 MiB；滚动 `StreamCache` 默认 48 MiB；均按字节 LRU | `crates/xy-render/src/lib.rs`、`crates/xy-render/src/stream.rs` | 两套缓存默认并存，固定 88 MiB 上限；没有按阅读模式互斥/章节窗口释放 |
| 一页 `PageFrame.rgba` 依次经过 `PageCache`、`RenderedPage` clone、`SharedPixelBuffer::clone_from_slice` 到 Slint `Image` | `apps/reader-slice/src/reader_render.rs`、`apps/reader-slice/src/bindings/reader.rs` | 1080×2400 一页 RGBA 约 10.4 MiB，翻页存在多份同页像素副本 |
| `PageRenderSnapshot` 同时保存分页 `scene: Arc<LayoutResult>` 与整章 `continuous: ContinuousLayout` | `crates/xy-reader-store/src/compat/parley_adapter.rs` | 同一章同时保留分页场景与连续布局两套几何产物 |
| 滚动视口每次合成分配新的 `Vec<u8>`，再提交给 Slint | `apps/reader-slice/src/reader_render.rs`（`render_scroll_viewport`） | 滚动过程反复分配整屏像素缓冲 |
| 切章/切书/清缓存没有显式释放旧章页图/瓦片 | `apps/reader-slice/src/reader_render.rs`、`bindings/maintenance.rs` | 旧章页图只靠 LRU 自然挤出；清缓存不释放内存缓存 |
| 本地封面每次书架投影调用 `slint::Image::load_from_path`；远程封面不加载，无缩略图缓存 | `apps/reader-slice/src/bindings/bookshelf.rs`（`load_cover_image`） | 全尺寸读盘/解码，卡片刷新重复开销 |

### 1.3 UI 与文档约束基线

- 现行 UI：`apps/reader-slice/ui/app.slint` **741 行**（上限 760）；阅读页缓存浮层、维护页缓存概览已存在，只消费 `CacheOverview` 投影。
- `XY-ARCH-008`：UI 壳只做声明式投影；Core/Data 管缓存策略与持久化，Shell/Binder 管显示投影和进程内渲染缓存；不得在 Kotlin/UI 侧复制业务状态机。
- `XY-SPEC-006`：schema v11 冻结；`content_cache_entries` 缓存清理**不触碰 `cache_entries` 与用户表**；备份不包含缓存。
- `XY-SPEC-007`：缓存属于派生数据，不进备份/同步；清理缓存不得影响书架、进度、书签、书源、订阅、设置。
- `XY-DESIGN-006`：现有“离线缓存”浮层与纸墨阅读页规范；补充 7 记录滚动模式 512px 瓦片与 48 MiB 瓦片缓存（本计划调整后需同步）。
- `XY-ARCH-007`：不新增 crate；新文件 ≤400 行，存量 >600 行文件只减不增（`reader_render.rs` 697 行、`xy-render/src/lib.rs` 723 行）；旧文件增长须先拆分。
- `XY-ARCH-011`：UI 主线程不得做阻塞 I/O/长任务；渲染缓存与页图生命周期属于表现层性能预算，必须有实测证据。
- `XY-PLAN-014 M5-4` 未完成前，代码路径仍是 `xy-text`/`xy-local`/`xy-render`、`xy-reader-store::compat`、`apps/reader-slice`；M5-4 后为 `xy-reader-text/local/render`、`apps/reader-desktop` 等。本计划的行为设计不变，**优先排在 M5-4 之后实施**；若先实施，须在 M5-4 迁移后复验路径与测试，且不得在 `compat` 新增将被删除的长期实现。

---

## 2. 目标、非目标与关键决策

### 2.1 目标

| 编号 | 目标 | 可验证结果 |
|---|---|---|
| G1 | 单一持久化章节正文缓存 | 在线阅读成功只写 `chapters/` 一份；`source_raw/` 不再新增 |
| G2 | 持久缓存有界、可自愈 | 默认配额 512 MiB，80% 水位触发 LRU；坏文件/缺文件按未命中自愈 |
| G3 | 刷新/清理/换源语义正确 | “刷新当前章”真正绕过读缓存并覆盖写回；失败保留旧正文；清理联动内存渲染缓存并重绘当前页 |
| G4 | 发现 KV 独立治理 | 过期 `cache_entries` 被机会式清理；不计入/不混入内容缓存清理 |
| G5 | 阅读内存有界、少副本 | 渲染缓存账面上限由 88 MiB 降至 48 MiB；页图不再产生中间 `RenderedPage` 整页克隆；切章释放旧页图/瓦片 |
| G6 | 减少本地 TXT 与封面重复读 | 本地 TXT 按索引区间读取，不再每章整本解码；本地封面按缩略图缓存 |
| G7 | 不破坏用户数据与 UI 规范 | schema v11 不变、无 `0012+`；无新增 Route/Overlay/global；`app.slint` 不增长超过 741 行 |

### 2.2 非目标

- 不改分页/断行/字体/繁简/渲染外观与阅读交互流程；
- 不新增数据库表/列/迁移，不使用 schema v12；
- 不把 `cache_entries` 并入内容缓存概览/清理/备份；
- 不实现订阅媒体下载、正文图片/漫画解码、远程封面网络抓取（仅优化现有本地封面链路）；
- 不在此计划引入跨章预排版/预渲染，不改变“当前章排版快照”的现有窗口策略（仅切章时显式回收）；
- 不新增 Android 壳或变更多平台 UI 技术栈；
- 不把微信读书的内部实现当作依据；仅吸收其产品级目标（按需、滑动窗口、少副本、离屏释放）。

### 2.3 待确认决策（默认推荐）

| 编号 | 决策点 | 推荐默认 | 备注 |
|---|---|---|---|
| D1 | 章节正文持久化层数 | **单层**：阅读层 `ChapterContentService` 唯一落盘；源引擎生产注入 `MemorySourceCache`；保留 `SourceCache` 端口与测试可注入 | 避免双写与双份统计 |
| D2 | 章节缓存有效期与容量 | **无短 TTL**；默认配额 **512 MiB**、**80%** 水位；按 `last_accessed_at` LRU；当前写入书/当前章保护；旧书可由 `book_id` 显式清理（换源勾选清理时） | 不用短 TTL 破坏离线阅读；换源按现有用户选项执行 |
| D3 | 完整性方案 | 复用现有列 `byte_size`/`content_hash`/`last_accessed_at`；哈希用稳定内容摘要（优先工作区已有实现，如 FNV-1a 64 位十六进制，统一口径），读校验失败自愈 | 不新增 schema |
| D4 | 刷新当前章 | 新增 Core 端口强制刷新语义（绕过读缓存、成功后覆盖写回、失败保留旧内容和旧缓存） | 需同步端口/测试替身和规格 |
| D5 | 发现页 KV 过期清理 | Data 层机会式删除 `expires_at > 0 && expires_at <= now`；不改内容缓存 UI/清理边界 | 不触碰 `content_cache_entries` |
| D6 | 渲染内存预算 | 分页 `PageCache` **32 MiB**（不超过 3 张 1080×2400 页图级别）；滚动 `StreamCache` **16 MiB**、仅滚动模式启用/懒创建，预取 1 块；切章/切书/清缓存/切模式清空；页图去中间克隆、Shell 双缓冲复用 | 总账面上限 48 MiB（较 88 MiB 降约 45%） |
| D7 | 布局双产物/本地 TXT/封面 | 布局按模式互斥**列为条件项**（实测布局快照占阅读内存 >20% 或长章 >4 MiB 再改契约）；本地 TXT 建进程内区间索引；本地封面缩略图 LRU 8 MiB | 优先做高收益项，避免先改 Core 契约 |
| D8 | UI 契约 | **不新增页面/Route/global/Overlay，不新增 `MaintenanceUi`/`ReaderUi` 属性**；配额透明执行，现有缓存文案保持；`app.slint ≤ 741` | 若后续要显示“已用/配额”，另立 UI 变更并同步 SPEC-003/DESIGN-006 |

---

## 3. 总体设计

### 3.1 缓存分层与归属

| 层 | 存储/生命周期 | 归属 | 策略 |
|---|---|---|---|
| 章节正文内容缓存 | `content_cache_entries` + `chapters/*.txt`，持久化 | Data（`xy-reader-store`） | 唯一持久化章节缓存；配额 LRU；原子写+完整性；无短 TTL；显式刷新/清理 |
| 源引擎原始内容缓存 | 进程内 `MemorySourceCache`，容量建议 16 MiB/64 条，进程退出即释放 | Data（`xy-reader-store` 实现端口） | 仅减少同一会话内源请求重复；不再写 `source_raw/` 和 `content_cache_entries` |
| 发现页 KV 缓存 | `cache_entries`，持久化 | Data（`ExploreCacheStore`/Explore repository） | 30 分钟 TTL；机会式清理过期行；独立于内容缓存清理与备份 |
| 分页页图缓存 | 进程内 `PageCache`，≤32 MiB | Shell（`xy-render` + `apps/reader-slice`） | 只服务当前章；切章/切书/清缓存/渲染键变更时清空 |
| 滚动瓦片缓存 | 进程内 `StreamCache`，≤16 MiB，按需创建 | Shell（`xy-render` + `apps/reader-slice`） | 仅滚动模式存在；预取 1 块；切模式/切章/离开阅读释放 |
| 封面缩略图缓存 | 进程内 LRU，≤8 MiB | Shell（Binder 表现层） | 本地封面按目标尺寸解码，键含路径+mtime+尺寸 |

边界重申：`XY-ARCH-008` 允许 Binder/Shell 缓存显示投影（页图、缩略图），但缓存不得成为书架/进度/正文等业务事实源；所有持久缓存策略和失效由 Core/Data 管理。

### 3.2 章节缓存流程

```
阅读请求 -> ChapterContentService.load
  -> 命中 content_cache_entries(chapter:<book_id>:<chapter_id>)
       校验文件存在 + byte_size + content_hash
       有效：touch last_accessed_at -> 返回（cached=true）
       无效：删坏文件/记录 -> 视为未命中
  -> 未命中：源端口取正文（源引擎可命中进程内 MemorySourceCache）
       -> 规范化（保持现有标题/首行/逐行处理不变）
       -> BlobStore 原子写（临时文件+rename）
       -> upsert content_cache_entries（byte_size/content_hash/fetched_at/last_accessed_at/expires_at=NULL）
       -> enforce_quota(protected_book_id = Some(book_id))
       -> 返回（cached=false）
```

- **强制刷新**：`load_content_force` 跳过读缓存直接走源端口；成功后原子覆盖写回；失败返回错误且不删除旧文件/旧记录。
- **失效**：手动清理；换源且用户勾选“清除已缓存章节”时按 `book_id` 清；后续可另立“保存书源规则后清该书源缓存”需求，不在本期隐式清用户离线正文。
- **旧数据清理**：初始化/启动维护时一次性删除 `cache_key LIKE 'source_content:%'` 的元数据行和 `source_raw/` 文件（仅限于这两类，不触碰其他 blob）；清理失败只记录诊断，不阻断启动。

### 3.3 原子写、校验与配额

- `FileBlobStore::write`：同目录写临时文件（含随机后缀）→ 写入内容 →（可选 `sync_all`，按性能基线决定）→ `rename` 覆盖目标；失败时删除临时文件。
- 校验：章节读取校验 `byte_size == text.len()` 与 `content_hash`；缺失/不匹配/读取失败按未命中处理并清理坏行，失败路径只记录，不向用户抛出坏内容。
- `last_accessed_at`：命中更新；配额淘汰按最小 `last_accessed_at`（同值按 `fetched_at`/`cache_key` 稳定排序），逐条删 blob 再删行；单条失败保留该行并跳过，继续后续或中止本轮，不无限重试、不阻塞阅读。优先保护当前 `book_id` 对应条目。
- 配额常量放 Data 层；执行时机在章节缓存写入路径（已在后台任务中）及启动后的机会式维护；不增加 UI 属性。

### 3.4 发现页 KV 清理

- 在 `ExploreCacheStore` 增加窄端口方法 `delete_expired(now_ms) -> usize`（仅 `cache_entries` 表，条件 `expires_at > 0 AND expires_at <= now_ms`；`expires_at = 0` 视为永不过期，保持现状）。
- 由 `DefaultExploreRepository` 在发现页读取/写入机会式调用（例如进程内首次访问或距上次清理超过 10 分钟，细节按现有结构控制）；失败不影响发现页主流程。
- 不修改 `CacheOverview` 六行结构，不将 `cache_entries` 纳入 `CacheRepository::clear`，保持 `XY-SPEC-006` 边界。

### 3.5 阅读页内存设计

1. **页图共享与去中间克隆**（`xy-render` + Shell）：
   - `PageCache` 条目改存 `Arc<PageFrame>`，查询返回 `Arc<PageFrame>`（或等价的零拷贝共享句柄），不再通过 `RenderedPage.rgba` 克隆整页；
   - `reader_render.rs`/`bindings/reader.rs` 从共享 `Arc` 直接提交 Slint；Shell 侧采用 2 块 `SharedPixelBuffer` 双缓冲交替写入（验证 Slint 1.19 COW 行为；若不可原地复用，保留单次提交 copy 作为退路，但必须消除中间 `RenderedPage` 克隆）；
   - 验收以“页图 RGBA 峰值驻留副本 ≤2”为准，而非只改常量。
2. **章节窗口与显式释放**：
   - 在 `ReaderPageRenderer` 增加统一 `reset_render_caches()` / `trim_memory()`（命名按落地代码为准），在切章、切书、退出阅读页、清缓存成功、字体/尺寸/主题导致渲染键重建、分页↔滚动切换时清空对应缓存；
   - 分页不再保留旧章页图等待 LRU；滚动切回分页释放瓦片缓存。
3. **滚动视口缓冲复用**：
   - `render_scroll_viewport` 不再每次 `vec![0; ...]`；在 `ReaderPageRenderer`/Shell 持有可复用视口 RGBA 缓冲，每次只覆盖可见区域并清空上一帧残留区域；复用 Slint 提交路径；
   - 瓦片缓存容量 16 MiB，预取仅下一块，快速滚动/切章可取消或丢弃过期瓦片（沿用现有请求代次思路，渲染缓存按布局/主题键隔离）。
4. **本地 TXT 索引（Phase 4）**：
   - 在 Data/兼容本地源层维护进程内章节区间索引，键为 `(path, file_size, mtime)`；索引扫描文件一次建立解码后的章节字节区间（编码处理保持现有行为），LRU 最多 4 本；
   - 取章只读对应区间并按需解码；文件变更（size/mtime 变）重建索引；不新增 schema；保留旧读取路径的测试对照。
5. **封面缩略图缓存（Phase 4）**：
   - Binder 的 `load_cover_image` 之外增加本地封面缩略图 LRU（键：路径+mtime+目标像素尺寸；容量 8 MiB）；解码复用工作区现有图像依赖，无依赖先评估，不引入大型新依赖；
   - 远程封面仍走现有占位行为；不新增网络封面抓取。

### 3.6 刷新、清理与 UI 联动

- “刷新当前章”：Core `ChapterContentPort`/`LoadChapter` 增加强制刷新路径；`ReaderFeature::begin_retry_current` 走强制刷新任务；成功沿用现有“已刷新当前章并保留当前进度”提示与进度保存；失败保留旧章节正文/排版/页码并显示错误，不污染缓存。
- 清缓存：`MaintenanceFeature`/`ReaderFeature` 清理成功后，Binder 调用 `reader_page_renderer.reset_render_caches()` 并基于内存中当前章布局重绘当前页（**不触网、不强制重载当前章正文**）；`cached` 状态按现有门控刷新。清理失败维持现有“保留该行并报错”语义。
- 不新增 `Route`/`Overlay`/全局模型属性；`MaintenanceUi`/`ReaderUi`/`CacheOverview` 对外结构不变；现有二次确认和文案不改。

---

## 4. 实施阶段与核查项

> 每个 Phase 完成后先跑定向测试与 fmt，再进入下一 Phase；不得跨 Phase 混入 UI 新功能。所有新文件 ≤400 行，旧文件增长受 `XY-ARCH-007` 约束。

### Phase 0：基线测量与执行顺序确认

**改动**：无生产代码改动。  
**动作**：
1. 核对当前 HEAD/工作区，确认 `XY-PLAN-014 M5-4` 是否先执行；将实际路径写入实施记录。
2. 构建并运行现有门禁：根 `cargo test --workspace --exclude xy-local`（4 GiB 环境如 OOM 记录边界）、`xy-local` 独立测试、`apps/reader-slice` 测试（现有 24 passed/2 ignored 基线）、`ui_gate`（741 行 0/0）、`engine_gate`、`cargo fmt --check`。
3. 建立内存/缓存基线脚本与场景（Win 实机可后补，Linux 切片先记录）：
   - 冷启动空书架；打开缓存命中章节；连续翻页 100 次；滚动 60 秒；切章 20 次；打开 500 KiB/5 MiB 本地 TXT 各切 20 章；清缓存前后 RSS/渲染缓存 used_bytes；
   - 记录当前页图提交路径的峰值副本数（代码审计 + 运行时 used_bytes + RSS 对照），记录 `content_cache_entries` 条目数/字节数、`cache_entries` 行数、`source_raw` 文件数。
4. 证据保存：`docs/test/evidence/p017-cache-memory/phase0-baseline/`（不含用户真实正文，使用测试夹具/公开文本）。

**核查**：基线表、命令输出、环境说明齐全；未改 schema/UI；`M5-4` 顺序已写入结论。

---

### Phase 1：单层章节缓存 + 原子写/完整性 + 刷新绕过缓存

**改动点**：
1. Data：
   - 新增 `MemorySourceCache` 实现 `SourceCache`（容量/条数常量，进程内淘汰）；bootstrap 生产注入它，不再构造/写入 `HostSourceCache`；删除或降级旧适配为仅测试构建（不在生产路径保留双写）。
   - `ChapterContentService::try_cache` 填 `content_hash`（统一稳定摘要）与正确 `byte_size`；`load` 校验文件存在/大小/哈希，失败自愈；命中更新 `last_accessed_at`（新增 `CacheStore` 方法或既有 upsert 最小扩展）。
   - `FileBlobStore::write` 改为同目录临时文件 + `rename` 原子写；错误清理临时文件；`remove` 行为保持。
   - 增加一次性的旧 `source_content:` 行/`source_raw` 文件清理入口（由 Host/Composition 启动后机会式调用，失败只记诊断）。
2. Core：
   - 扩展章节内容端口/`LoadChapter` 的强制刷新入口（不改现有默认 `load_content` 语义）；`ReaderFeature` 刷新当前章使用强制路径；失败保留旧状态/旧缓存。
3. Host/Binder：
   - 刷新失败/成功路径沿用现有 toast/错误；无 UI 新属性。

**测试/核查**：
- 单元/集成：在线章节成功只产生 `chapters/<key>.txt` 与 1 条 `content_cache_entries` 行（`source_raw` 0 新增）；缓存命中更新 `last_accessed_at`；坏/缺文件自愈后回源；临时文件失败不留脏文件；刷新绕过缓存并覆盖旧内容；刷新失败保留旧正文与旧缓存行；旧 `source_content:` 清理幂等且不触碰其他 kind/用户表；
- 现有 store/app/slice 定向测试通过；`cargo fmt --check`；无 schema 迁移（`0012+` 继续为 0）。

**退路**：若 `MemorySourceCache` 影响源引擎缓存语义，回退为“保留端口但生产禁用持久化”的最小开关；不恢复双写。刷新绕过若影响现有异步代次，保留旧接口并新增 `force` 变体。

---

### Phase 2：配额 LRU、失效清理与发现 KV 过期

**改动点**：
1. Data：
   - 新增配额策略（**512 MiB** 配额、**80%** 水位）与配额执行函数：按 `last_accessed_at` 升序选候选，跳过受保护当前 `book_id`；删 blob 成功后再删行；失败跳过并记诊断。
   - `ChapterContentService` 写入成功后执行配额（当前书受保护）；缓存命中 touch 已保证 LRU 顺序。
   - 增加按 `book_id` 清章节缓存能力（供换源选项调用），沿用先删文件后删行与失败即停/报错语义。
   - `ExploreCacheStore::delete_expired(now_ms)` + `DefaultExploreRepository` 机会式调用（节流，不让发现请求多一次全表慢查询；目标表已有 `expires_at` 索引）。
2. Feature/Binder：
   - 换源流程在现有“清除已缓存章节”选项为真时调用按 `book_id` 清理；未勾选不额外删除（旧键不命中，由配额/LRU 回收）。
   - 清缓存成功后：现有 `CacheOverview` 刷新 + Shell `reset_render_caches()` + 当前页基于内存布局重绘；不触网、不重载正文。
   - 评估清缓存主线程耗时；若超过 16 ms，先按现有 App Shell 工作池化边界另行接入，不在 UI 线程做批量文件删除（本阶段至少记录实测数据）。

**测试/核查**：
- 配额：写入超水位时淘汰最旧行/文件；当前 `book_id` 受保护；失败行保留且不无限循环；`overview` 字节数与文件一致。
- 换源：勾选后该书章节行/文件清空；未勾选保留且新章节不命中旧键；不触其他书/用户表。
- 清缓存：`content_cache_entries`/blob 清空，`cache_entries` 行数不变；`PageCache/StreamCache` 空；当前页仍显示且无网络调用；重复清理幂等。
- 发现 KV：过期行被删、未过期保留、`expires_at=0` 保留；`CacheRepository::clear` 不影响 `cache_entries`。
- 定向测试 + 主线程耗时记录；无 UI 行数增长（`app.slint=741`）。

**退路**：配额阈值可常量回调至更高值；按书清理失败保留行并显示既有错误；发现清理节流失败不影响主请求。

---

### Phase 3：阅读页渲染内存优化（页图共享、缓冲复用、按模式缓存）

**改动点**：
1. `xy-render`：
   - `PageCache` 条目改 `Arc<PageFrame>`，返回共享句柄（去掉 `CachedFrame::into_frame` 的整页 clone 使用；保留兼容辅助或更新调用方/测试）；`PageCache` 默认容量 **32 MiB**；`StreamCache` 默认 **16 MiB**；更新 `DEFAULT_PAGE_CACHE_BYTES`/`DEFAULT_STREAM_CACHE_BYTES` 及其测试。
   - 若需要新增缓冲/预算模块，放入新文件（≤400 行），不使 `xy-render/src/lib.rs`（723 行）继续增长；必要时把 PageCache/StreamCache 拆分到独立文件（保持公共导出）。
2. Shell（`apps/reader-slice`）：
   - 拆分 `reader_render.rs`（697 行）为目录模块（如 `reader_render/mod.rs` + `page.rs` + `scroll.rs` + tests，单文件≤400/600），新逻辑不使旧 697 行增长；
   - `RenderedPage` 持有共享页帧引用或直接借用 `Arc<PageFrame>`，`apply_rendered_frame`/`rebuild_reader_page` 只做一次 Slint `SharedPixelBuffer` 提交；Shell 双缓冲 `SharedPixelBuffer` 交替提交（先验证 Slint 1.19 COW；失败回退：仅保留单次提交 copy，但不得再 clone 中间 `RenderedPage.rgba`）；
   - `StreamCache` 懒创建/仅滚动模式持有；`render_scroll_viewport` 复用视口 RGBA 缓冲（不再每帧 `vec![0; ...]`），按可见区域覆盖并清理残留；
   - `ReaderPageRenderer` 提供 `reset_render_caches()`/`trim_memory()`；切章、切书、退出阅读、清缓存成功、渲染键（字体/尺寸/主题）重建、分页↔滚动切换时清空对应缓存。
3. 不新增跨章预取/预渲染；不改变页面布局/字体/外观；`app.slint` 不变。

**测试/核查**：
- `xy-render` 缓存单测：LRU 容量/命中/单页超限/清空；更新 32/16 MiB 断言；页图共享后借用/生命周期无 UB、无额外 clone（代码评审 + 单元断言）。
- Shell：切章后旧页图键消失（或缓存 used_bytes 归零）、滚动切分页瓦片清空、清缓存后缓存 0 且当前页图仍正确、模式切换重绘不闪烁/不脏帧；现有翻页/选区/滚动/设置重绘回归；`phase6_page_turn_and_selection_drag_bench` 更新基线并重跑（若可执行）。
- `cargo test` 定向（`xy-render`、`apps/reader-slice`）+ 内存测量：`PageCache.used_bytes ≤32 MiB`、`StreamCache.used_bytes ≤16 MiB`（且仅滚动模式非零）、页图峰值副本 ≤2；对比 Phase 0 记录 RSS/耗时，目标页图相关峰值下降 ≥20%，翻页/滚动无明显性能回退（超出 ARCH-011 预算需回退缓冲方案）。
- `app.slint=741`、`ui_gate` 0/0。

**退路**：Slint 缓冲双缓冲兼容性不佳时退回单次提交 copy，仍保留 `Arc` 去中间 clone 与 32/16 MiB 预算；若清章导致翻页回退明显，改为“只清滚出窗口的旧章页图，保留当前章页图”，但不得恢复 40 MiB 旧章常驻。

---

### Phase 4：条件布局互斥、本地 TXT 索引、封面缩略图与窗口裁剪

**改动点**：
1. **布局双产物条件优化**（先测后改）：
   - 触发条件：Phase 0/3 证据显示 `PageRenderSnapshot`（分页+连续布局）占阅读进程内存 >20%，或 20 万字长章布局快照 >4 MiB。
   - 方案：给排版请求增加模式选择，分页模式只保留 `PageScene`，滚动模式按需生成连续布局；切换模式时重排（保持现有锚点/回退语义），不再同时保存两套产物。若未触发，记录数据并在本计划注记延后，不改 Core 端口/模型。
2. **本地 TXT 进程内索引**：
   - 在本地源实现（`compat/local_txt.rs`，M5-4 后为对应 `xy-reader-local` 路径）增加以 `(path,size,mtime)` 为键的章节字节区间索引，LRU 最多 4 本；按区间读取/解码；文件变化重建；不改 schema。
3. **封面缩略图 LRU**：
   - `bindings/bookshelf.rs` 的本地封面加载加进程内缩略图缓存（路径+mtime+目标尺寸；容量 8 MiB；按显示尺寸解码/缩放）；封面移除/切换分组/窗口关闭可经 `trim_memory` 释放；远程封面保持现有占位，不新增网络请求。
4. **窗口/离屏裁剪**：
   - 若当前 Slint/Winit 壳有可靠的窗口最小化/隐藏或关闭回调，接入 `trim_memory()` 释放页图/瓦片/封面非当前资源；无可靠回调则只在切章/切书/退出阅读/清缓存触发，并在实现记录中明示边界（不伪称后台自动释放）。

**测试/核查**：
- 条件布局优化若实施：分页/滚动模式切换锚点、选区、进度、页数、首末页一致；内存快照下降有前后量化对比。
- 本地 TXT：现有 GBK/UTF-8/换行/短章/空章夹具章节文本与旧路径逐字一致；500 KiB/5 MiB 文件切 20 章不再每章整本读取（用读取字节数/耗时记录佐证）；文件更新后索引失效正确。
- 封面：同一封面重复投影不重复读盘；LRU 淘汰/释放；缺文件回退占位不变；`bookshelf` 现有测试通过。
- 文档/门禁：`ui_gate`、`engine_gate`、fmt；无 schema 迁移。

**退路**：布局互斥若触发 Core 端口变更过大，可只保留“切章清缓存”的内存控制并记录延后；本地索引若编码边界复杂，保留旧读取路径作为校验对照并逐步切换（测试通过后启用）；封面缓存异常直接回退 `load_from_path`。

---

### Phase 5：测试、实测、文档同步与交付

**测试矩阵**：
1. 单元：`xy-render` 缓存/预算/共享帧；`xy-reader-store` 原子写、校验、自愈、配额、按书清、发现 TTL、本地 TXT 索引；`xy-reader-app` 强制刷新/换源清理/清缓存坐标保持；`apps/reader-slice` Binder 清理后重绘。
2. 集成/回归：在线章节缓存单层写、刷新回源、失败保旧、清缓存不触网、切章释放、滚动缓冲复用、封面缩略图、现有书架/发现/阅读/设置/缓存浮层测试。
3. 性能/内存实测：Phase 0 同场景复测；记录 `PageCache`/`StreamCache` used_bytes、content cache 条目/字节、source_raw 文件数（0）、`cache_entries` 过期行数、翻页/滚动 p95（可用现 bench）、RSS 峰值对比；Linux 切片证据归档 `docs/test/evidence/p017-cache-memory/`；Windows 实机验收按 `XY-PLAN-010 T-1` 另补。
4. 门禁：根 `cargo test --workspace --exclude xy-local` + `xy-local` 独立 + `apps/reader-slice` 定向/全量（4 GiB OOM 边界如实记录）+ `cargo fmt --check`（改动文件）+ `ui_gate`（`app.slint=741` 0/0）+ `engine_gate`（0/0）；schema v11 无 `0012+`；不新增/改写归属不明文件。

**文档同步清单（实施完成后）**：
- 新增 `XY-ADR-0019`（缓存分层：章节正文单一持久层 + 源引擎进程内缓存 + 渲染缓存预算）并登记索引；
- 更新 `XY-SPEC-006` 相关缓存语义（原子写/完整性自愈/配额 LRU/强制刷新/`cache_entries` 机会式清理，明确仍不触碰 `cache_entries` 清理边界、不新增迁移）；
- 如 Core 端口（强制刷新/按书清理）或 UI 行为契约有变，同步 `XY-SPEC-002/003` 对应条文与测试；
- 更新 `XY-DESIGN-006` 补充记录（滚动瓦片 48→16 MiB、清缓存后当前页重绘行为、纸墨交互无新增页面；如未改 UI 样式只记实现边界）；
- 更新 `XY-ARCH-009` 相关平台/内存条目（如涉及 Windows 实测边界）、`XY-ARCH-011` 性能证据引用；
- 新增实施记录（编号按实施时取下一 `XY-IMPL-055` 起）记录每 Phase 改动、测试/实测原始输出、偏差与遗留；更新本计划修订、README、`00-项目文档总索引.md`（版本、当前状态、文档地图）。

**交付/收口条件**：G1–G7 全部有可复核证据；未满足项必须写入“边界/未完成”并明确不宣称；用户确认后关闭本计划。

---

## 5. 风险与边界

| 风险 | 影响 | 缓解/退路 |
|---|---|---|
| 去掉 `HostSourceCache` 持久层改变既有缓存命中路径 | 同章重复请求增多（网络/耗时） | 保留 `SourceCache` 端口 + `MemorySourceCache` 会话内复用；Phase 0 对比回源次数/耗时；必要时扩大内存缓存容量但不恢复双写 |
| 刷新绕过缓存遇离线/源失败 | 用户当前阅读被打断 | 失败保留旧 `ChapterContentService` 缓存和内存旧正文，只提示既有错误；成功才覆盖 |
| 配额淘汰删除用户想离线读的章节 | 离线章节丢失 | 无短 TTL；当前书保护；LRU 只淘汰最久未读；保留手动清理；Phase 0 记录配额合理性（512 MiB 下通常存数千章） |
| 清缓存释放内存页图导致重绘失败/闪烁 | 当前页空白 | 基于内存布局同步重绘；失败保持旧 `reader_page_image` 不清空，记录错误；清缓存不触网不重载正文 |
| `SharedPixelBuffer` 复用与 Slint 1.19 COW 不兼容 | 花屏/旧帧/崩溃 | 先用最小原型验证并截图/哈希对比；失败退回每次提交单次 copy（仍去中间 clone） |
| 切章清缓存导致回翻/重绘耗时增加 | 快速来回翻章性能回退 | 记录 p95；回退方案为保留当前章少量页图窗口，但总容量不回到 88 MiB |
| 本地 TXT 索引改变编码/分段边界 | 章节文本不一致 | 保留旧读取路径对照，夹具逐字比对；文件变更重建；无 schema 依赖 |
| M5-4 迁移与实现交叉 | 文件改动冲突/路径失效 | 优先 M5-4 后执行；若先行，按旧路径实现并在 M5-4 后全量复验；不在 `compat` 新增永久逻辑 |
| Windows 实机内存数据缺失 | 仅 Linux 切片数据 | 本计划以 Linux 切片与代码/单测为开发门禁，Windows 实机验收归 `XY-PLAN-010 T-1`，发布前补齐证据 |

---

## 6. 默认执行顺序摘要

1. Phase 0 基线/顺序确认；
2. Phase 1 单层章节缓存 + 原子写/校验 + 刷新回源；
3. Phase 2 配额 LRU + 按书失效 + 清缓存重绘联动 + 发现 KV 过期清理；
4. Phase 3 页图共享/双缓冲 + 32/16 MiB 渲染缓存 + 切章/模式释放 + 视口缓冲复用；
5. Phase 4 条件布局互斥 + 本地 TXT 索引 + 封面缩略图 + 可选窗口裁剪；
6. Phase 5 回归/实测/文档/收口。

本方案的核心取舍：**持久缓存集中到一层并透明治理；内存侧先消副本、再限窗口、最后按实测决定是否改布局契约；UI 不新增入口/属性，所有用户可见行为保持现有纸墨规范。**
