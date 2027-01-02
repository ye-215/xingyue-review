# XY-SPEC-007：主路径数据基础设计 v2.2
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


> 性质：自下而上的主路径数据基础设计（清洁设计稿，不迁就现有代码/数据库实现）
> 依据：`XY-ARCH-005 v1.2`（主路径边界）、`XY-ARCH-003 v1.1`（结构体系）、`XY-ARCH-004 v1.0`（多平台分档）、`XY-ENG-001 v1.0`（代码与命名规范）、`XY-SPEC-006 v1.0`（数据库设计）、`XY-DESIGN-004 v1.2`（页面主路径）
> 日期：2026-12-24（2027-01-02 按 `XY-ADR-0026` 补充媒体进度与迁移边界）
> 同步文档：`XY-SPEC-003 v1.3`、`XY-PLAN-006 v1.0`、`XY-ADR-0026`、`XY-PLAN-040`
> 状态：设计基线；取代因现有代码/表结构受限的 v1.0（已归档）

---

## 0. 设计声明

本文只依据**架构标准、命名规范、主路径边界和逻辑数据库设计**推导，不引用、不迁就任何现有表名、迁移号、模块结构或实现细节。后续落地时若与历史实现冲突，以本文与 `XY-ARCH-005 / XY-SPEC-006 / XY-ENG-001` 为准，通过版本化迁移与 Adapter 处理兼容。

目标：

1. 只为 `XY-ARCH-005` 的 A–E 主路径建立最小但可靠的数据基础；
2. 保证用户权威数据、派生数据、缓存、敏感数据边界清晰；
3. 保证导入、加入书架、更新目录、保存进度、刷新订阅、恢复备份都具备原子性与幂等性；
4. 遵循分层：**Core 定端口/模型，Data 定仓储/SSOT/缓存策略，Platform 实现 SQLite/文件/网络**；
5. 迁移版本化、跨平台共享 schema 语义，不依赖 destructive fallback。

本轮不设计 P2 扩展域（AI、TTS/配音、BGM、WebDAV、首页模块、私密书架、系列收纳、批量下载、规则订阅等），也不设计页面视觉、算法和具体函数签名。

---

## 1. 数据基础在架构中的位置

```text
App Host
  └─ Feature（页面/UiState）
       └─ Core（领域模型 / UseCase / Repository与数据源端口）
            └─ Data（Repository实现 / SSOT / 缓存与离线策略）
                 └─ Platform（SQLite驱动 / 文件存储 / 网络）
```

归属规则：

| 层 | 数据职责 | 禁止 |
|---|---|---|
| Core | 定义领域模型、数据不变量、Repository/Query 端口 | 依赖 SQL、表名、文件路径、平台 API |
| Data | 实现仓储、事务编排、幂等、缓存/备份策略、DTO ↔ 领域模型映射 | 依赖 Feature/UI；把 Entity 泄漏给 Core/UI |
| Platform | SQLite 连接、迁移执行、SQL 读写、文件/Cache 目录、系统安全存储 | 写业务规则；决定数据优先级/清理范围 |
| Feature | 消费领域模型与只读视图，提交命令 | 直接 SQL、直接文件/网络、持有 DB Entity |

统一数据库原则：

- 引擎采用 SQLite（WAL、外键开启、合理 busy timeout）；其他平台以同一 schema 语义适配；
- 单写者或串行写队列，事务只包本地原子写，不跨网络；
- 跨平台共享表语义、约束、迁移版本与导入导出格式；
- 大对象（章节正文、封面、音频/视频）不进入结构化表核心列，由 Platform 文件缓存承载，DB 存逻辑 key 与元数据。

---

## 2. 统一数据规范

### 2.1 命名与类型

| 项目 | 规范 |
|---|---|
| 表名 | `snake_case`、复数：`book_sources`、`subscription_articles` |
| 列名 | `snake_case`；外键 `<entity>_id`；主键 `id` |
| 布尔 | `INTEGER 0/1`，列名 `is_/has_/can_` |
| 时间 | `INTEGER`，UTC epoch ms，列名 `*_at`；仅日统计使用 `stat_date TEXT 'YYYY-MM-DD'` |
| JSON | `TEXT`，列名 `*_json`，仅存规则/变量/样式/锚点等不可查询载荷 |
| 枚举 | 新表使用稳定 `TEXT` 代码，如 `text/audio/comic/video/file` |
| 索引 | `idx_<table>_<purpose>`；唯一 `uq_<table>_<columns>` |
| 迁移 | 递增、不可修改：`0001_<action>`；已发布迁移不回改 |

### 2.2 ID 与业务唯一键

- 所有领域实体使用稳定 `TEXT` ID（UUIDv7/ULID），由创建方生成，支持跨设备同步和幂等导入；
- 同时保留业务唯一键用于去重：书源 `source_url`、书籍 `(source_key, book_url)`、章节 `(book_id, chapter_index)`、订阅源 `source_url`、条目 `(source_id, article_key)`；
- 不把 URL/标题/时间戳直接当主键；外部 Legado 字段只出现在导入导出 Adapter，不进入 Core 模型。

### 2.3 数据分级

| 等级 | 数据 | 规则 |
|---|---|---|
| 用户权威 | 书源、书架、目录、进度、书签/高亮、订阅源、已读/收藏、设置 | 必须持久化；可备份；清缓存绝不删除 |
| 派生 | 搜索历史、阅读统计聚合、发现/搜索结果 | 可重建或有界保留；不替代用户数据 |
| 缓存 | 章节正文缓存、文章正文缓存、封面/图片缓存、搜索结果缓存 | 按范围清理；不含用户状态 |
| 敏感 | Cookie、登录态、WebDAV/AI 凭证 | 平台安全存储/加密；不进入普通配置表或备份明文 |

---

## 3. 主路径对应的数据域

| 主路径 | 主要数据域 | 权威表 | 缓存/派生 | 说明 |
|---|---|---|---|---|
| A 书源就绪 | Source | `book_sources`、`book_source_groups`、`book_source_group_members` | 源测试响应缓存 | 导入/启用/分组 |
| B 找书加书架 | Library / Search | `books`、`chapters`、`book_groups`、`book_group_members`、`book_series` | `search_result_cache`（可选派生） | 搜索/详情只读，加入书架才写权威表 |
| C 阅读续读 | Reader / Library | `read_progress`、`books`、`chapters`、`bookmarks`、`book_marks` | `content_cache_entries` + 文件缓存 | 进度独立于书籍元数据与正文缓存 |
| D 订阅阅读 | Subscription | `subscription_sources`、`subscription_articles`、`feed_read_records`、`feed_stars`、`media_progress`（媒体播放实施时新增） | 文章正文缓存、封面缓存 | 刷新不覆盖已读/收藏；`read_progress` 保持百分比，精确媒体位置存 `media_progress` |
| E 基础维护 | Settings / Cache / Backup | `app_settings`、`book_sources`、`books`、`read_progress` 等 | `cache_entries`、`content_cache_entries` | 设置持久化、缓存隔离、本地备份恢复 |
| P1 统计（C 的支撑） | Statistics | `reading_sessions`、`reading_book_totals`、`reading_daily_stats` | 汇总可重建 | 会话明细权威，汇总表可持续重建 |

---

## 4. 逻辑表设计

### 4.1 Source 域（A）

#### `book_sources`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `id` | TEXT | PK |
| `source_url` | TEXT | NOT NULL，唯一 |
| `name` | TEXT | NOT NULL DEFAULT '' |
| `source_type` | TEXT | NOT NULL DEFAULT 'text'：`text/audio/comic/video/file` |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1，CHECK 0/1 |
| `is_explore_enabled` | INTEGER | NOT NULL DEFAULT 1 |
| `manual_order` | INTEGER | NOT NULL DEFAULT 0 |
| `weight` | INTEGER | NOT NULL DEFAULT 0 |
| `respond_time_ms` | INTEGER | NOT NULL DEFAULT 0 |
| `last_update_at` | INTEGER | NOT NULL DEFAULT 0 |
| `book_url_pattern` | TEXT | NULL/可空 |
| `explore_url`、`search_url` | TEXT | 默认 '' |
| `rule_explore_json`、`rule_search_json`、`rule_book_info_json`、`rule_toc_json`、`rule_content_json`、`rule_review_json` | TEXT | 规则载荷 |
| `header_json`、`extra_json` | TEXT | 请求头/扩展元数据 |
| `js_lib`、`login_url`、`login_ui`、`login_check_js`、`cover_decode_js` | TEXT | 兼容能力字段 |
| `is_cookie_jar_enabled` | INTEGER | NOT NULL DEFAULT 0 |
| `concurrent_rate` | INTEGER（M5-0 结论：保留迁移 `0001` 的 `INTEGER`、模型 `Option<i64>` 与 `int_field` 导入现状；逻辑稿 `TEXT` 仅为目标记录；1.0 全程 schema v11、不做 `0012+` 类型迁移；未来统一或支持字符串并发率另立 ADR/计划） | NULL/可空（`XY-PLAN-013 §12.2 缺3` 结论） |
| `comment`、`variable_comment` | TEXT | 说明 |
| `created_at`、`updated_at` | INTEGER | NOT NULL |

索引：`uq_book_sources_source_url (source_url)`、`idx_book_sources_enabled_order (is_enabled, manual_order)`。

#### `book_source_groups` / `book_source_group_members`

- `book_source_groups`：`id TEXT PK`、`name TEXT NOT NULL UNIQUE`、`sort_order INTEGER`、`is_enabled INTEGER`、`created_at`、`updated_at`；
- `book_source_group_members`：复合 PK `(source_id, group_id)`，FK 均 `ON DELETE CASCADE`；
- 导入导出 Adapter 负责与 Legado 逗号分隔 `bookSourceGroup` 互转。

### 4.2 Library 域（B/C）

#### `book_groups`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `id` | TEXT | PK |
| `group_code` | TEXT | NULL，系统分组稳定代码：`all/local/text/audio/video/comic/reading/unread/finished` 等；用户分组为空 |
| `name` | TEXT | NOT NULL |
| `cover_key` | TEXT | 逻辑 key，不存绝对路径 |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 |
| `is_visible` | INTEGER | NOT NULL DEFAULT 1 |
| `is_builtin` | INTEGER | NOT NULL DEFAULT 0 |
| `is_private` | INTEGER | NOT NULL DEFAULT 0 |
| `created_at`、`updated_at` | INTEGER | NOT NULL |

唯一：`uq_book_groups_group_code (group_code)`（仅非空系统组有效；SQLite 部分唯一索引）。

**实现口径（VS-17）**：内置「全部」「默认」为虚拟只读汇总（`BookGroupSummary`，`group_code="all"/"default"`，`id=None`），**不 seed 数据库行**；自定义分组存真实行。历史迁移 `0011_normalize_book_groups.sql` 将 `trim(name) IN ('全部','默认') OR trim(name)='' OR length(trim(name))>12` 的真实行改名为 `'旧分组-' || substr(id,1,8)` 并保留成员关系（不删成员/不删书）；`ensure_group` 与分组写用例拒绝保留名/空名/超 12 字/重名。

#### `book_group_members`

复合 PK `(book_id, group_id)`；FK `book_id → books ON DELETE CASCADE`、`group_id → book_groups ON DELETE CASCADE`；`sort_order INTEGER NOT NULL DEFAULT 0`。

#### `book_series`

`id TEXT PK`、`name TEXT NOT NULL UNIQUE`、`cover_key TEXT`、`created_at`、`updated_at`。

#### `books`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `id` | TEXT | PK |
| `source_id` | TEXT | NULL，FK `book_sources(id) ON DELETE SET NULL` |
| `source_key` | TEXT | NOT NULL DEFAULT ''；来源指纹（源 URL 或 `local`） |
| `source_name` | TEXT | NOT NULL DEFAULT '' |
| `book_url`、`toc_url` | TEXT | NOT NULL |
| `name` | TEXT | NOT NULL |
| `author` | TEXT | NOT NULL DEFAULT '' |
| `kind` | TEXT | NULL |
| `custom_tags` | TEXT | NOT NULL DEFAULT '' |
| `series_id` | TEXT | NULL，FK `book_series(id) ON DELETE SET NULL` |
| `series_order` | INTEGER | NOT NULL DEFAULT 0 |
| `cover_url`、`custom_cover_key` | TEXT | 封面 URL/用户封面逻辑 key |
| `intro`、`custom_intro`、`list_intro`、`remark`、`charset` | TEXT | 简介/备注/字符集 |
| `book_type` | TEXT | NOT NULL DEFAULT 'text' |
| `is_private`、`is_update_enabled`、`disable_read_record` | INTEGER | 0/1 |
| `latest_chapter_title` | TEXT | NULL |
| `latest_chapter_at`、`last_checked_at` | INTEGER | 默认 0 |
| `last_check_count`、`total_chapter_count` | INTEGER | 默认 0 |
| `word_count` | TEXT | 原始字数文本 |
| `manual_order`、`source_order` | INTEGER | 默认 0 |
| `variable_json`、`read_config_json` | TEXT | 规则变量/阅读设置覆盖 |
| `sync_time` | INTEGER | 默认 0 |
| `created_at`、`updated_at` | INTEGER | NOT NULL |

唯一：`uq_books_source_key_book_url (source_key, book_url)`；索引 `idx_books_name_author (name, author)`、`idx_books_series (series_id, series_order)`、`idx_books_manual_order (manual_order, source_order)`。

**`books.manual_order` 值域（VS-17）**：`BOOK_PIN_BASE = 1_000_000_000_000` 为普通手动排序值域（`1..=BOOK_PIN_BASE-1`，拖拽写 `BOOK_PIN_BASE-1-index`）与置顶/旧版毫秒置顶值（`>= BOOK_PIN_BASE`）分界；`0` 表示未手动排序。置顶判定统一 `>= BOOK_PIN_BASE`；`set_book_pinned(true)` 同事务取当前 max 后写 `max(BOOK_PIN_BASE, max+1)`，`false` 写 0 且不改 `updated_at`；排序统一 `manual_order DESC, updated_at DESC, name ASC, id ASC`。

#### `chapters`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `id` | TEXT | PK |
| `book_id` | TEXT | NOT NULL，FK `books(id) ON DELETE CASCADE` |
| `chapter_index` | INTEGER | NOT NULL，从 0 开始 |
| `url` | TEXT | NOT NULL DEFAULT '' |
| `title` | TEXT | NOT NULL DEFAULT '' |
| `is_volume` | INTEGER | 0/1 |
| `toc_level` | INTEGER | 默认 0 |
| `base_url` | TEXT | 默认 '' |
| `resource_url` | TEXT | NULL |
| `is_vip`、`is_paid` | INTEGER | 0/1 |
| `tag`、`word_count` | TEXT | 原始信息 |
| `start_offset`、`end_offset` | INTEGER | 本地文件定位 |
| `start_fragment_id`、`end_fragment_id` | TEXT | EPUB 定位 |
| `variable_json` | TEXT | 变量 |
| `review_image_url` | TEXT | NULL |
| `created_at`、`updated_at` | INTEGER | NOT NULL |

约束：`uq_chapters_book_index (book_id, chapter_index)`；`uq_chapters_book_url (book_id, url) WHERE url <> ''`（部分唯一索引）；索引 `idx_chapters_book_id (book_id)`。

#### `read_progress`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `book_id` | TEXT | PK，FK `books(id) ON DELETE CASCADE` |
| `chapter_id` | TEXT | NULL，FK `chapters(id) ON DELETE SET NULL` |
| `chapter_url` | TEXT | NOT NULL DEFAULT ''；目录重排后优先按 URL 定位 |
| `chapter_index` | INTEGER | NOT NULL DEFAULT 0 |
| `chapter_offset` | INTEGER | NOT NULL DEFAULT 0；字符偏移，不存页码 |
| `chapter_title` | TEXT | NOT NULL DEFAULT '' |
| `device_id` | TEXT | NOT NULL DEFAULT '' |
| `updated_at` | INTEGER | NOT NULL |

规则：进度保存为覆盖写；读取时优先用 `chapter_id/chapter_url` 匹配最新目录，匹配不到才回退 `chapter_index`；偏移 clamp 到章节长度。

#### `local_book_files`

本地 TXT 书文件映射（VS-13 落地）：记录原文件路径、编码与字节长度，章节正文按 `chapters.url` 中的字节区间按需读取；删书时级联删除映射，不删除用户原文件。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `book_id` | TEXT | PK，FK `books(id) ON DELETE CASCADE` | 一本书一条 |
| `file_path` | TEXT | NOT NULL | 本地 TXT 原始路径 |
| `encoding` | TEXT | NOT NULL DEFAULT 'UTF-8' | 导入时识别的编码 |
| `file_len` | INTEGER | NOT NULL DEFAULT 0 | 原文件字节长度 |
| `created_at`、`updated_at` | INTEGER | NOT NULL | UTC ms |

#### `bookmarks` / `book_marks`

- `bookmarks`：`id TEXT PK`、`book_id`（FK CASCADE）、`book_name/book_author` 快照、`chapter_id`、`chapter_index`、`chapter_offset`、`chapter_title`、`excerpt`、`note`、`created_at`、`updated_at`；
- `book_marks`：`id TEXT PK`、`book_id`、快照、`anchor_json`、`style_json`、`note`、`is_enabled`、时间戳；
- 仅作为阅读辅助数据，不参与正文缓存清理。

### 4.3 Search / Explore（B）

- `search_keywords`：`id TEXT PK`、`word TEXT UNIQUE`、`usage_count`、`last_used_at`；
- `search_content_history`：`id TEXT PK`、`book_id`（可空 FK SET NULL）、`book_name`、`book_author`、`query`、`searched_at`，唯一 `(book_id, query)`；
- `search_result_cache`：可选派生缓存，可随时重建，不入用户备份；
- Explore 入口/分类/书单是书源规则派生结果，不单独建权威表；需要本地缓存时放 `cache_entries`。

### 4.4 Subscription 域（D）

#### `subscription_sources`

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `source_url` | TEXT NOT NULL UNIQUE | 订阅地址 |
| `name` | TEXT NOT NULL | 名称 |
| `icon_url` | TEXT | 图标 URL/逻辑 key |
| `group_names_json` | TEXT | 组名数组（导入导出转回逗号字符串） |
| `kind` | TEXT NOT NULL DEFAULT 'article' | `article/audio/video/comic` |
| `is_enabled` | INTEGER NOT NULL DEFAULT 1 | |
| `is_single_url` | INTEGER NOT NULL DEFAULT 0 | |
| `rule_config_json`、`web_config_json`、`header_json` | TEXT | 规则/Web/请求头 |
| `js_lib`、`login_url`、`login_ui`、`login_check_js`、`cover_decode_js` | TEXT | 兼容能力字段 |
| `is_cookie_jar_enabled` | INTEGER NOT NULL DEFAULT 0 | |
| `concurrent_rate` | TEXT（M5-0 结论：保留迁移 `0005` 的 TEXT；解析函数识别 `N/ms` 与纯毫秒；当前无新基线模型使用，1.0 不做 `0012+` 迁移；未来统一另立 ADR/计划） | |
| `article_style` | INTEGER NOT NULL DEFAULT 0 | |
| `last_update_at` | INTEGER NOT NULL DEFAULT 0 | |
| `last_update_status`、`last_update_error` | TEXT | 最近刷新结果 |
| `manual_order` | INTEGER NOT NULL DEFAULT 0 | |
| `created_at`、`updated_at` | INTEGER NOT NULL | |

#### `subscription_articles`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `id` | TEXT PK | |
| `source_id` | TEXT NOT NULL FK `subscription_sources(id) ON DELETE CASCADE` | |
| `article_key` | TEXT NOT NULL | 源内稳定键 |
| `link`、`sort_key`、`title`、`summary` | TEXT | 条目基础信息 |
| `content`、`content_key` | TEXT | 正文文本/外部缓存 key（两者可一为空） |
| `content_type` | TEXT NOT NULL DEFAULT 'article' | `article/image/audio/video/comic` |
| `cover_url`、`media_url` | TEXT | 封面/媒体地址 |
| `pub_date` | TEXT | 源发布时间文本 |
| `published_at` | INTEGER NULL | 归一化时间 |
| `fetched_at`、`updated_at` | INTEGER NOT NULL | |
| `group_name` | TEXT | 条目分组 |
| `variable_json` | TEXT | 变量 |
| `is_read` | INTEGER NOT NULL DEFAULT 0 | 当前状态（历史另存 `feed_read_records`） |
| `read_progress` | INTEGER NOT NULL DEFAULT 0 | 条目进度：0–100 百分比（所有 `content_type` 统一；不按视频/音频改为毫秒） |

唯一：`uq_subscription_articles_source_key (source_id, article_key)`；索引 `(source_id, published_at DESC)`、`(source_id, is_read)`。

#### `feed_read_records`

复合 PK `(device_id, source_id, article_key)`；字段：`article_id`（可空）、`title`、`link`、`content_type`、`read_at`、`read_progress`、`pub_date`。删除文章缓存/条目后仍保留阅读历史。`feed_read_records.read_progress` 与条目进度同语义，保持 0–100 百分比；不存毫秒。

#### `media_progress`

| 列 | 类型 | 约束/说明 |
|---|---|---|
| `article_id` | TEXT | PK；FK `subscription_articles(id) ON DELETE CASCADE` |
| `position_ms` | INTEGER | NOT NULL DEFAULT 0，CHECK `>= 0` |
| `duration_ms` | INTEGER | NOT NULL DEFAULT 0，CHECK `>= 0` |
| `updated_at` | INTEGER | NOT NULL（UTC epoch ms） |

约束与语义：

- 保存精确媒体播放位置与时长，供视频/后续音频播放器恢复进度；
- `subscription_articles.read_progress` 保持 0–100 百分比；保存播放进度时在同一事务内计算并写入百分比与 `is_read`，避免百分比与毫秒混用；
- 百分比公式：`duration_ms > 0 ? clamp(position_ms * 100 / duration_ms, 0, 100) : 0`；
- 无精确记录时允许按旧百分比回退；`media_progress` 属于用户进度数据，纳入备份；
- 该表由 `0012_create_media_progress.sql` 在媒体播放实施阶段新增，当前 schema 仍为 v11。

#### `feed_stars`

`id TEXT PK`、`source_id TEXT`、`article_key TEXT`、`title`、`link`、`summary`、`content`、`cover_url`、`media_url`、`content_type`、`group_name`、`starred_at`、`variable_json`；唯一 `(source_id, article_key)`。

### 4.5 Statistics（P1，C 的支撑）

#### `reading_sessions`

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | 稳定 ID |
| `device_id` | TEXT NOT NULL DEFAULT '' | 设备 |
| `book_id` | TEXT NULL | 可空，删书后保留历史 |
| `book_key` | TEXT NOT NULL | 作品级统计键 |
| `book_name`、`book_author` | TEXT NOT NULL DEFAULT '' | 快照 |
| `chapter_index` | INTEGER | 会话所在章节 |
| `start_at`、`end_at` | INTEGER NOT NULL | UTC ms |
| `word_count` | INTEGER NOT NULL DEFAULT 0 | 阅读字数 |
| `created_at` | INTEGER NOT NULL | |

索引：`(device_id, start_at)`、`(book_key, start_at)`。

#### `reading_book_totals` / `reading_daily_stats`

- `reading_book_totals`：PK `(device_id, book_key)`；`book_id`、`book_name`、`book_author`、`total_read_ms`、`last_read_at`、`updated_at`；由 sessions 重建；
- `reading_daily_stats`：PK `(device_id, book_key, stat_date)`；`read_ms`、`read_words`、`first_read_at`、`last_read_at`、`updated_at`；派生表，可按 sessions 重建。VS-20 实现口径：`stat_date` 按会话 `start_at` 的本地日期由 `LocalDateProvider` 计算（不用 SQL `unixepoch`/`localtime`），`read_words=SUM(word_count)`、`first_read_at=MIN(start_at)`、`last_read_at=MAX(end_at)`、`updated_at=MAX(created_at)`，全量重建替换旧 UTC 行；`app_settings["stats.local_date_offset_min"]` 为偏移重算标记（缺失/损坏/越界/变更触发重算，失败保留旧标记），无新列/迁移（schema v11）。

### 4.6 Settings / Cache（E）

#### `app_settings`

`key TEXT PK`（命名空间前缀，如 `reader.font_size`）、`value_json TEXT NOT NULL`、`updated_at INTEGER NOT NULL`。只存非敏感配置。VS-19 起实际命名空间 key：`"reader.settings"`（`ReaderSettings`，阅读设置）与 `"appearance.settings"`（`AppearanceSettings`，JSON `version=1`，应用外观基础设置）；VS-20 起：`"reading.goal"`（`ReadingGoal`，JSON `version=1`，两项 `null`/清除写 `"null"`）与 `"stats.local_date_offset_min"`（本地偏移分钟 JSON，重算标记）；`XY-PLAN-025 v1.1` 起（待实施）：`"cache.settings"`（缓存设置 JSON `version=1`：配额 512 MiB/256–4096、后续预取 3/0–5、前文预取 1/0–5、阈值 70/50–95、自动缓存开、仅 Wi-Fi 默认关）；各 key 独立读写、互不覆盖，缺失/清除按默认、损坏/非法返回错误不静默覆盖；数据目录指针属于启动配置，存平台配置（Windows `%APPDATA%\XingYueReader\storage.json`、Android 应用私有配置），不存本表、不进业务备份；`app_settings` 整表进入备份/恢复；无 schema 变更（仍 v11）。

#### `cache_entries`

`key TEXT PK`、`value TEXT`、`expires_at INTEGER NOT NULL DEFAULT 0`、`created_at INTEGER NOT NULL`、`last_accessed_at INTEGER NOT NULL`。

#### `content_cache_entries`

| 列 | 类型 | 约束 |
|---|---|---|
| `cache_key` | TEXT PK | 内容逻辑 key |
| `kind` | TEXT NOT NULL | `chapter/image/audio/video/article` |
| `book_id`、`chapter_id`、`source_id`、`article_id` | TEXT NULL | 关联定位 |
| `relative_path` | TEXT NOT NULL | 相对缓存目录路径 |
| `content_hash`、`etag` | TEXT | 校验/条件请求 |
| `byte_size` | INTEGER NOT NULL DEFAULT 0 | |
| `fetched_at`、`last_accessed_at` | INTEGER NOT NULL | |
| `expires_at` | INTEGER NOT NULL DEFAULT 0 | 0 表示不过期 |

> 诊断报告不建权威表：`DiagnosticsPort` 只读聚合计数并把纯文本报告写入 `cache/diagnostics`，不进备份数据集、不改用户表（VS-15）。

`sync_servers`、`sync_state` 属于备份/同步域（P1/P2），本轮仅预留边界：不在普通表存明文凭证，使用平台安全存储引用；本轮不建 WebDAV 表也可。

---

## 5. 主路径不变量与事务

### A 书源就绪

- 导入先全量/逐条解析校验，再写库；无效条目不产生半条书源；
- 按 `source_url` upsert：更新规则字段，但保留用户侧 `is_enabled`、`is_explore_enabled`、`manual_order`、分组关系；
- 批量导入允许部分成功并返回失败明细，但每条写入原子；
- 事务：单条导入单事务；批量逐条事务 + 汇总。

### B 找书加书架

- 搜索结果只读/派生；只有加入书架写入 `books` 与初始 `chapters`；
- `(source_key, book_url)` 唯一，重复加入幂等；
- 更新目录：解析完整后单事务 upsert/删除章节；失败保留旧目录；
- 更新目录不清空 `read_progress`；已有进度由章节 ID/URL 重新关联。

### C 阅读续读

- `read_progress` 只保存当前状态，幂等覆盖；写失败保留上次有效值；
- 进度坐标是章节锚点（章节身份 + 字符偏移），不是页码；
- 恢复顺序：`chapter_id` → `chapter_url` → `chapter_index` → clamp offset；
- 正文缓存是派生数据：清理 `content_cache_entries` 和文件缓存后，进度、书签、目录仍在；`XY-PLAN-025 v1.1` 起（待实施）章节正文缓存单层由 `ChapterContentService` 持久化，键为 `chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`（首版逻辑键为章节序号）；删书清该书正文缓存；换源保留正文缓存，允许同 `book_id` 按逻辑章节键只读回退旧源缓存并标明来源，手动刷新/重新下载覆盖；目录刷新只清当前源失效章节；不新增表/列/迁移；
- 保存进度和写缓存分离事务；保存进度不依赖网络。

### D 订阅阅读

- `subscription_sources.source_url` 唯一；OPML/批量导入按 URL 幂等；
- `(source_id, article_key)` 唯一；刷新 upsert 条目时保留 `is_read`、`read_progress`、已读记录与收藏；
- 刷新失败保留上次有效条目，更新失败状态与错误信息；
- 清文章正文缓存只清 `content`/`content_key` 或缓存文件，不删条目、已读记录、收藏；
- 事务：抓取在事务外完成，结果写入单源事务；已读/收藏各自原子写。

### E 设置/缓存/备份

- `app_settings` 只存非敏感配置；敏感信息走平台安全存储，不写入普通表或备份；
- 缓存清理按显式 scope（`chapter`、`article-content`、`image`、`search`）执行，禁止涉及用户表；
- 备份 manifest 至少包含：`schema_version`、`exported_at`、`app_version`、数据集清单；
- 备份包含用户权威数据，不含缓存/敏感凭证/正文缓存；
- 恢复：校验 manifest 与版本 → 导入到临时库或单事务 → 校验关键不变量 → 原子替换/回滚；恢复前确认；
- 导入幂等：按 §2.2 业务唯一键 upsert；
- 导出/备份不写绝对路径。

---

## 6. 数据基础端口（Core 定义，Data 实现）

| 端口 | 归属域 | 能力边界 |
|---|---|---|
| `BookSourceRepository` | Source | 书源 CRUD、启停、分组、按条件查询 |
| `BookSourceImportPort` | Source | 兼容 JSON 导入预检、幂等导入、结果摘要 |
| `BookRepository` | Library | 书架查询、加入书架（幂等）、移除、详情读模型；置顶 `set_book_pinned`（同事务 max，取消写 0 不改 `updated_at`）、单事务重排 `set_books_manual_order`、单事务级联 `delete_books`（VS-17） |
| `BookGroupRepository` | Library | 分组 CRUD、重排、删除、批量移动、归属查询；虚拟「全部/默认」汇总 `list_group_summaries`；名称 ≤12 字/拒绝保留名/空名/重名（VS-17 落地） |
| `ChapterRepository` | Library | 目录查询、目录整体替换/更新 |
| `BookmarkRepository` | Library/Reader | 书签切换、列表、跳转定位、删除及目录替换后的重定位 |
| `LocalBookFileRepository` | Library | 本地书文件映射保存/查询 |
| `LocalTxtParserPort` | Library/Platform | 本地 TXT 读取、编码识别、按目录规则分章与全文兜底 |
| `ReadingProgressRepository` | Reader | 当前进度读写、按锚点/URL 匹配 |
| `ChapterContentPort` | Reader | 正文读取（缓存 → 来源适配） |
| `ChapterLayoutPort` | Reader/Platform | 章节排版/分页布局 |
| `ChapterTextFilterPort` | Reader/Data | 替换净化过滤（标题/正文，原始缓存不改写） |
| `ContentCacheRepository` | Cache | 内容缓存元数据与按范围清理 |
| `BookDiscoveryPort` | Search/Explore | 实际找书端口：搜索、详情、URL 解析/加入书架 |
| `SearchRepository` | Search | 搜索历史、搜索能力边界（规划中） |
| `ExploreRepository` | Explore | 发现入口、分类与书单读模型（VS-16 落地） |
| `SubscriptionRepository` | Subscription | 订阅源/条目/已读/收藏、刷新结果落库 |
| `FeedFetchPort` | Subscription | 网络抓取与 XML 解析能力端口 |
| `ArticleContentPort` | Subscription | 条目正文加载/缓存策略 |
| `MediaResolvePort` | Subscription/Media | 订阅视频媒体解析：`ruleContent` 结果/标准 RSS 媒体字段 → `MediaDescriptor`；由引擎/组合根注入，端口不暴露 HTTP/平台类型（`XY-ADR-0026`） |
| `MediaProgressRepository` | Subscription/Media | `media_progress` 精确位置/时长读写；与 `subscription_articles.read_progress` 百分比、`is_read` 在同一事务更新（媒体播放实施时新增） |
| `ReadingSessionRepository` | Statistics | 阅读会话写入、汇总重建；VS-20 增 `load_daily_totals(device_id, stat_date)`（无记录全 0，`book_count=COUNT(DISTINCT book_key)`）与 `list_existing_book_totals(device_id, limit)`（先过滤已删书再截断） |
| `SettingsRepository` | Settings | 非敏感设置读写；VS-19 起含 `load_appearance/save_appearance`（`"appearance.settings"`，与 `"reader.settings"` 隔离；缺省默认、损坏/非法拒绝）；VS-20 起含 `load_reading_goal/save_reading_goal`（`"reading.goal"`）与 `load_stats_local_date_offset_min/save_stats_local_date_offset_min`（`"stats.local_date_offset_min"`，缺失/损坏/越界返回 `None` 触发重算）；`XY-PLAN-025 v1.1` 起（待实施）增 `load_cache_settings/save_cache_settings`（`"cache.settings"`，缺省默认、损坏/越界拒绝，不波及其它 key） |
| `SystemThemeSource` | Settings/Platform | 系统主题检测（`Light/Dark/Unknown`，`Unknown` 按浅色；Desktop 非 Windows 返回 `Unknown`，VS-19） |
| `LocalDateProvider` | Shared/Platform | VS-20：`local_date(at_ms)` 与 `current_offset_minutes()`；用于日汇总重建、今日查询与偏移标记比较；由 `SqliteReaderStore`/Host 注入，测试用固定偏移实现 |
| `CacheRepository` | Platform/Data | 缓存范围统计/清理（统计能力 VS-18 落地） |
| `BackupPort` | Data/Platform | 本地备份导出/恢复、manifest 校验 |
| `RuleRepository` | Source/Data | 替换净化/TXT 目录/词典规则 CRUD、排序、启停（VS-09） |
| `DiagnosticsPort` | Diagnostics/Platform | 只读聚合计数快照与诊断报告写入（VS-15，不含正文/规则） |
| `Clock` | Shared | 注入时间源（毫秒），保证写入时间可测/确定 |

约束：

- 端口不暴露 SQL、表名、文件路径、HTTP 类型；
- 一个命令只对应一个原子业务操作；跨 Repository 组合由 Core UseCase 编排；
- Core 领域模型不携带 DB Row/Entity；映射在 Data 层完成。

---

## 7. 迁移与 Schema 治理

> **M5-3 实现现状（2026-12-26，`XY-IMPL-039`，`618605f`）**：迁移脚本存储路径随 M5-3 存储收口迁至 `crates/xy-reader-store/src/database/migrations/`（内容与顺序不变），`SqliteReaderStore` 与备份/诊断实现同归 `xy-reader-store`；schema 仍 v11、无 `0012+`，本规范的数据语义不因目录调整变化；M5-5 前旧引擎/旧 crate 的归档 tag 见 `archive-e6-m5-3-reader-data-and-platform`。

### 7.1 迁移原则

- 迁移属于 Platform 层但由共享规范约束；跨平台必须执行同一语义迁移；
- 文件命名：`0001_<action>`、`0002_<action>`，递增、不可修改；
- 已发布迁移禁止改写；只能新增；
- 不使用 destructive fallback 作为默认策略；失败回滚且不记录版本；
- 空库安装 = 依次执行全部迁移到最新版本；升级 = 从任意已发布版本到最新；测试矩阵覆盖两者与失败回滚；
- SQLite 限制下的重建表采用“新表 + 复制 + 校验 + 替换”，解析失败/校验失败回滚。

### 7.2 建议迁移序列（按域，不预建未启用域）

首批按主路径进入实现的顺序追加，不在 1.0 预建全部扩展表：

| 迁移 | 内容 | 状态 |
|---|---|---|
| `0001_reader_slice_baseline` | `book_sources`、`book_series`、`books`、`chapters`、`read_progress`、`content_cache_entries` | 已发布 |
| `0002_create_app_settings` | `app_settings` | 已发布 |
| `0003_create_source_management` | `book_source_groups`、`book_source_group_members` | 已发布 |
| `0004_create_book_groups` | `book_groups`、`book_group_members` | 已发布 |
| `0005_create_subscriptions` | `subscription_sources`、`subscription_articles` | 已发布 |
| `0006_create_reading_stats` | `reading_sessions`、`reading_book_totals`、`reading_daily_stats` | 已发布 |
| `0007_create_bookmarks` | `bookmarks` | 已发布 |
| `0008_create_rules` | `replace_rules`、`txt_toc_rules`、`dict_rules` | 已发布 |
| `0009_create_local_books` | `local_book_files` | 已发布 |
| `0010_create_cache_entries` | `cache_entries`（非权威派生缓存，`expires_at=0` 不过期，不进备份） | 已发布（VS-16） |
| `0011_normalize_book_groups` | 规范化 `book_groups` 历史保留名/空名/超长名真实行（改名为 `旧分组-<id 前 8 位>`，保留成员关系；不新增表） | 已发布（VS-17） |
| `0012_create_media_progress` | 新增 `media_progress` 表（精确 `position_ms`/`duration_ms`/`updated_at`，FK 级联删除）；配合 `read_progress` 百分比同步（`XY-ADR-0026`） | 规划（`XY-PLAN-040` 媒体播放实施阶段；当前 schema 仍 v11） |

> 注：以上为截至 schema v11 的实际已发布迁移序列（与 `XY-SPEC-006` 一致）；后续切片（VS-18～VS-21）如需新表只允许追加 `0012_...` 及之后迁移并同步本文与 `XY-SPEC-006`。`0012_create_media_progress` 已按 `XY-ADR-0026` / `XY-PLAN-040` 预留为媒体播放规划迁移，实施后目标 schema 为 v12；未启用的 `search_*`、`feed_read_records`、`feed_stars`、`book_marks`、`sync_*` 继续按域后置，不预建。

---

## 8. 备份、安全与测试

### 8.1 备份边界

- 用户权威表：`book_sources`、书源分组、`books`、`chapters`、`book_groups`、成员、`book_series`、`read_progress`、`bookmarks`、`book_marks`、替换/TXT/词典规则（如纳入）、`subscription_sources`、`subscription_articles`（用户字段）、`feed_read_records`、`feed_stars`、`media_progress`、`app_settings`（非敏感）；
- 排除：`cache_entries`、`content_cache_entries`、缓存文件、封面缓存、正文缓存、搜索派生结果、敏感凭证；
- 备份格式版本化，提供 `manifest`；恢复不兼容版本时拒绝并提示，不做静默截断。

### 8.2 安全

- Cookie、登录态、WebDAV/AI Key 使用平台安全存储，DB 只存 `credential_ref`；
- 私密内容不进入公开搜索结果缓存；
- 日志不打印正文全文、Cookie、密码、Token；
- 数据库若加密，由 Platform 实现，Core/Data 不感知具体算法。

### 8.3 测试矩阵（数据基础）

- 迁移：空库→最新；vN→vN+1；失败回滚；重复执行幂等；
- A：合法/非法/批量导入；重复导入；用户启停/分组保留；失败无脏数据；
- B：重复加书架幂等；目录更新失败保旧；删书级联章节；重启可查；
- C：进度保存/恢复；章节重排按 URL 锚点恢复；清缓存不丢进度/书签；写失败保旧值；
- D：重复刷新不重复条目；已读/收藏保留；刷新失败保旧；清正文不删条目/历史；
- D/媒体进度：`media_progress` 保存/恢复、与 `read_progress` 百分比同事务同步、时长 0/越界/已读边界、删条目级联、备份→恢复往返；旧百分比回退；
- E：设置跨重启；缓存清理不变量；备份→改数据→恢复往返；坏备份/版本不兼容拒绝；
- 安全：备份不含敏感/缓存；日志脱敏。

---

## 9. 复核记录

复核时间：2026-12-24  
复核依据：`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ENG-001 v1.0`、`XY-ARCH-005 v1.1`、`XY-DESIGN-004 v1.1`、`XY-SPEC-006 v1.0`。

### 复核结论

1. **无现有代码依赖**：本文表名、ID、迁移、仓储均从架构规范与主路径推导，未引用任何现有数据库/表/迁移；
2. **命名与类型规范**：表/列/索引/迁移命名符合 `XY-ENG-001`；布尔、时间、JSON、ID 约定统一；
3. **主路径覆盖**：A–E 的数据域、权威数据、缓存、事务与不变量完整；P1 统计支撑 C 但不阻塞 P0；
4. **分层正确**：Core 端口不暴露 SQL/平台类型；Data 持 SSOT/缓存策略；Platform 仅实现技术适配；
5. **数据隔离**：用户数据、派生数据、缓存、敏感数据分开；清理缓存不会删除用户数据；备份排除缓存/敏感；
6. **迁移可治理**：不依赖 destruct fallback，迁移追加式、可回滚、可跨平台；
7. **未越界**：未纳入 P2 扩展域（AI/TTS/BGM/WebDAV/首页模块/私密等），未展开页面视觉与算法；
8. **待决点**：`book_groups` 系统分组用 `group_code` 标识；Legado 旧整数分组如需兼容，由导入导出 Adapter 映射，不改内部模型。

复核结论：**通过，作为垂直切片与后续实现的数据基础基线。**

---

## 10. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 初稿（因基于现有代码迁移而废弃并归档） |
| v2.0 | 2026-12-24 | 按架构标准、命名规范和 A–E 主路径清洁重设计：逻辑表、不变量、事务、端口、迁移与备份测试规范；完成复核 |
| v2.1 | 2026-12-24 | 文档同步：补 `local_book_files` 与诊断写入边界说明；端口表补 `BookmarkRepository`、`Local*`、`RuleRepository`、`ChapterTextFilterPort`、`ChapterLayoutPort`、`BookDiscoveryPort`、`ExploreRepository`、`DiagnosticsPort`、`Clock`；迁移表同步已发布 `0001`～`0009`；关联 `XY-PLAN-006` |
| v2.1（补充） | 2026-12-25 | VS-16 迁移登记：追加 `0010_create_cache_entries`（`cache_entries` 非权威派生缓存，不进备份），schema 最新版本 v10 |
| v2.1（补充） | 2026-12-25 | VS-17 数据口径同步：§4.1 登记 `BOOK_PIN_BASE` 值域/置顶与排序口径；§4.2 登记虚拟内置「全部/默认」与 `0011` 历史保留名改口径；§6 更新 `BookRepository`/`BookGroupRepository`；§7 追加 `0011_normalize_book_groups`（无新表），schema 最新版本 v11 |
| v2.1（补充） | 2026-12-25 | VS-19 数据口径同步：§4.2 登记 `app_settings` 实际 key `"reader.settings"` 与 `"appearance.settings"` 隔离、缺省/损坏语义与整表备份；§6 `SettingsRepository` 外观方法并新增 `SystemThemeSource` 端口；无新表/迁移，schema 仍 v11 |
| v2.1（补充） | 2026-12-25 | VS-20 数据口径同步：§4.5 登记 `reading_daily_stats` 按 `start_at` 本地日期重建、`read_words=SUM(word_count)` 与偏移重算标记；§4.6 登记 `"reading.goal"`/`"stats.local_date_offset_min"`；§6 扩展 `ReadingSessionRepository`/`SettingsRepository` 并新增 `LocalDateProvider` 端口；无新表/迁移，schema 仍 v11 |
| v2.1（补充） | 2026-12-25 | E1 文档闸门（缺3）：§4.1 `book_sources.concurrent_rate` 加注实际迁移 `0001` 为 `INTEGER`、逻辑稿保留 `TEXT` 目标、1.0 不改 schema；§4.4 `subscriptions.concurrent_rate` 加注实际 `0005` 为 TEXT；类型定论 1.0 后（G0 不涉及） |
| v2.1（M5-0） | 2026-12-25 | M5 基线冻结（`concurrent_rate` 类型收口）：`book_sources` 保留 `INTEGER`/`Option<i64>`/`int_field`，`subscriptions` 保留 `TEXT`；1.0 全程 schema v11、无 `0012+` 迁移；未来统一另立 ADR/计划；证据 `docs/test/evidence/engine-slice/e6-m5/m5_baseline_snapshot_20261225.md` |
| v2.1（M5-3） | 2026-12-26 | 存储层收口现状登记（`XY-IMPL-039`，`618605f`）：迁移目录与 DB/备份/诊断实现迁至 `xy-reader-store`，schema 仍 v11、无 `0012+`；无新增/变更表与数据语义，旧 `xy-reader-data` 归档 tag `archive-e6-m5-3-reader-data-and-platform` |
| v2.1（补充） | 2026-12-29 | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 数据基础补充（待实施，schema v11 不变）：§4.2 `app_settings` 登记 `"cache.settings"`，数据目录指针放平台配置且不进业务备份；§5 C 说明单层正文缓存 v3 键、删书清理、换源同 `book_id` 旧源回退与刷新覆盖；§6 `SettingsRepository` 增 `load_cache_settings/save_cache_settings`；§8 备份边界保持排除正文/发现缓存 |
| v2.2 | 2027-01-02 | 按 `XY-ADR-0026` / `XY-PLAN-040` 修订媒体进度口径：§3 D 增 `media_progress` 数据域；§4.4 明确 `subscription_articles.read_progress`/`feed_read_records.read_progress` 统一 0–100 百分比，新增 `media_progress` 表（`position_ms`/`duration_ms`/`updated_at`，FK 级联）；§6 增 `MediaResolvePort`/`MediaProgressRepository`；§7 增规划迁移 `0012_create_media_progress`（实施后 schema v12，当前仍 v11）；§8 备份与测试矩阵补精确进度；旧 v2.1 移入归档区 |