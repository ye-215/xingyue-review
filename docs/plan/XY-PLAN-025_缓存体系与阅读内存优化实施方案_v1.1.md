# XY-PLAN-025：缓存体系与阅读内存优化实施方案 v1.1

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-025 |
| 版本 | v1.1（2026-12-29，按现行架构/UI/规格/工程规范核对并修订；替代 v1.0） |
| 状态 | 实施中：Phase 0–4 已完成（2026-12-29，见 `XY-IMPL-067`～`XY-IMPL-070`）；Phase 5 **部分落地**（共享层缓存组件、当前章几何、相邻章后台预排与切换命中复用已接入见 `XY-IMPL-071`，双端性能实测未完成）；Phase 6 **代码/原型/文档已落地**（`XY-IMPL-072`，多断点真机实测未完成，未关闭）；Phase 7 待实施 |
| 适用范围 | Windows 桌面（`apps/reader-desktop`）、Android 新基线壳（归属 `XY-PLAN-010`）及后续平台；共享层为 `xy-reader-*` |
| 适用基线 | 当前 main（2026-12-29 迁移后，含 `XY-PLAN-014 M5-4`～`M5-6`、Wave 5 与 CHAIN-05），schema v11，`apps/reader-desktop`，`app.slint=759`；Phase 0 基线见 `docs/test/evidence/plan025/phase0_baseline.md` |
| 前置关系 | 前置的 `XY-PLAN-014 M5-4`～`M5-6` 已完成；Phase 1 已按当前路径落地（`XY-IMPL-067`），后续阶段直接基于当前 `xy-reader-*` 目标 crate 实施 |
| 上位/同步依据 | `XY-ARCH-005/007/008/009/010/011`、`XY-DESIGN-005/006`、`XY-SPEC-002/003/006/007`、`XY-ENG-002`、`XY-ADR-0019` |
| 合并来源 | 原 `XY-PLAN-025 v1.0`（原编号 XY-PLAN-017，因与 UI 后端闭环排查方案编号冲突，迁移时重编号） + 13 项待定决策确认 + 2026-12-29 规范核对修订 |

> 本文所述“新增页面/入口”均指既有 Route 内的子页或分类子页，**不新增主导航、Route 或页面 ID**；平台/UI 具体文案、投影字段以 `XY-SPEC-003`、`XY-DESIGN-005/006`、`XY-ARCH-008/009` 的同步修订为准。

---

## 1. 背景与事实基线

### 1.1 持久化缓存与数据模型

| 事实 | 依据 | 对本方案的影响 |
|---|---|---|
| 现有在线章节有源引擎 `source_raw/` 与阅读层 `chapters/` 两层写盘，缓存键分别为 `source_content:<book_url>:<chapter_url>` 与 `chapter:<book_id>:<chapter_id>` | `apps/reader-desktop/src/composition/native_source/cache.rs`、`crates/xy-reader-store/src/reader/chapter_content.rs` | 同一章可能落盘两份；本方案改为单层持久化 |
| `content_cache_entries` 已有 `cache_key/kind/book_id/chapter_id/source_id/article_id/relative_path/content_hash/etag/byte_size/fetched_at/last_accessed_at/expires_at`，schema v11 | `XY-SPEC-006 §2.6`、迁移 `0001`～`0011` | 不新增表/列，不改迁移；复用已有列 |
| `books.source_key` 与唯一约束 `(source_key, book_url)` 已在迁移 `0001_reader_slice_baseline.sql` 存在 | `XY-SPEC-006 §1.4/§2.2`、`XY-SPEC-007 §4.2` | “新增 `source_key`”改为**复用既有字段**；同一书名在不同书源下可作为不同 `book_id` 共存，不新增 schema |
| 现有换源用例保留 `book_id`、删除并重建 `chapters`，因此旧 `chapter_id` 会变化 | `crates/xy-reader-app/src/library/usecases/switch_book_source.rs`、`crates/xy-reader-store/src/database/stores/book_store.rs` | 章节缓存键必须改为 `book_id + 逻辑章节键 + source_key` 组合，不能只依赖 `chapter_id` |
| `ContentCache` 旧键为 `content_cache_key(book_url, chapter_url)`；`ChapterContentService` 键为 `chapter:<book_id>:<chapter_id>` | `XY-SPEC-003 §2.5`、`crates/xy-reader-store/src/reader/chapter_content.rs` | 需同步更新 `XY-SPEC-003` 契约，见 §5.2 |
| `FileBlobStore::write` 当前直接 `std::fs::write`；读取不校验大小/哈希；无配额/LRU | `crates/xy-reader-store/src/blob/file_blob_store.rs`、`.../cache/cache_repository.rs` | 需原子写、完整性校验自愈、配额与 LRU |
| 发现页 `cache_entries` 为 30 分钟 TTL 派生缓存，当前无机会式过期清理 | `XY-SPEC-006 §2.6`、`.../explore/repository.rs` | 独立治理，不混入正文缓存清理/备份 |

### 1.2 阅读内存与 UI 现状

| 事实 | 依据 | 影响 |
|---|---|---|
| 分页 `PageCache` 默认 40 MiB，滚动 `StreamCache` 默认 48 MiB | `xy-render`、`XY-SPEC-003 §2.9`、`XY-DESIGN-006 §1.3` | 统一降为 `PageCache ≤32 MiB`、`StreamCache ≤16 MiB`，并按模式互斥释放 |
| `PageRenderSnapshot` 同时保存分页 `scene: Arc<LayoutResult>` 与 `continuous: Option<Arc<ContinuousLayout>>` | `crates/xy-reader-store/src/compat/text_layout.rs`、`parley_adapter.rs` | 几何缓存窗口按阅读模式只保留当前模式布局，避免同一章长期保留双产物 |
| `PageFrame.rgba` 存在 `PageCache`/`RenderedPage`/Slint 多份副本；滚动视口每次新分配 `Vec<u8>`；切章/清缓存未显式释放 | `apps/reader-desktop/src/reader_render.rs`、`bindings/reader.rs` | 页帧 `Arc` 共享、Shell 双缓冲复用、切章/切模式/清缓存显式释放；页图驻留副本 ≤2 |
| `app.slint` 当前 759 行（上限 760）；阅读页已有 `Overlay::ReaderCache` 与 `ReaderSettings` 抽屉；维护页已有缓存概览/清理 | `XY-ARCH-008 §11.1`、`XY-DESIGN-006 §1.1/§1.4`、`XY-SPEC-003 §2.13.4` | 新 UI 必须走子页/既有浮层并拆组件，不把业务状态放进 Slint |

### 1.3 现行规范对 v1.0 的修正点

1. 换源缓存语义与 `XY-DESIGN-006 §4.2` 原“未勾选删除已下载章节=清除缓存”相反，已修订为**默认保留**；
2. 换源续读旧源缓存与 `XY-ARCH-010 §7` “缓存 key 避免跨源串内容”存在原则冲突，已增加**同 `book_id` 受控例外**；
3. `XY-SPEC-003 §2.5` 旧缓存键不适用于换源后 `chapter_id` 变化，已定义 v3 逻辑键；
4. `source_key` 已存在，不新增列/迁移；
5. 生产环境变量改用 `XINGYUE_DATA_DIR`，`XINGYUE_SLICE_DATA_DIR` 仅保留为开发/测试变量；
6. Android 后台、通知、SAF、数据目录锁、单实例能力纳入 `XY-ARCH-009` 目标矩阵并保持未验证状态；
7. 两个新入口定义为既有 `Reader`/`Maintenance` 内的子页，不新增 Route；更新 `XY-ARCH-008`、`XY-DESIGN-006/005`、`XY-SPEC-003`；
8. 滚动/分页缓存预算与窗口同步到 `XY-SPEC-002/003`、`XY-DESIGN-006`。

---

## 2. 目标与非目标

### 2.1 目标

| 编号 | 目标 | 可验证结果 |
|---|---|---|
| G1 | 单层持久章节正文缓存 | 在线阅读成功只写 `chapters/` 一份；`source_raw/` 0 新增；统计与清理由数据层统一管理 |
| G2 | 配额与完整性可控 | 默认 512 MiB、可在 256 MiB～4 GiB 调节；80% 水位 LRU；坏/缺文件按未命中自愈 |
| G3 | 统一自动/手动缓存编排 | 自动预取、手动批量缓存均有优先级、去重、暂停/取消、重试和失败状态 |
| G4 | 几何与位图窗口可预测 | 几何仅当前章±1、当前模式布局、16 MiB 软上限；位图仅当前页原图+前后 0.5× 缩略页，均不落盘 |
| G5 | 换源/删书/刷新语义正确 | 删书清正文缓存；换源保留并可读取旧源缓存；手动刷新/重新下载覆盖；目录刷新只清当前源失效章节 |
| G6 | Windows/Android 统一策略 | 共享 Core/Data/排版渲染策略；平台层分别实现存储、后台、通知、SAF、实例锁 |
| G7 | 遵守现行规范 | 不新增 crate/数据库迁移/主导航/Route；`app.slint ≤760`；主线程不阻塞；文档与 `XY-ADR-0019` 同步 |

### 2.2 非目标

- 不把几何缓存或位图缓存落盘、跨会话保留或超出窗口按 LRU 保留；
- 不引入整本几何常驻、glyph replay 落盘、独立 cluster 字符几何缓存；
- 不保留相邻页完整原图，不做默认灰度渲染或渐进重排；
- 不把发现页 `cache_entries` 并入正文缓存清理、备份或概览；
- 不新增数据库表/列/迁移（schema 保持 v11，无 `0012+`）；
- 不新增 crate，不新增主导航/Route/页面 ID；不新增 `app.slint` 业务页面块；
- 不引入 Android WorkManager 常驻自动预取；手动批量队列不跨进程持久化；
- 不做实验阶段数据目录自动迁移/复制；
- 不支持实验阶段多个数据目录/多实例同时运行；
- 不实现订阅媒体下载、正文图片/漫画解码、远程封面抓取；
- 不将微信读书等闭源产品内部实现作为依据。

---

## 3. 13 项最终决策

| 项 | 决策 |
|---|---|
| 1. 数据保存位置 | 实验阶段无历史数据，不做迁移；Windows 可选择新的空数据根目录，Android 固定应用私有存储并保留未来导出/备份目录入口；自定义目录不可用、指针损坏或目录被占用时不得静默创建空库 |
| 2. 正文缓存配额 | 默认 **512 MiB**；设置可调 **256 MiB～4 GiB**；**80%** 水位触发 LRU；降低配额后由后台空闲清理到新水位 |
| 3. Blob/数据库一致性 | 启动后台轻量对账 + 写入/删除顺序保证 + 读取时校验 `byte_size`/`content_hash` 失败自愈；写失败不留脏文件/脏行 |
| 4. 几何缓存 | 当前章 + 上一章 + 下一章共 3 章窗口；每章只保留当前阅读模式布局（分页只留 `PageScene/LayoutResult`，不长期留 `ContinuousLayout`）；**16 MiB 软上限**；当前章不淘汰，超限优先缩上一章；后台预排优先级 当前章 > 下一章 > 上一章；**不落盘** |
| 5. 位图缓存 | 分页模式保留当前页原图 + 上一页/下一页各 1 张 **0.5× 线性尺寸低 DPR 缩略页**；翻页时旧原图降采样为缩略图后释放，新页先缩略图占位再升级原图；快速翻页按 generation 丢弃过期结果；分页↔滚动清空对方位图缓存、不共存；**不落盘** |
| 6. 删除/换源/目录刷新/书架标识 | 删书清理该书正文缓存；换源**保留正文缓存**，新源按章节顺序继续加载旧源缓存，手动刷新/重新下载才绕过并覆盖；目录刷新只清理当前书源失效章节，不误删保留的旧源缓存；书架以稳定 `book_id` 标识，同一书名不同书源可同时存在；`source_key` 复用既有字段，不新增列/迁移 |
| 7. 自动/手动缓存任务 | 优先级：P0 当前章加载/刷新 > P1 下一章优先预取 > P2 手动批量缓存 > P3 其他自动预取；后台并发 2–3、同源 1–2；同一 `book_id + 逻辑章节键` 只允许一个任务；暂停时进行中章节允许完成入库；取消手动任务不影响自动缓存开关；手动队列不跨进程持久化；可重试错误单章最多自动重试 2 次并退避，失败后由用户点击重试；不可重试错误不循环 |
| 8. Android 后台缓存 | 自动正文预取仅应用前台阅读活跃时执行，后台暂停、回前台恢复，不引入 WorkManager 常驻；手动批量缓存使用**前台服务 + 持续通知**（进度/暂停/取消），通知权限被拒时降级为仅前台运行；进程被杀保留已缓存章节、不强制恢复队列；Windows 使用进程内工作池，退出即停止未完成任务并保留已缓存正文 |
| 9. Android SAF 降级 | TXT 可随机读取则原地建索引，否则复制到应用私有 `books/` 或导入目录建索引，复制失败降级流式读取；封面缓存键 `uri + size + lastModified + 目标显示尺寸`，mtime 不可靠时用 `uri + size + 目标尺寸` 并在刷新/权限变化时清理，尺寸不可靠则不缓存；持久化 URI 权限，权限失效不删已缓存正文且已有正文缓存仍可读；TXT 索引内存 LRU 最多 4 本，封面缓存 8 MiB |
| 10. 多实例与数据目录锁 | Windows 全局单实例，第二次启动唤醒已有窗口并退出；数据根使用 `.xingyue.lock` 操作系统文件锁，异常退出自动释放；修改数据位置前检查新目录锁；Android 主进程/前台服务/Worker 共用同一 `AppScope` 和目录锁；实验阶段不支持多数据目录多实例同时运行 |
| 11. 设置持久化与路径优先级 | 数据目录指针放平台配置（Windows `%APPDATA%\XingYueReader\storage.json`，Android 应用私有配置）；业务设置放数据目录内数据库 `app_settings`；路径优先级 **正式环境变量 `XINGYUE_DATA_DIR` /启动参数 > 平台指针 > 默认目录**；`XINGYUE_SLICE_DATA_DIR` 仅用于开发/测试壳，不参与生产优先级；环境变量存在时禁用 UI 修改数据位置；自定义目录不可用或指针损坏时不静默建空库；设置默认与范围：配额 512 MiB（256 MiB–4 GiB）、后续预取 3（0–5）、前文预取 1（0–5）、触发阈值 70%（50%–95%）、仅 Wi-Fi 默认关 |
| 12. 验收门槛 | `PageCache ≤32 MiB`、`StreamCache ≤16 MiB`、几何缓存 `≤16 MiB` 软上限、页图驻留副本 `≤2`、封面缩略图 `≤8 MiB`；Phase 0 先测基线，翻页/滚动/切章 p95 不超过基线 1.15×；清缓存、配额淘汰、孤儿扫描等不得在 UI 主线程阻塞（主线程单次约 ≤16 ms）；Windows 和 Android 双端都完成功能/性能/平台专项验收才算通过 |
| 13. 设置页与原型 | 采用方案 A，不新增主导航；新增“阅读设置 → 缓存”和“设置 → 数据与存储”两个**既有页面内二级子页**；离线缓存浮层补充范围/起止章/进度/状态/失败重试/暂停取消；浮层保留清理章节缓存并二次确认；共享层提供统一 UI 投影字段；Android 纸墨原型和 Windows 整合原型都同步补齐，并同步 UI 规范文档；Android UI 技术栈尚未拍板但不影响先完善原型和共享投影 |

---

## 4. 总体架构与数据归属

### 4.1 分层

- **Core/Model（`xy-reader-model`）**：缓存键/章节逻辑键、缓存设置模型、`ChapterContentPort` 强制刷新与读取选项、预取任务模型、平台存储/后台能力端口。
- **Data（`xy-reader-store`）**：`ChapterContentService` 是章节正文唯一持久化落点；`BlobStore`、`CacheStore`、配额/LRU、完整性校验、对账、旧缓存清理、`cache_entries` 机会清理；复用 `books.source_key`、`content_cache_entries` 与 `app_settings`。
- **App（`xy-reader-app`）**：自动/手动缓存用例、队列/去重/优先级/重试、换源时旧源缓存映射、删书/目录刷新级联调用、设置读写用例；Feature/UI 不自建缓存策略。
- **排版/渲染共享层**：`xy-text`/`xy-render` 及后续 `xy-reader-text`/`xy-reader-render` 实现布局/页帧/滚动瓦片预算与窗口规则；不依赖平台分支或 UI 类型。
- **Platform/Shell**：Windows/Android 数据根选择、目录锁、单实例、SAF/URI 权限、前台服务/通知、生命周期与 `AppScope`；Binder 仅投影 UI 状态与转发命令。

> AutoCache 协调器归 App 用例/服务，不放在 Slint/Binder；Android/Windows 壳只执行平台调度与前台/通知能力，不复制缓存业务状态。

### 4.2 缓存层次

| 缓存 | 存储 | 归属 | 策略 |
|---|---|---|---|
| 章节正文 | `content_cache_entries` + `chapters/*.txt` | Data | 单层持久化；配额默认 512 MiB、80% 水位 LRU；原子写；完整性自愈；当前书保护 |
| 源引擎内存缓存 | 进程内 `MemorySourceCache`（16 MiB/64 条建议） | Data（端口实现） | 仅减少会话内重复请求；不写 `source_raw/` 与 `content_cache_entries` |
| 发现页 KV | `cache_entries` | Data（`ExploreCacheStore`） | 30 分钟 TTL；机会式清理；不混入正文清理/备份 |
| 分页页图 | `PageCache`，≤32 MiB | 渲染共享层 + Shell 投影 | 当前页原图 + 前后 0.5× 缩略页；不落盘；切章/切书/退出/清缓存/切模式清空 |
| 滚动位图 | `StreamCache`，≤16 MiB | 渲染共享层 + Shell 投影 | 仅滚动模式启用；当前视口 + 预取 1 块；与分页位图互斥 |
| 章节几何 | 内存窗口，≤16 MiB 软上限 | 排版/渲染共享层 | 当前章±1；只留当前模式布局；不落盘 |
| 封面缩略图 | 进程内 LRU，≤8 MiB | Binder/Shell 表现层 | 本地/URI 封面按目标尺寸解码；键含路径/URI、尺寸、mtime 等 |

### 4.3 缓存键契约（修改 `XY-SPEC-003 §2.5`）

新章节正文缓存键固定为：

```text
chapter:v3:<source_key>:<book_id>:<logical_chapter_key>
```

其中第一版 `logical_chapter_key` 为 **章节序号（`chapter_index`，十进制字符串）**；`book_id` 为稳定书架书籍 ID；`source_key` 为写入该正文的来源指纹（`books.source_key`）。

规则：

1. 正常读取优先查当前 `source_key` 的同 `book_id` + 逻辑章节键；
2. 换源后当前源未命中时，允许在**同一 `book_id`** 下按逻辑章节键查找旧 `source_key` 的已缓存正文作为回退，读取结果标记来源为旧源；
3. 手动刷新/重新下载走强制刷新，绕过读取缓存，成功写入当前源键并覆盖显示；旧源条目按 LRU/清理规则淘汰；
4. 不同 `book_id` 不互相回退；逻辑章节键越界/章节数不一致不映射；
5. 旧格式 `chapter:<book_id>:<chapter_id>`、`source_content:*` 不作为新读路径；实验阶段无历史数据仍需提供幂等清理工具，避免残留；
6. 旧源条目与 `chapter_id` 保留作溯源，删书时按 `book_id` 明确清理 `content_cache_entries` 行与 Blob（该列无外键级联）。

### 4.4 一致性、配额与清理

- 写入：临时文件 + 原子 rename；成功后写/更新元数据；读取校验文件存在、`byte_size`、`content_hash`（FNV-1a 64 位十六进制等稳定摘要），失败视为未命中并回源，旧文件保留到成功替换；
- 启动后台轻量对账：清理临时文件、无行 Blob、无 Blob 行；不在 UI 主线程；
- 配额：默认 512 MiB，范围 256 MiB～4 GiB；80% 水位触发 LRU；当前书/当前章受保护；设置降低后后台空闲清理；
- 删书：显式清理该书正文缓存（`book_id`）及 Blob；不触碰 `cache_entries` 与用户表；
- 发现页 KV：仅按 `expires_at > 0 && now >= expires_at` 机会清理；失败保旧值；不进备份/内容概览；
- 设置：新增 `app_settings` 键 `"cache.settings"`（JSON `version=1`），字段包含 `quota_mib`、`prefetch_next`、`prefetch_prev`、`threshold_percent`、`auto_enabled`、`wifi_only`；默认与范围见 §3 项 11；业务设置随数据目录内数据库持久化，数据目录指针放平台配置并在打开数据库前读取。

---

## 5. 换源、删除与目录刷新

1. **删书**：删除正文缓存行/Blob，保留其他用户数据与 `cache_entries`；失败保留一致状态并提示；
2. **换源**：`SwitchBookSource` 保持现有 `book_id` 与进度/书签重定位；默认保留正文缓存；新源章节按 `chapter_index` 读取旧源缓存；手动刷新、重新下载或显式“删除已下载章节”勾选可清除/覆盖；
3. **目录刷新**：只清理当前书源下失效章节的缓存；不得删除另一源保留的旧源缓存；章节数变化时按逻辑章节键边界处理；
4. **书架身份**：`books.id` 为书架书籍唯一标识，不以书名去重；`(source_key, book_url)` 唯一，同名不同源可同时存在；
5. **旧源缓存例外**：只允许同 `book_id`、同逻辑章节键的只读回退，并在 `XY-ARCH-010 §7` 中作为显式例外记录；绝不允许跨书或错章复用。

---

## 6. 自动与手动缓存调度

- 优先级：P0 当前章加载/刷新 > P1 下一章优先预取 > P2 手动批量缓存 > P3 其他自动预取；
- 预取范围默认：后续 3 章（0–5）、前文 1 章（0–5）、阈值 70%（50%–95%），可在“阅读设置 → 缓存”调整；
- 触发：当前章阅读进度达到阈值自动触发后续预取；下一章只预取正文，不做几何/位图跨章常驻；
- 并发：后台 2–3 个任务，同源 1–2；同一 `book_id + 逻辑章节键` 去重；
- 暂停：进行中章节允许完成入库；恢复后继续队列；
- 取消：取消手动批量任务不影响自动缓存开关；手动队列不跨进程持久化；
- 重试：可重试错误单章最多自动重试 2 次并退避；失败后由用户点击重试；不可重试错误不循环；
- Android：自动预取仅应用前台阅读活跃时执行，后台暂停、回前台恢复，不使用 WorkManager 常驻；手动批量使用前台服务 + 持续通知，通知权限被拒降级为仅前台，通知提供进度/暂停/取消；进程被杀保留已缓存章节、不强制恢复队列；
- Windows：进程内工作池；退出停止未完成任务但保留已缓存正文；不引入系统后台服务。

---

## 7. 阅读内存：几何与位图窗口

### 7.1 几何缓存

- 窗口：当前章 + 上一章 + 下一章，共 3 章；窗口滑动立即淘汰窗口外章节；
- 每章只保留当前阅读模式布局：分页模式只留 `PageScene/LayoutResult`，不长期保留 `ContinuousLayout`；滚动模式保留连续布局/视口所需几何；布局快照契约需按此修订 `XY-SPEC-002/003`；
- 软上限 **16 MiB**；当前章不淘汰；超限优先缩上一章；后台预排优先级 当前章 > 下一章 > 上一章；
- 主题/DPR 变化不使几何键失效（几何键不含主题/DPR）；切章/切书/退出/清缓存/切模式清理；
- 不落盘、不跨会话保留。

### 7.2 位图缓存

- 分页：当前页原图 + 上一页/下一页各 1 张 0.5× 线性尺寸低 DPR 缩略页；旧原图翻页后降采样为缩略图并释放；新页先显示缩略图再升级原图；快速翻页按 generation 丢弃过期结果；
- 滚动：使用 `StreamCache`，≤16 MiB，当前视口 + 预取 1 块；按 512 逻辑像素瓦片渲染（与 `XY-SPEC-002 §11.4` 同步）；
- 分页↔滚动切换时清空对方位图缓存，不共存；切章/切书/退出/清缓存清空；
- 位图键包含主题、DPR、渲染器版本等；不落盘、不跨会话保留。

### 7.3 其他内存与预算

- `PageFrame` 以 `Arc` 共享提交 Slint；Shell 双缓冲；滚动视口缓冲复用；页图驻留副本 ≤2；
- `PageCache ≤32 MiB`、`StreamCache ≤16 MiB`、封面缩略图 ≤8 MiB；
- 本地 TXT 使用进程内区间索引（LRU 最多 4 本）；Android SAF 复制/流式降级见 §9；
- 清缓存、配额淘汰、孤儿扫描、布局预排在后台执行，UI 主线程单次操作目标 ≤16 ms；Phase 0 先测基线，翻页/滚动/切章 p95 不超过基线 1.15×（以实测报告为准，不在未测前宣称达标）。

---

## 8. UI 与原型

### 8.1 入口与归属

- **阅读设置 → 缓存**：既有 `Overlay::ReaderSettings` 抽屉新增第 6 个子页；包含自动缓存开关、后续/前文预取章数、触发阈值、仅 Wi-Fi、缓存占用、清理缓存等；
- **设置 → 数据与存储**：既有 `Maintenance`/设置页新增分类子页（桌面双栏右内容面板，窄屏独立子页并入返回栈）；包含数据当前位置、Windows 更改位置入口、正文缓存配额、占用明细、清缓存；
- **离线缓存浮层**：沿用 `Overlay::ReaderCache`，不新增 Overlay；按参考图提供“已缓存 N/M 章”、进度条、范围（当前章之后 / 从当前章起 / 全书）、起始章/结束章、缺正文数量、等待/下载中/暂停/失败状态、取消/开始缓存；补充暂停/继续、失败重试、清理章节缓存二次确认；
- **约束**：不新增主导航、Route/页面 ID/global；`app.slint` 保持 ≤760 行（当前 741），新内容拆入 `ReaderCacheSheet`、`ReaderSettingsSheet` 子组件、设置子页组件；业务状态归 App/Feature，Binder 只投影 `ReaderUi`/`MaintenanceUi`/`CacheUi` 等页面模型。

### 8.2 共享投影字段（需同步 `XY-SPEC-003 §2.13.4`）

- 离线缓存：`cache-open`、`cache-total-chapters`、`cache-cached-chapters`、`cache-progress-ratio`、`cache-range-mode`（0 当前章之后 / 1 从当前章起 / 2 全书）、`cache-start-index`、`cache-end-index`、`cache-missing-count`、`cache-waiting/dl/paused/failed` 状态计数、`cache-task-state`（idle/running/pausing/paused/cancelling）、`cache-error`、`cache-can-clear`；
- 回调：`set-cache-range(int)`、`set-cache-bound(start/end)`、`start-cache-task()`、`cancel-cache-task()`、`pause-cache-task()`、`resume-cache-task()`、`retry-failed-cache()`、`clear-chapter-cache()`；
- 阅读设置缓存子页：自动缓存开关、后续/前文预取数、阈值、仅 Wi-Fi、当前占用/配额、清缓存；
- 数据与存储子页：当前数据位置文案、是否可由环境变量锁定、Windows 更改位置/恢复默认/重新扫描占用等回调；Android 仅展示固定位置和未来导出/备份入口；
- 所有文案与状态从真实服务投影；原型中的 `424/1042`、`571/8` 等为演示数据，不得当作真实缓存结果。

### 8.3 原型与规范

- 依据 `XY-DESIGN-006`/`XY-DESIGN-005` 先更新规范，再同步 `ui-prototype-paper-ink-android-v1.html` 与 `ui-prototype-paper-ink-integrated-v1.html`；原型只作交互参考，不是独立设计依据；
- 验收截图需覆盖多断点、空/错/运行/暂停/失败状态；Android 视觉按用户参考图，行为按本计划统一投影。

---

## 9. 平台适配

### 9.1 Windows

- 全局单实例：第二次启动唤醒已有窗口并退出；数据根 `.xingyue.lock` 操作系统文件锁，异常退出自动释放；
- 数据目录指针 `%APPDATA%\XingYueReader\storage.json`；选择新目录前检查锁和可用性；环境变量存在时禁用 UI 修改；
- 进程内工作池；退出停止未完成任务并保留已缓存正文；本地覆盖 8 MiB/本地 TXT 索引按共享策略。

### 9.2 Android 新基线壳

- Android 新壳仍归 `XY-PLAN-010`，UI 技术栈未拍板；本文定义共享层与平台契约，不把旧 `apps/android` 能力当基线证据；
- 数据目录固定应用私有存储；保留未来导出/备份目录入口；目录锁由主进程/前台服务/Worker 共用 `AppScope`；
- SAF：TXT 随机读取探测、复制到私有目录、失败流式降级；持久化 URI 权限；权限失效不删已缓存正文；封面键与清理规则按 §3 项 9；
- 手动批量缓存：前台服务 + 持续通知；通知权限被拒降级为仅前台；进程被杀保留已缓存章节、不恢复队列；自动预取仅前台活跃；
- 新能力必须登记到 `XY-ARCH-009`，未经真机验证保持 ⬜/🟡。

---

## 10. 分阶段实施与核查

> 每一步执行前核对依赖、改动文件与回退点；完成后记录命令、环境、结果和证据到 `XY-IMPL-*`。

### Phase 0：基线与规范闸门

- 动作：记录当前测试、cache/内存/帧时基线；确认 HEAD、schema v11、`app.slint` 行数；确认 M5-4 是否完成并登记路径映射。
- 核查：基线报告包含 `PageCache/StreamCache`、RSS、翻页/滚动/切章 p95、`source_raw` 文件数、缓存条目数/字节、页图副本数；文档闸门 `XY-PLAN-025 v1.1`/`XY-ADR-0019` 与相关规范已同步。
- 退出条件：基线可复现，无未决接口冲突；回退：仅删除新增计划/ADR（不触碰代码）。

### Phase 1：数据根、设置与平台能力

- 动作：实现/接入 `XINGYUE_DATA_DIR` 优先级、平台数据目录指针、目录锁、Windows 单实例；新增 `"cache.settings"` 读写；Android 平台能力登记。
- 核查：指针损坏/目录不可用/被占用不建空库；环境变量锁定 UI；Windows 单实例与锁测试；设置默认/范围/损坏拒绝；无 schema 迁移。
- 退出条件：双端设置与路径行为通过单测/集成测试；回退：关闭新配置路径开关，恢复默认目录（不迁移用户数据）。

### Phase 2：单层正文缓存与一致性

- 动作：`ChapterContentService` 唯一持久化；`MemorySourceCache` 替换生产 `HostSourceCache`；新 `chapter:v3` 键；原子写、哈希/大小校验、自愈、启动后台对账；配额/80% LRU/当前书保护；发现 KV 机会清理；旧键幂等清理。
- 核查：`source_raw` 0 新增；单章单行单 Blob；坏文件回源；刷新失败保留旧正文；配额降低后台清理；清缓存不碰 `cache_entries`/用户表；旧源缓存按 book_id/逻辑键可读。
- 退出条件：数据边界/一致性测试与性能基线通过；回退：保留旧缓存只读回退路径与双读开关（仅回退期），确认无旧写后删除。

### Phase 3：自动/手动缓存与平台后台（已实施共享层/策略契约，2026-12-29，`XY-IMPL-069`）

- 动作：App 队列/优先级/去重/重试；阅读阈值触发；手动批量任务；Windows 工作池；Android 前台服务/通知/权限降级；暂停/取消/恢复；进程退出与恢复口径。
- 核查：任务优先级、同键去重、暂停完成在途、取消不影响自动开关、重试上限、通知拒绝降级、进程被杀保留已缓存；主线程无阻塞。
- 退出条件：排队/并发/失败注入测试通过；回退：关闭手动批量前台服务入口，保留已缓存正文与自动缓存开关。

### Phase 4：换源、删书、目录刷新与书架身份（已实施共享层语义与集成测试，2026-12-29，`XY-IMPL-070`）

- 动作：`SwitchBookSource` 保留 `book_id`/缓存；跨源章节顺序映射读取；手动刷新/重下覆盖；目录刷新按当前源清理；删书清缓存；书架同书名多源共存验证。
- 核查：`XY-DESIGN-006 §4.2` 选项行为默认保留；旧源缓存只读回退且标明来源；手动刷新绕过缓存；删书后无缓存孤儿；`(source_key, book_url)` 唯一不误合并。
- 退出条件：换源/删书/目录刷新集成测试和 UI 验证通过；回退：停止旧源回退读取，仅清当前源缓存（不删除用户数据）。

### Phase 5：几何、位图与内存预算（部分落地，2026-12-29，`XY-IMPL-071`；未关闭）

> **当前进展**：`PageCache` 32 MiB、`StreamCache` 16 MiB、分页位图窗口（原图+相邻 0.5× 缩略页/generation/预算）、几何窗口缓存组件（3 章/模式互斥/16 MiB 软上限；当前章已接入 `TextChapterLayout` 与桌面分页/滚动渲染桥）、本地 TXT 索引缓存（LRU 4 本，已接入 `LocalTxtFileSource`：小文件/非 UTF-8 复用解码文本，UTF-8 流式大文件按章节区间 seek 读取并处理 BOM 偏移）、封面内存 LRU（8 MiB，后台探测文件长度/mtime 后使用版本化内存键）已实现并接入桌面路径；切章/切书/切模式/清缓存清理已接线；分页页图改为 `Arc<Vec<u8>>` 共享且桌面不再经 `PageCache` 二次缓存，滚动视口缓冲复用（稳态缓存+显示帧 2 份），缩略图命中时先展示 0.5× 占位帧并由单次定时器异步升级原图（首次冷页仍同步渲染）。已接入相邻章后台预排（仅已缓存网络章/本地 TXT，优先级下一章>上一章，current±1）与切章输入签名命中复用（桌面渲染后去重调度、离开阅读页/清缓存重置几何）。剩余：Windows/Android 真机内存与性能实测。**退出条件尚未满足**。

- 动作：几何 3 章窗口、当前模式布局互斥、16 MiB 软上限与优先级；分页位图窗口/缩略页/`Arc` 共享/双缓冲；滚动 `StreamCache ≤16 MiB` 与视口复用；切章/切书/退出/清缓存/切模式清理；本地 TXT 索引与封面缩略图。
- 核查：`PageCache ≤32 MiB`、`StreamCache ≤16 MiB`、几何 ≤16 MiB 软上限、页图驻留副本 ≤2、封面 ≤8 MiB；p95 ≤ 基线 1.15×；主线程 ≤16 ms；无几何/位图落盘。
- 退出条件：内存/性能实测与回归通过；回退：恢复旧缓存上限/关闭缩略图预取，但不得恢复几何/位图落盘。

### Phase 6：UI 页面、浮层与原型（代码/原型/文档已落地，`XY-IMPL-072`；未关闭）

- 动作：`ReaderSettings` 缓存子页、设置“数据与存储”子页、离线缓存浮层批次/范围/状态/重试；`ReaderUi`/`MaintenanceUi` 等投影与回调；组件拆分；Windows/Android 原型同步；多断点实测。
- 核查：无新增主导航/Route/页面 ID/global；`app.slint ≤760`；`ui_gate.py` 通过；无伪造成熟状态；空/错/加载/运行/暂停/取消/失败状态齐全；原型与规范同步。
- 退出条件：Windows 与 Android 原型/实现投影验收通过（Android 实机按 PLAN-010）；回退：隐藏新增缓存子页/批量按钮，保留真实清理入口。

### Phase 7：双端验收与文档收口

- 动作：Windows/Android 功能、性能、平台专项验收；更新 `XY-IMPL-*`、索引、README、计划状态与遗留问题。
- 核查：验收门槛逐项有命令/证据；Windows 实机与 Android 真机结果分别记录；未执行项标记未验证；schema 无 `0012+`、`source_raw` 0 新增、`u_gate`/`engine_gate` 通过。
- 退出条件：双端通过后关闭计划；回退：按 Phase 回退未通过部分并在 `XY-IMPL-*` 记录。

---

## 11. 风险与回退

| 风险 | 影响 | 缓解/回退 |
|---|---|---|
| 换源旧缓存与当前源正文不一致 | 显示旧内容/章节错位 | 仅同 `book_id`+逻辑章节键回退并标明来源；手动刷新/重下覆盖；越界拒绝 |
| 章节 ID 随换源重建 | 旧缓存不可达 | 使用 v3 逻辑键；保留 `chapter_id` 仅作溯源；删书按 `book_id` 清理 |
| 配额/清理阻塞 UI | 卡顿/ANR | 全部后台任务；分页/滚动/清缓存主线程 ≤16 ms；证据留档 |
| 几何/位图窗口失控 | 内存膨胀 | 硬窗口 3 章/前后页；软上限 16 MiB；切模式/清缓存强制释放；不落盘 |
| Android 后台/权限限制 | 手动批量任务中断 | 前台服务+通知；权限拒绝仅前台；进程被杀保留已缓存章节、不恢复队列 |
| 数据目录指针损坏/锁冲突 | 启动失败或空库 | 不静默建空库；明确错误与恢复指引；Windows 单实例与 `.xingyue.lock` |
| 规范漂移 | 实现与文档不一致 | 本计划同步 `XY-ADR-0019` 与各规范；阶段验收核对文档清单 |

---

## 12. 文档同步与自查

已同步：`XY-ADR-0019`、`XY-ADR-0000`、`XY-ARCH-008`、`XY-ARCH-009`、`XY-ARCH-010`、`XY-ARCH-011`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-002`、`XY-SPEC-003`、`XY-SPEC-004`、`XY-SPEC-006`、`XY-SPEC-007`、`00-项目文档总索引.md`、`README.md`；原型同步列入 Phase 6。

| 自查项 | 结果 |
|---|---|
| 13 项确认口径全部落入本文 | 是 |
| 不新增 crate/数据库迁移/主导航/Route | 是（`source_key` 复用既有 schema，子页嵌入既有 Route） |
| 缓存键与换源冲突有明确例外 | 是（§4.3/§5） |
| 环境变量规范冲突已处理 | 是（`XINGYUE_DATA_DIR` 生产、`XINGYUE_SLICE_DATA_DIR` 开发） |
| 几何/位图无落盘、窗口外清除 | 是（§7） |
| 预算与验收门槛有实测要求 | 是（§7.3/§10） |
| Windows/Android 双端范围明确 | 是（§3/§9/§10） |
| 未实施/未验证项不写成完成 | 是（状态/Phase 退出条件） |

---

## 13. 修订记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-29 | 初稿：合并 Win 缓存治理与阅读内存优化；待用户确认（已归档） |
| v1.1 | 2026-12-29 | Phase 0/1 实施后更新状态/适用基线与当前路径（`XY-IMPL-067`）；Phase 5 部分落地注记（`XY-IMPL-071`，缓存默认上限/位图窗口/几何与本地 TXT/封面内存组件及部分壳层接线，阶段未关闭）；Phase 2 完成单层正文缓存与一致性（`XY-IMPL-068`，Phase 0–2 已完成、Phase 3–7 待实施）；合并 13 项确认口径并按现行规范核对修订：单层正文缓存与 512 MiB 可调配额、自动/手动缓存、3 章几何/前后缩略位图窗口、换源保留旧缓存与 v3 逻辑键、既有 `source_key` 复用、数据目录/单实例/锁、Android 前台服务与 SAF 降级、两个设置子页与离线缓存浮层、双端验收；补充 Phase 0–7 核查项与回退；`XINGYUE_DATA_DIR` 替代生产环境变量；同步相关规范与 `XY-ADR-0019` |
| v1.1（Phase 3 补充） | 2026-12-29 | Phase 3 共享层实现：`CacheTaskState/CacheRangeMode/CacheJobPriority/CacheTaskSnapshot/select_cache_chapters`、`CacheConnectivityPort/UnknownConnectivity`、`ChapterContentPort::is_cached`；`ChapterCacheService` 队列/优先级/去重/重试上限/暂停取消恢复、阅读阈值自动预取、手动批次与 Host 门面；`xy-reader-platform::background` 平台路由与通知权限降级策略；6 项服务测试与平台/范围测试通过（全 workspace 502 项），`engine_gate`/`ui_gate` 0/0；Android 实际前台服务/通知归 `XY-PLAN-010` 未实现，UI 留 Phase 6；Phase 4–7 待实施 |
| v1.1（Phase 4 补充） | 2026-12-29 | Phase 4 缓存语义落地：换源默认保留正文缓存、仅显式删除缓存选项清理；`ChapterCacheExists` 按逻辑章节键识别旧源回退；`UpdateCatalog` 仅清理当前源失效/变更章节缓存；手动刷新当前章强制绕过并覆盖缓存；删书清 v3 行/Blob 保留图片缓存；新增 2 项 store 缓存边界测试与 5 项 Phase 4 集成测试，全 workspace 509 项通过，`engine_gate`/`ui_gate` 0/0；Phase 5–7 未实施 |
| v1.1（Phase 5 第七批） | 2026-12-29 | 相邻章后台预排与切换命中复用落地：`GeometryCache` 保存进度映射+输入签名；`TextChapterLayout` 预排/命中复用；`ChapterLayoutPort::prelayout_chapter_with_images` 默认兼容；`LoadChapter::prelayout_neighbor` 仅预排已缓存网络章/本地 TXT；`ReaderFeature::begin_neighbor_prelayout` 下一章>上一章；桌面 `reader_page_prelayout` 去重调度、退出/清缓存重置；新增 1 项 text geometry 测试，全 workspace 524 项通过，`engine_gate`/`ui_gate` 0/0；Phase 5 仍待双端实测未关闭 |
| v1.1（Phase 6 实施） | 2026-12-29 | Phase 6A/6B/6C 落地：缓存设置子页（`CacheSettingsFeature` + `ReaderCacheSettings.slint`，`page=6`）、离线缓存底部浮层与批量任务投影/轮询（`ReaderCacheSheet.slint`、`reader_cache_task*.rs`、`preview_chapter_cache_range`）、设置数据与存储子页（`StorageSettingsPanel.slint`、`storage_settings.rs`、`storage_location.rs`，Windows 新空目录/恢复默认/配额/占用/锁因）；`app.slint=757`，`engine_gate`/`ui_gate` 0/0，全 workspace 测试与桌面 check/check --tests 通过；同步 Windows/Android 原型与 `XY-SPEC-003 §2.13.4`；无 GUI 环境多断点真机实测未完成，Phase 6 未关闭 |
