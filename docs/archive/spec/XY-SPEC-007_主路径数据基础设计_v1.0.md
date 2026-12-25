# XY-SPEC-007：主路径数据基础设计 v1.0

> 性质：自下而上的数据基础设计（支撑 A–E 主路径；设计稿，不直接实现代码）
> 输入依据：`XY-ARCH-005 v1.0`（主路径边界）、`XY-SPEC-006 v1.0`（数据库设计）、`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`
> 当前代码基线：`apps/android` / `crates/xy-storage` 已发布迁移 `0001`、`0002`
> 日期：2026-12-24
> 设计状态：边界基线；本文只定数据所有权、可靠性不变量、迁移增量和测试要求

---

## 0. 结论与范围

本轮数据基础只服务 `XY-ARCH-005` 的 A–E 主路径，目标不是一次性落完 `XY-SPEC-006` 全部表，而是保证：

1. **存得住**：书源、书架、目录、进度、订阅、已读/收藏、设置跨重启保留；
2. **写得对**：导入、加入书架、刷新目录、刷新订阅、保存进度都是原子操作，失败不留脏数据；
3. **清不坏**：清缓存只清缓存表/字段，不删用户数据；
4. **迁得动**：既有 `0001/0002` 不回改，新能力只追加迁移；
5. **可恢复**：本地备份包含用户数据、排除缓存，恢复可校验、可回滚；
6. **可测试**：每一条不变量都有仓储/迁移/故障恢复测试。

本轮不设计：

- 首页模块、AI、TTS/配音、BGM、WebDAV、私密书架、系列收纳、批量下载、规则订阅等 P2 数据基础；
- 全部 60+ 张扩展表；
- UI 布局、解析算法、缓存淘汰算法、网络协议细节；
- 不要求把现有 `xy-storage` 一次性重构成 `XY-SPEC-006` 的最终物理结构。

---

## 1. 现有数据基线

依据当前 `crates/xy-storage/src/lib.rs`：

- SQLite，`PRAGMA journal_mode=WAL`、`foreign_keys=ON`、`busy_timeout=5000`；
- `schema_migrations(version, applied_at)` 管理迁移版本；
- `0001_init` 已包含：
  - 书源：`book_sources`（`url` PK，规则 JSON、启停、排序、raw_json）；
  - 书架/目录：`books`（`id` PK，`UNIQUE(source_url, book_url)`）、`chapters`（`PRIMARY KEY(book_id, idx)`）；
  - 缓存：`chapter_cache`（`PRIMARY KEY(book_id, idx)`，正文/图片）；
  - 进度/标记：`read_progress`（`book_id` PK，`chapter_idx`、`chapter_char_offset`、`percent`）、`bookmarks`、`highlights`；
  - 规则/设置：`replace_rules`、`txt_toc_rules`、`http_tts`、`themes`、`app_settings`、`search_history`、`source_variables`、`sync_state`；
- `0002_subscription_stats` 已包含：
  - `feeds`（`url` UNIQUE）、`subscriptions`（`feed_id` PK）、`feed_articles`（`UNIQUE(feed_id, guid)`，含 read/starred/content 字段）。

**基线原则：**

- 已发布的 `0001`、`0002` 只读，不修改其 SQL；
- 新需求通过 `0003+` 增量迁移；
- 现有物理表名/列名允许保留；`XY-SPEC-006` 作为新代码长期语义依据，不要求现在重命名已有表。

---

## 2. 数据基础设施边界

### 2.1 分层安排

```text
Feature
  ↓ 只调用 Core 端口/UseCase
Core 端口（Repository / Port）
  ↓ 由 Data/Storage 实现
Data / Repository 实现
  ↓ 调用 Platform 数据源
Platform SQLite Adapter（连接、迁移、事务）
  ↓
SQLite 文件 / 平台缓存目录
```

职责：

- **Platform/Storage**：连接配置、迁移执行、事务、SQL、表映射；
- **Data/Repository**：领域语义转换、幂等、读写组合、缓存范围；
- **Core**：定义端口和模型，不知道 SQL、表名、文件路径；
- **Feature**：只消费只读模型和命令，不直接写 SQL。

### 2.2 连接与事务约定

- 每个数据库连接初始化时设置：WAL、外键开启、busy timeout；
- 写操作走单写者/串行写通道，避免 SQLite 并发写冲突；
- 事务只包本地原子写，不跨网络；
- 所有迁移在独立事务中执行并记录 `schema_migrations`；
- 失败回滚，不允许“部分成功”的导入/刷新/恢复。

### 2.3 数据分级

| 级别 | 数据 | 处理规则 |
|---|---|---|
| 用户权威 | 书源、书架、目录、进度、书签、高亮、订阅源、已读/收藏、设置 | 可备份；清缓存不得删除 |
| 派生 | 搜索历史、日统计聚合（若新增） | 可重建或有界保留；不等于用户进度 |
| 缓存 | `chapter_cache`、文章正文内容缓存、封面/图片缓存 | 可清理；按范围清理 |
| 敏感 | Cookie、登录态、WebDAV/AI 凭证 | 不走普通配置表；平台安全存储引用 |

---

## 3. 按主路径的数据基础设计

### A. 书源就绪

**权威数据**：`book_sources`（后续可增规范化分组，但本轮沿用 `group_name`）。

**关键不变量：**

1. `url` 唯一；导入以 `url` 做 upsert，重复导入不产生重复源；
2. 单条/批量导入必须先解析校验，再在事务内写入；任一失败项不得留下半条书源；
3. 批量导入允许“部分成功 + 失败明细”，但每条写入必须原子；
4. 重复导入更新规则字段时，保留用户侧的 `enabled`、`enabled_explore`、`sort_order`、`group_name`（除非明确执行覆盖操作）；
5. `raw_json` 仅作为兼容原料保留，业务查询使用结构化列；Legado 原始字段名不进入 Core 模型。

**事务边界**：单条导入 = 解析校验 + upsert 一个事务；批量导入 = 每条独立事务 + 汇总结果。

**测试**：合法/非法 JSON、重复导入幂等、更新规则保留用户启停、批量部分失败不污染已成功条目、重启后可见。

---

### B. 找书加书架

**权威数据**：`books`、`chapters`。

**关键不变量：**

1. `UNIQUE(source_url, book_url)` 保证同一源同一本书只入库一次；加入书架重复调用幂等；
2. 更新目录在一个事务内完成：先解析出完整目录，再写入/更新章节，失败不破坏旧目录；
3. 书籍删除时章节级联删除（现有 FK `ON DELETE CASCADE`）；删除书籍前必须显式确认影响范围；
4. 搜索结果只是派生数据，不直接写 `books`，只有“加入书架”才写权威表；
5. 更新目录不得清空已有阅读进度；章节序号变化时由进度恢复规则处理（见 §4）。

**事务边界**：加入书架（book + 初始 chapters）单事务；更新目录（章节批量 upsert/删除）单事务。

**测试**：重复加入只一条；目录更新失败保留旧目录；删除书籍级联章节；重启后书架和目录可查。

---

### C. 阅读续读

**权威数据**：`read_progress`、`bookmarks`、`highlights`；**缓存**：`chapter_cache`。

**关键不变量：**

1. 一本书一条当前进度，主键 `book_id`；
2. 进度包含章节定位（索引 + 字符偏移）与优先匹配的章节 URL/锚点；**不存页码**；
3. 保存进度是幂等覆盖写，不创建重复记录；写入失败不破坏上次有效进度；
4. `chapter_cache` 可整表或按书清理，清理后 `books`、`chapters`、`read_progress`、`bookmarks`、`highlights` 必须完整；
5. 阅读会话（P1）与进度独立：会话记录时长/字数，失败不得回滚进度；
6. 缓存正文只作为可重新抓取的派生物，不作为章节/进度存在的依据。

**现有缺口与增量设计**：现有 `read_progress` 只有 `chapter_idx/chapter_char_offset/percent`，目录重排后仅靠索引不够稳；建议在 `0003` 增加 `chapter_url`（可空/默认空），恢复时优先按 URL 匹配，再回退索引。

**事务边界**：进度保存单条 upsert；缓存写入独立事务，不与进度写绑定。

**测试**：保存→杀进程→重开恢复；清 `chapter_cache` 后进度/书签仍在；目录重排后按 URL 定位；进度写入失败保留旧值。

---

### D. 订阅阅读

**权威数据**：`feeds`、`subscriptions`、`feed_articles` 中的条目身份与 `read/starred/read_at`；**缓存**：`feed_articles` 的 `content_html/content_text`（可重抓）以及封面。

**关键不变量：**

1. `feeds.url` 唯一；OPML/批量导入按 URL 幂等；
2. `feed_articles` 按 `(feed_id, guid)` 唯一；刷新时对已存在条目只更新元数据/内容，**保留 `read`、`starred`、`read_at`**；
3. 刷新失败保留上次有效条目与已读状态，仅更新 `last_status/last_error`；
4. 已读/收藏写入独立于刷新事务，不被缓存清理删除；
5. 清正文缓存只清 `content_html/content_text`（或未来拆分后的内容缓存），不删除条目行和 `read/starred`；
6. 订阅源删除时其条目按现有 FK 级联删除，必须有用户确认；不能由清缓存触发。

**事务边界**：单源刷新 = 抓取完成后，单事务 upsert 条目并更新 feed 状态；OPML 导入 = 单事务或每源事务 + 汇总；打开条目 = 已读状态单条事务。

**测试**：重复刷新不重复文章；刷新命中已读/收藏不丢；抓取失败保留旧文章；清正文后条目/已读仍在；源删除确认后级联。

---

### E. 基础维护

**权威数据**：`app_settings`、书签/高亮、书源/书籍/订阅数据；**缓存**：`chapter_cache`、文章正文缓存。

**设置设计：**

- `app_settings` 保持 key-value；key 必须有命名空间（如 `reader.*`、`uikit.*`）；
- 值使用 JSON 文本；只存非敏感配置；
- 修改设置单事务 upsert，跨重启保留；
- 设置读取通过 `SettingsRepository`，Feature 不直接读表。

**缓存设计：**

- 缓存清理必须按显式范围执行：`chapter_cache`、文章正文缓存、搜索/封面临时缓存等；
- 清缓存 SQL 禁止涉及 `books`、`chapters`、`read_progress`、`bookmarks`、`highlights`、`book_sources`、`feeds`、`subscriptions`、`feed_articles` 的用户字段；
- 清理前/后做计数/不变量校验，作为测试与诊断依据。

**本地备份设计：**

- 备份格式带 `manifest`：`schema_version`、`exported_at`、`app_version`、包含的数据集合；
- 备份包含用户数据：书源、书架、章节、进度、书签/高亮、订阅源、已读/收藏元数据、设置（非敏感）；
- 备份排除：`chapter_cache`、文章正文内容、封面/图片缓存、敏感凭证；
- 恢复流程：校验 manifest/版本 → 导入到事务/临时库 → 校验关键表 → 原子替换或回滚；恢复前必须确认；
- 导入幂等：按业务唯一键 upsert，不重复造数据；
- 备份文件只引用逻辑 key，不写绝对路径。

**事务边界**：设置写入单条事务；恢复为单个整体事务/临时库原子切换；备份导出为只读快照。

**测试**：设置跨重启；清缓存只清缓存；备份→改数据→恢复找回；损坏/版本不兼容备份拒绝；备份不含缓存/敏感数据。

---

## 4. 增量迁移设计

### 4.1 迁移原则

- `0001`、`0002` 不可修改；
- 新变化只追加迁移，命名 `0003_xxx`、`0004_xxx`；
- 迁移必须可在空库、旧库（v2）上重复验证；
- 大表结构调整使用“新表 + 复制 + 校验 + 替换”，不要随意 destructive 重建；
- 迁移失败回滚，不记录版本。

### 4.2 建议的 `0003`（阅读续读数据基础）

仅包含当前主路径 C 和 P1 统计需要的最小增量：

1. **进度锚点增强**
   - `ALTER TABLE read_progress ADD COLUMN chapter_url TEXT NOT NULL DEFAULT '';`
   - 目的：目录重排后优先按章节 URL 定位，索引仅作回退；不改变旧数据读取。
2. **阅读会话表 `reading_sessions`**
   - 主键 `id TEXT`；
   - 字段：`device_id`、`book_id`（可空，保留删书后的历史）、`book_name`、`book_author`、`chapter_idx`、`started_at`、`ended_at`、`word_count`、`created_at`；
   - 索引：`(device_id, started_at)`、`(book_id, started_at)`；
   - 不强制 FK 到 `books`，避免删书丢阅读历史。
3. **日聚合表 `reading_daily_stats`**
   - 主键 `(device_id, book_key, stat_date)`；
   - 字段：`read_ms`、`read_words`、`first_read_at`、`last_read_at`、`updated_at`；
   - 归属派生数据，可由 `reading_sessions` 重建；重建工具/测试必须存在。

> 说明：若本轮只做 P0 而不上 T34 统计，可只执行第 1 项；`reading_sessions/daily` 留到 T34a 切片时启用同一 `0003` 或追加 `0004`。迁移一旦发布不可回改，建议在切片启动前冻结该迁移内容。

### 4.3 暂不做的迁移

不把现有 `book_sources`、`feeds` 等重命名为 `XY-SPEC-006` 的表结构；不把 `chapter_cache` 立刻搬出 SQLite；不新增 60 张扩展表。上述调整进入后续版本/ADR，当前通过仓储边界和清理范围保证不改坏。

---

## 5. Repository/端口职责设计

| 端口/实现 | 负责 | 不负责 |
|---|---|---|
| `BookSourceRepository` / `BookSourceImportPort` | 书源 CRUD、导入校验/幂等/汇总、分组查询 | UI 提示、网络抓取 |
| `BookRepository` | 书架增删查、加入书架幂等、详情 | 目录抓取、进度 |
| `ChapterRepository` | 目录事务更新、按书查询章节 | 正文渲染 |
| `ReadingProgressRepository` | 进度保存/读取、锚点匹配 | 章节内容、缓存 |
| `ChapterCacheRepository` | 章节正文缓存读写与清理 | 用户进度/书签 |
| `BookmarkRepository` | 书签/高亮 CRUD | 缓存清理 |
| `SubscriptionRepository` | 源/条目/已读/收藏、刷新事务 | XML 解析、网络请求 |
| `FeedFetchPort` | 抓取/解析能力端口 | 数据库写入策略 |
| `SettingsRepository` | 非敏感设置读写、命名空间 | 敏感凭证 |
| `CacheRepository` | 按范围统计/清理缓存 | 删用户数据 |
| `BackupPort` | 本地导出/恢复、manifest 校验 | 远程同步 |
| `ReadingSessionRepository`（P1） | 会话写入、聚合重建 | 进度写回 |

约定：

- Repository 方法对应一个原子业务操作；
- 多 Repository 组合由 UseCase 编排；
- 所有 SQL 留在 `xy-storage`/Platform 实现内部；
- Core/Domain 只依赖端口，不依赖 `rusqlite`/表名。

---

## 6. 可靠性规则汇总

1. **幂等键**：书源 `url`；书籍 `(source_url, book_url)`；章节 `(book_id, idx)`；订阅源 `url`；条目 `(feed_id, guid)`。
2. **upsert 不覆盖用户状态**：书源导入保留启停/分组/排序；订阅刷新保留 read/starred/read_at；目录更新保留进度。
3. **事务分层**：单条写单事务；批量写逐条事务 + 汇总；恢复整体事务/临时库切换。
4. **失败保留旧值**：刷新/更新目录/导入失败时，不删除上次成功的数据。
5. **缓存隔离**：缓存表/缓存字段清理不影响任何用户权威表。
6. **时间与 ID**：时间统一 UTC 毫秒；稳定业务实体优先稳定 ID/业务唯一键；日志类自增 ID 不承载跨设备身份。
7. **路径**：数据库不存平台绝对路径；缓存/封面/备份使用逻辑 key 或相对路径。
8. **安全**：敏感凭证不落普通配置表；日志不打印正文、Cookie、密码。

---

## 7. 测试矩阵

| 范围 | 测试 |
|---|---|
| 迁移 | 空库→v2→v3；v2→v3 升级；重复执行幂等；失败回滚不记版本 |
| A 书源 | 合法/非法/批量导入；重复导入不重复；用户启停被保留；失败无脏数据 |
| B 书架 | 重复加书架幂等；目录更新失败保留旧目录；删书级联章节；重启可查 |
| C 阅读 | 进度跨重启；清 `chapter_cache` 不丢进度；目录重排按 URL 恢复；进度失败保旧值 |
| D 订阅 | 重复刷新不重复；已读/收藏跨刷新保留；抓取失败保留旧条目；清正文不影响已读 |
| E 设置/缓存/备份 | 设置跨重启；清缓存后用户表完整；备份排除缓存；备份恢复往返；坏备份拒绝 |
| 并发/崩溃 | 写事务失败回滚；杀进程后已提交数据存在；单写者无 database locked |

---

## 8. 复核记录

复核时间：2026-12-24  
复核对象：本文与 `XY-ARCH-005 v1.0` 的 A–E 主路径、`XY-SPEC-006 v1.0` 的数据分级、`crates/xy-storage` 现有 0001/0002 迁移。

### 复核结果

1. **主路径覆盖**：A–E 每条主路径都有权威数据、缓存边界、不变量、事务边界和测试要求；
2. **架构一致**：SQL/迁移/连接都留在 Platform/Storage，Feature 只消费端口；用户数据与缓存分离；
3. **现状兼容**：确认不修改 0001/0002，不一次性重构表名；通过 0003 增量补齐进度锚点与阅读会话；
4. **可靠性缺口已处理**：
   - 原 `read_progress` 仅按 `chapter_idx`，目录重排可能漂移 → 设计增加 `chapter_url` 优先匹配；
   - `chapter_cache` 已独立成表，明确清缓存只动缓存表，不触碰用户表；
   - `feed_articles` 正文与已读/收藏同表，明确为“可清正文字段、保留条目行与用户状态”；
   - 书源重复导入/订阅刷新会覆盖用户状态的风险 → 明确 upsert 保留用户字段；
   - 备份未区分缓存与用户数据 → 设计 manifest 与排除清单；
   - 阅读历史在删书后可能丢失 → `reading_sessions` 不强制 FK，保留书名/作者快照；
5. **未越界**：未引入 P2（AI/TTS/WebDAV/首页模块等）的数据设计；未重写全部数据库文档表；
6. **待决事项**：
   - `reading_sessions` 是否在 T34a 前与 `read_progress.chapter_url` 合并进同一个 `0003`，需在迁移冻结前确认；
   - 删除书籍是否保留书签/高亮快照（当前仍按现有 FK 级联），如要跨书保留，另立 ADR 与后续迁移。

复核结论：**通过，作为后续数据层实现与迁移的基线。**

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 建立 A–E 主路径数据基础设计：数据归属、不变量、事务、缓存隔离、0003 增量迁移、备份与测试矩阵；完成复核 |