# XY-SPEC-001：数据模型与互通协议规范（v0.7 草案）

| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-001 |
| 版本 | v0.7（T23 增补 RSS/文章/阅读统计表结构草案） |
| 状态 | 评审中（实现同步） |
| 日期 | 2026-12-23 |
| 关联 | XY-DESIGN-003 v0.4（已生效）；XY-SPEC-003 v1.2；XY-PLAN-005 v1.2；XY-OVERVIEW-001 v1.6；XY-COMPAT-001 v0.4 |

## 1. 范围与原则

- **范围**：SQLite 逻辑模型与迁移策略；在线书/本地书/进度/书签/替换净化/书源表；阅读锚点；备份 ZIP 条目映射；WebDAV 与深链目录约定（WebDAV 是否随 1.0 待定，暂按 Phase 3，先冻结结构）；1122 Web 服务接口预留。1.0 已确认纳入 RSS/Atom 订阅与阅读统计；其表结构已在 §2.6 给出草案（`feeds`/`subscriptions`/`feed_articles`/`reading_sessions`/`reading_daily`），不改变现有表。
- **原则**：① 外部与 Legado 互通优先，未知字段原样往返；② 自有扩展只写 `xingyue/` 命名空间，不破坏原版可读性；③ 锚点用「章节内字符偏移」，不用像素/行号；④ 迁移前向、可重复执行、带版本号。

## 2. SQLite 约定

- 引擎：`rusqlite`（bundled），开启 `WAL`、`foreign_keys=ON`、`busy_timeout=5000`；单写连接 + 多读连接；写操作经命令通道串行化。
- 迁移：`schema_migrations(version INTEGER PRIMARY KEY, applied_at INTEGER)`；每次启动按版本顺序执行，失败回滚并拒绝进入主界面。
- 时间统一 Unix 毫秒（`INTEGER`）；布尔用 `INTEGER 0/1`；所有文本 UTF-8；未知 JSON 字段保存在 `*_json` / `raw_json`。

### 2.1 在线书源 `book_sources`

| 字段 | 类型 | 约束/说明 |
|---|---|---|
| `url` | TEXT PK | 书源 URL，去重键 |
| `name` | TEXT NOT NULL | 书源名 |
| `group_name` | TEXT | 分组（可空） |
| `type` | INTEGER DEFAULT 0 | 0 文本 / 1 音频 / 2 图片 / 3 文件（对齐 Legado，未知值原样） |
| `enabled` / `enabled_explore` / `enabled_cookie_jar` | INTEGER | 0/1 |
| `sort_order` | INTEGER DEFAULT 0 | 排序 |
| `header_json` / `login_ui` / `rule_search_json` / `rule_explore_json` / `rule_book_info_json` / `rule_toc_json` / `rule_content_json` | TEXT | 原样 JSON；空串表示未配置 |
| `login_url` / `login_check_js` / `cover_decode_js` / `book_url_pattern` / `search_url` / `explore_url` / `js_lib` / `comment` / `respond_time` / `weight` | TEXT/REAL | 对齐 Legado 字段名；`weight` 用 REAL |
| `last_update_time` | INTEGER | 毫秒，0 表示未知 |
| `raw_json` | TEXT NOT NULL | 原始 JSON 全文，导入导出唯一事实来源 |

### 2.2 书架 `books` 与目录 `chapters`

- `books`：`id INTEGER PK AUTOINCREMENT`；`source_url TEXT`；`book_url TEXT`；`name`、`author`、`kind`、`intro`、`cover_path`、`toc_url`、`latest_chapter_title`、`word_count`；`origin TEXT CHECK(origin IN ('online','local'))`；`local_path`、`local_format`；`group_id INTEGER`；`total_chapters INTEGER`；`last_refresh INTEGER`；`UNIQUE(source_url, book_url)`（**本地书 `source_url` 固定存 `local://local`**，与 XY-SPEC-003 v1.2 §2.10 及 T18 实现一致；`book_url`/`local_path` 存规范化文件路径，同一路径唯一）。
- `chapters`：`book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE`；`idx INTEGER`；`title`、`url`、`base_url`、`is_volume`、`is_vip`、`cached`；`PRIMARY KEY(book_id, idx)`。
- `chapter_cache`：`book_id`、`idx`、`content`、`images_json`、`updated_at`；`PRIMARY KEY(book_id, idx)`，可单独清理不计入书架数据。

### 2.3 阅读数据

- `read_progress`：`book_id INTEGER PK REFERENCES books(id) ON DELETE CASCADE`、`chapter_idx INTEGER`、`chapter_char_offset INTEGER`、`chapter_title TEXT`、`percent REAL`、`updated_at INTEGER`、`device_id TEXT`。
- `bookmarks`：`id TEXT PK`（UUID）、`book_id`、`chapter_idx`、`chapter_char_offset INTEGER`、`excerpt TEXT`、`note TEXT`、`color INTEGER`、`created_at`、`updated_at`。
- `highlights`（Phase 2 可落表，先定义）：`id`、`book_id`、`chapter_idx`、`start_offset`、`end_offset`、`color`、`note`、`excerpt`、`created_at`、`updated_at`。

### 2.4 规则、设置与扩展

- `replace_rules`：`id INTEGER PK AUTOINCREMENT`、`name`、`group_name`、`pattern TEXT`、`replacement TEXT`、`is_regex INTEGER`、`scope TEXT`（`title`/`content`/`all`）、`enabled INTEGER`、`sort_order INTEGER`、`raw_json TEXT`。
- `txt_toc_rules`：`id`、`name`、`rule TEXT`、`group_name`、`enabled`、`sort_order`。
- `http_tts`：`id`、`name`、`url_template`、`header_json`、`enabled`；`themes`：`id`、`name`、`config_json`；`app_settings(key TEXT PK, value TEXT)`；`search_history(id, keyword, source_url, created_at)`；`source_variables(source_url, key, value, PRIMARY KEY(source_url, key))`；`sync_state(key TEXT PK, value TEXT, updated_at)`。
- `chapter_fts`：`CREATE VIRTUAL TABLE chapter_fts USING fts5(content, book_id UNINDEXED, idx UNINDEXED, tokenize='unicode61');`（Phase 1 仅建表与写缓存章节，全书搜索在 Phase 3）。

### 2.6 订阅与阅读统计（T23 草案，T32/T34 落地）

**订阅（RSS/Atom）**
- `feeds`：`id INTEGER PK AUTOINCREMENT`；`url TEXT NOT NULL UNIQUE`（去空白、规范化后的订阅地址）；`title TEXT`、`site_url TEXT`、`description TEXT`、`icon_path TEXT`、`etag TEXT`、`last_modified TEXT`、`last_fetch_at INTEGER DEFAULT 0`、`last_status TEXT`（`ok`/`http_xxx`/`parse_error`/`network_error`）、`last_error TEXT`、`enabled INTEGER DEFAULT 1`、`sort_order INTEGER DEFAULT 0`。
- `subscriptions`：`feed_id INTEGER PK REFERENCES feeds(id) ON DELETE CASCADE`、`group_name TEXT DEFAULT ''`、`starred INTEGER DEFAULT 0`、`created_at INTEGER`；1.0 采用「一个 feed 一条订阅」模型，分组为单值文本；收藏状态保留在订阅域，文章级收藏见 `feed_articles.starred`。
- `feed_articles`：`id INTEGER PK AUTOINCREMENT`；`feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE`；`guid TEXT NOT NULL`；`url TEXT`、`title TEXT NOT NULL`、`author TEXT`、`published_at INTEGER DEFAULT 0`、`summary TEXT`、`content_html TEXT`、`content_text TEXT`、`read INTEGER DEFAULT 0`、`starred INTEGER DEFAULT 0`、`read_at INTEGER DEFAULT 0`、`fetched_at INTEGER`；`UNIQUE(feed_id, guid)`（guid 为空时以规范化 `url` 或内容哈希回填，保证重复刷新不重复入库）。索引：`feed_articles(feed_id, published_at DESC)`、`feed_articles(read, starred)`。

**阅读统计（仅本地）**
- `reading_sessions`：`id INTEGER PK AUTOINCREMENT`；`book_id INTEGER REFERENCES books(id) ON DELETE SET NULL`；`device_id TEXT`；`started_at INTEGER NOT NULL`；`ended_at INTEGER NOT NULL`；`duration_ms INTEGER NOT NULL`；`chars_read INTEGER DEFAULT 0`；`stat_date TEXT NOT NULL`（本地时区 `YYYY-MM-DD`，用于跨天拆分）。索引：`(stat_date)`、`(book_id, stat_date)`。
- `reading_daily`：`stat_date TEXT NOT NULL`、`book_id INTEGER NOT NULL DEFAULT 0`（0 表示当日汇总行）、`duration_ms INTEGER DEFAULT 0`、`chars_read INTEGER DEFAULT 0`、`updated_at INTEGER`；`PRIMARY KEY(stat_date, book_id)`。写入时按会话日期与书增量 upsert；`连续天数` 由有阅读时长的 `stat_date` 倒推计算，不单独存表。
- 统计不上传网络；备份导出时写入 `xingyue/stats.json`（§4），恢复时按 `(stat_date, book_id)` 合并取较大累计值或按会话重建，二选一在 T34 实现时以测试锁定。

### 2.5 迁移与初始化顺序

1. `0001_init`：建上表与索引（`books(source_url, book_url)` 唯一、`chapters(book_id)`、`chapter_cache(updated_at)`、`book_sources(enabled, sort_order)`）。
2. 建 FTS5 虚表；若系统 SQLite 不支持则记日志并禁用全文搜索（不阻塞启动）。
3. `0002_subscription_stats`（T32/T34 落地）：建 `feeds`、`subscriptions`、`feed_articles`、`reading_sessions`、`reading_daily` 及上述索引，可重复执行。
4. 每次迁移在事务内执行；完成后写 `schema_migrations`。

## 3. 阅读锚点规范

- 在线书与本地书统一：`Anchor { book_key, chapter_idx, char_offset }`；`char_offset` 为「规范化正文（替换净化/去标签后、UTF-8 字符数）中 0-based 字符偏移」，允许等于章节长度（表示章末）。超长章节可按 `chunk_idx` 在排版层拆块，不改变存储锚点。
- 书签/高亮附加 `excerpt`（前后 ≤40 字）用于偏移失效时模糊恢复；恢复策略：先按偏移命中，失败则在 ±200 字窗口按 excerpt 查找，仍失败则落到章节开头并提示。
- 进度保存节流：阅读页滚动/翻页后 500ms 合并写库；退出、切后台、切章立即 flush；跨端同步按 `updated_at` 后写胜出（Phase 3）。

## 4. 备份 ZIP 映射（Legado ↔ 星阅）

| 条目（示意名） | 方向 | 处理 |
|---|---|---|
| `bookSource.json` | 双向 | 数组；星阅不认识字段保留在 `raw_json`，导出原样带回 |
| `bookshelf.json` / 分组 | 双向 | 按 `(source_url, book_url)` 合并；本地书保留 `local_path` 扩展 |
| `replaceRule.json` / `txtTocRule.json` / `httpTTS.json` / `theme.json` / `readConfig.json` / `rssSource.json` / `dictRule.json` / `searchHistory.json` | 双向 | 原样对象 + 已知字段归一化；未知字段回写 |
| `xingyue/notes.json`、`xingyue/highlights.json`、`xingyue/stats.json`、`xingyue/settings.json` | 星阅自有 | 独立目录；原版忽略；导入时缺失即跳过 |
| `xingyue/manifest.json` | 星阅自有 | `schema_version`、导出时间、设备、条目校验和 |

- 导入前自动在 `backups/` 生成当前库备份；坏包返回可读错误并保持原库不变。
- 往返一致性验收：导出→导入→再导出，已知对象逐字段等价，未知字段保留。

## 5. WebDAV 与深链（结构冻结；深链 Phase 3，WebDAV 待定）

- WebDAV 远端目录：`legado/backup`（备份包）、`legado/bookProgress`（按书进度）；星阅扩展 `xingyue/`。备份冲突保留双份（加时间戳后缀），进度冲突按 `updated_at` 后写胜出并保留历史记录表 `progress_history`。
- 深链路由表（前缀 `legado://import/`）：`bookSource`、`replaceRule`、`txtTocRule`、`httpTTS`、`theme`、`readConfig`、`rssSource`、`dictRule`、`bookshelf`；解析失败不崩溃，提示原因。

## 6. 1122 Web 服务预留（Phase 3 或更晚）

- 仅监听 `127.0.0.1:1122`，Token 鉴权，默认关闭。
- 预留接口名：`/getBookSources`、`/saveBookSource`、`/deleteBookSource`、`/getBookshelf`、`/getProgress`、`/setProgress`、`/getChapterList`、`/getBookContent`（逐项对照原版控制器后在 Phase 3 冻结请求/响应 schema）。

## 7. 待定项

- 封面存储：`cover_path` 外置文件 + 哈希命名（默认）；是否缓存原图二进制进库待实测体积后决定。
- 在线书正文缓存上限与清理策略（Phase 1 先按每书最近 N 章可配，默认 20）。
- FTS5 在 Android NDK 构建（rusqlite bundled）的可用性验证（1a-2 首日冒烟）；桌面端延后。

## 8. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-22 | v0.5 | Phase 1a 1a-1 冻结草案：SQLite 约定、核心表 DDL、迁移、锚点、备份映射、WebDAV/深链/1122 预留 |
| 2026-12-23 | v0.6 | ① §2.2 本地书 `source_url` 由 `local://<id>` 统一为 `local://local`，与 XY-SPEC-003 v1.2 §2.10 和 T18 实现一致（关闭 T18 复查遗留）；② §1 注明 RSS/阅读统计已确认进 1.0，其表结构在 1b/2 增补；③ 标注 WebDAV 是否随 1.0 待定；④ 关联文档升版 |
| 2026-12-23 | v0.7 | T23 设计冻结：新增 §2.6 `feeds`/`subscriptions`/`feed_articles`/`reading_sessions`/`reading_daily` 草案；迁移顺序加入 `0002_subscription_stats`；RSS/统计表结构不再待定 |
