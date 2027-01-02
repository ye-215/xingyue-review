# XY-SPEC-006：数据库设计 v1.0

> 性质：数据库设计规范与逻辑模型（基于 MD3 数据库重新设计，不受现有项目代码约束）
> 参考源：`HapeLee/legado-with-MD3` 的 `AppDatabase`、实体与迁移设计
> 架构依据：`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`
> 命名依据：`XY-ENG-001 v1.0`
> 日期：2026-12-24

---

## 0. 设计结论

本设计**参考 MD3 的领域模型与表覆盖范围，但不照搬其表名、列名、主键和目录组织**，按以下原则重新设计：

1. **SQLite 为统一本地数据库引擎**：schema 跨平台共享，各平台在 Platform 层实现数据库驱动；
2. **表名/列名全部使用规范 `snake_case`**：不使用 MD3 遗留的 camelCase 表名（如 `rssSources`、`readRecord`、`txtTocRules`）；
3. **领域分库表、Single Source of Truth**：
   - 用户数据：不可随意清理，进入备份；
   - 派生统计：可由会话/源数据重建；
   - 缓存：可清理，与用户数据隔离；
4. **领域模型与表模型分离**：`Book` 等领域模型在 Core，`BookEntity`/Row 只存在 Platform 数据库适配器；
5. **使用稳定 ID + 业务唯一键**：跨设备同步/导入导出使用稳定 ID，不以时间戳或可变名称作为主键；
6. **JSON 只用于不可查询的规则/变量/样式载荷**：可查询字段必须是独立列并建索引；
7. **外部 MD3/Legado 字段名只在导入导出 Adapter 中出现**：内部表结构独立，兼容通过映射层完成；
8. **迁移版本化、跨平台一致**：已发布迁移不可修改；支持新装、升级、失败回滚和跨平台验证。

核心分层映射：

```text
Feature → Core UseCase/Port → Data Repository → DataSource Port
                                                ↓
                                      Platform SQLite Adapter
                                                ↓
                                      SQLite database files
```

数据库不是独立架构层；它位于 **Platform 基础设施层**，由 **Data 层 Repository** 通过数据源端口访问。

---

## 1. 总体约定

### 1.1 字段类型

| 逻辑类型 | SQLite 存储 | 约定 |
|---|---|---|
| 字符串 | `TEXT` | 非空字段加 `NOT NULL DEFAULT ''` |
| 布尔 | `INTEGER` | 只允许 `0/1`，列名用 `is_`/`has_`/`can_` |
| 整数 | `INTEGER` | 计数、顺序、枚举编号（兼容旧数据时） |
| 浮点 | `REAL` | 仅用于比例、坐标等 |
| 时间 | `INTEGER` | UTC epoch milliseconds，列名 `*_at` |
| 日期 | `TEXT` | `YYYY-MM-DD`，只用于本地日统计 `stat_date`；由 `LocalDateProvider` 按设备本地时区计算，不用 SQL `unixepoch`/`localtime` 归日（VS-20） |
| JSON | `TEXT` | 列名 `*_json`，必须有 `schema_version` 或约定结构 |
| ID | `TEXT` | UUIDv7/ULID；兼容/内置表例外见 §1.4 |

### 1.2 布尔、时间、枚举

- 布尔：`is_enabled`、`is_visible`、`is_read`、`is_private`，禁止 `enable`、`show` 这类无前缀列；
- 时间：
  - `created_at`、`updated_at`、`fetched_at`、`expires_at`、`deleted_at`；
  - 不允许存本地时区时间字符串；只存 UTC epoch ms；
- 枚举：
  - 新表使用稳定 `TEXT` 代码：`book_type = 'text' | 'audio' | 'comic' | 'video' | 'file'`；
  - 只有兼容 MD3 旧数值或外部协议时，才保留数值列，并在 Adapter 映射；
- 空值：
  - 字符串默认 `''`，避免三态空值（空串/空白/NULL）混用；
  - 可空只用于“语义上确实未知/不适用”，如 `series_id`、`cover_url`、`completed_at`；
  - 唯一索引涉及的字段尽量非空，避免 SQLite 对 NULL 的唯一性例外。

### 1.3 命名

- 表名：`snake_case` 复数：`book_sources`、`subscription_articles`、`reading_sessions`；
- 列名：`snake_case`：`book_source_id`、`chapter_index`、`created_at`；
- 主键：`id`；外键：`<entity>_id`；
- 关系/关联表允许复合主键：`(book_id, group_id)`；
- 索引：`idx_<table>_<purpose>`；唯一索引：`uq_<table>_<columns>`；
- 避免 SQL 保留字：用 `sort_order` 代替 `order`，`chapter_index` 代替 `index`，`group_id` 代替 `group`。

### 1.4 ID 策略

| 类型 | 策略 |
|---|---|
| 用户创建、可同步实体 | `TEXT` UUIDv7/ULID，客户端生成，全局唯一 |
| 书籍/章节/书源/订阅等业务实体 | `TEXT` 稳定 ID，避免 URL 变化导致主键迁移 |
| 只追加的本地日志 | 可用 `INTEGER PRIMARY KEY AUTOINCREMENT`，需同步时另加 `stable_key` |
| `book_groups` | 兼容内置分组保留 `INTEGER` 主键及负数保留 ID（见 §2.1） |
| 关联表 | 复合主键，不额外造 `id` |

不把可变的 URL/名称单独当主键：

- 书籍：`id` 为主键，`(source_key, book_url)` 为业务唯一键；
- 书源：`id` 为主键，`source_url` 为业务唯一键；
- 章节：`id` 为主键，`(book_id, chapter_index)` 与 `(book_id, url)` 为业务唯一键；
- 订阅条目：`id` 为主键，`(source_id, article_key)` 为业务唯一键。

### 1.5 JSON 使用边界

适合放 JSON：

- 书源规则定义：`rule_search_json`、`rule_toc_json` 等；
- 扩展变量：`variable_json`；
- 标记锚点/样式：`anchor_json`、`style_json`；
- 配置文件：`read_config_json`、`rule_config_json`、`layout_config_json`；
- 不参与 WHERE/JOIN/ORDER 的扩展元数据。

禁止：

- 把书名、作者、启用状态、时间、排序等可查询字段藏进 JSON；
- 把大段章节正文/图片/音频二进制存进 JSON；
- 不同 schema 版本共用同一个 JSON 字段却不带版本号；
- 把用户隐私（密码、Cookie、Token）放普通 `config_json` 明文。

### 1.6 文件与大对象

- 章节正文缓存、图片、音频、视频、封面缓存、备份包不直接存 SQLite BLOB；
- 数据库只保存相对 `cache_key` / `relative_path` / `content_hash` / `byte_size` / `expires_at`；
- 禁止存绝对路径（如 `/Users/...`、`/storage/...`），否则跨平台/迁移失效；
- 文件实际目录由 Platform `FileAccess` 决定，Data 只保管逻辑 key。

---

## 2. 核心领域表

### 2.1 书籍与书架

#### `book_groups`

> **新基线实现口径（VS-17，以 `XY-SPEC-007 v2.1 §4.2` 为准）**：新基线采用 `TEXT` 主键与 `group_code`，内置「全部/默认」为虚拟只读汇总不 seed 行；迁移 `0011_normalize_book_groups.sql` 仅规范化历史保留名/空名/超长名真实行（改名保留成员关系），schema 最新版本 v11。下表为设计约束，实际列与约束见 `XY-SPEC-007 §4.2`。

书架分组。为兼容 MD3 内置分组，保留 `INTEGER` 主键及负数保留 ID：

- 保留 ID（与 MD3 对齐，具体值可在实现时固定）：`all=-1`、`local=-2`、`audio=-3`、`net_none=-4`、`local_none=-5`、`video=-6`、`manga=-7`、`text=-8`、`reading=-20`、`unread=-21`、`finished=-22` 等；
- 用户分组使用正数 ID；`is_builtin` 标记系统分组，禁止用户删除/改名。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | INTEGER | PK | 负数保留 / 正数用户分组 |
| `name` | TEXT | NOT NULL DEFAULT '' | 分组名 |
| `cover_key` | TEXT | | 分组封面逻辑 key，不存绝对路径 |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 | 排序 |
| `is_visible` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 是否显示 |
| `is_private` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 私密分组 |
| `refresh_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 是否参与刷新 |
| `book_sort` | INTEGER | NOT NULL DEFAULT -1 | 分组排序策略 |
| `is_builtin` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 内置分组 |
| `created_at` | INTEGER | NOT NULL | UTC ms |
| `updated_at` | INTEGER | NOT NULL | UTC ms |

#### `book_group_members`

书籍与分组多对多关系；替代 MD3 `books.group` 单值列，支持一本书属于多个分组。

| 列 | 类型 | 约束 |
|---|---|---|
| `book_id` | TEXT | NOT NULL REFERENCES books(id) ON DELETE CASCADE |
| `group_id` | INTEGER | NOT NULL REFERENCES book_groups(id) ON DELETE CASCADE |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 |

主键 `(book_id, group_id)`；索引 `idx_book_group_members_group_id (group_id, sort_order)`。

#### `book_series`

书籍系列/收纳元数据；系列归属通过 `books.series_id`。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 系列 ID |
| `name` | TEXT | NOT NULL UNIQUE | 系列名 |
| `cover_key` | TEXT | | 系列封面逻辑 key，null 用成员封面拼贴 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

#### `books`

书架书籍主表；不存阅读进度（进度拆到 `read_progress`，避免更新书籍元数据时产生写入争用）。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `source_id` | TEXT | NULL REFERENCES book_sources(id) ON DELETE SET NULL | 书源 ID；本地书为空 |
| `source_key` | TEXT | NOT NULL DEFAULT '' | 来源指纹：源 URL 或 `local`；用于兼容和唯一性 |
| `source_name` | TEXT | NOT NULL DEFAULT '' | 书源名/本地文件名快照 |
| `book_url` | TEXT | NOT NULL | 详情页 URL 或本地文件标识 |
| `toc_url` | TEXT | NOT NULL DEFAULT '' | 目录页 URL |
| `name` | TEXT | NOT NULL | 书名 |
| `author` | TEXT | NOT NULL DEFAULT '' | 作者 |
| `kind` | TEXT | | 原始分类文本 |
| `custom_tags` | TEXT | NOT NULL DEFAULT '' | 用户自定义分类/标签；不要与 `kind` 混用 |
| `series_id` | TEXT | NULL REFERENCES book_series(id) ON DELETE SET NULL | 系列 |
| `series_order` | INTEGER | NOT NULL DEFAULT 0 | 系列内顺序 |
| `cover_url` | TEXT | | 书源封面 URL |
| `custom_cover_key` | TEXT | | 用户自定义封面逻辑 key |
| `intro` | TEXT | | 书源简介 |
| `custom_intro` | TEXT | | 用户简介 |
| `list_intro` | TEXT | | 列表页简介快照 |
| `remark` | TEXT | | 用户备注 |
| `charset` | TEXT | | 本地文件字符集 |
| `book_type` | TEXT | NOT NULL DEFAULT 'text' | `text/audio/comic/video/file` |
| `is_private` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 私密书 |
| `is_update_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 是否刷新书籍信息 |
| `disable_read_record` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 本书不计阅读时长 |
| `latest_chapter_title` | TEXT | | 最新章节标题快照 |
| `latest_chapter_at` | INTEGER | NOT NULL DEFAULT 0 | 最新章节时间 |
| `last_checked_at` | INTEGER | NOT NULL DEFAULT 0 | 最近检查时间 |
| `last_check_count` | INTEGER | NOT NULL DEFAULT 0 | 最近新增章节数 |
| `total_chapter_count` | INTEGER | NOT NULL DEFAULT 0 | 目录章节数 |
| `word_count` | TEXT | | 原始字数文本 |
| `manual_order` | INTEGER | NOT NULL DEFAULT 0 | 用户手动排序 |
| `source_order` | INTEGER | NOT NULL DEFAULT 0 | 书源内排序 |
| `variable_json` | TEXT | | 书源变量 JSON |
| `read_config_json` | TEXT | | 本书阅读设置覆盖 JSON |
| `sync_time` | INTEGER | NOT NULL DEFAULT 0 | 上次同步时间 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

唯一约束与索引：

- `uq_books_source_key_book_url (source_key, book_url)`；
- `idx_books_name_author (name, author)`；
- `idx_books_series (series_id, series_order)`；
- `idx_books_manual_order (manual_order, source_order)`；
- `idx_books_updated_at (updated_at)`。

#### `chapters`

章节/卷目录。正文不入此表；正文缓存放文件/缓存层。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `book_id` | TEXT | NOT NULL REFERENCES books(id) ON DELETE CASCADE | 所属书 |
| `chapter_index` | INTEGER | NOT NULL | 目录顺序，从 0 开始 |
| `url` | TEXT | NOT NULL DEFAULT '' | 章节地址 |
| `title` | TEXT | NOT NULL DEFAULT '' | 标题 |
| `is_volume` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 卷名 |
| `toc_level` | INTEGER | NOT NULL DEFAULT 0 | 目录层级 |
| `base_url` | TEXT | NOT NULL DEFAULT '' | 相对 URL 基准 |
| `resource_url` | TEXT | | 音频/漫画等真实资源 URL |
| `is_vip` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | VIP |
| `is_paid` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 已购买 |
| `tag` | TEXT | | 更新时间等附加信息 |
| `word_count` | TEXT | | 章节字数文本 |
| `start_offset` | INTEGER | | 本地文件起始偏移 |
| `end_offset` | INTEGER | | 本地文件结束偏移 |
| `start_fragment_id` | TEXT | | EPUB 起始 fragment |
| `end_fragment_id` | TEXT | | EPUB 结束 fragment |
| `variable_json` | TEXT | | 章节变量 JSON |
| `review_image_url` | TEXT | | 段评图标 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

约束与索引：

- `uq_chapters_book_index (book_id, chapter_index)`；
- `uq_chapters_book_url (book_id, url)`（空 URL 的本地书由章节索引定位；可用部分索引或应用层保证，避免空串冲突）；
- `idx_chapters_book_id (book_id)`。

#### `local_book_files`

本地 TXT 书文件映射：记录原文件路径、编码与长度，章节正文按 `chapters.url` 中的字节区间按需读取；删除书籍时级联删除映射，不删除用户原文件。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `book_id` | TEXT | PK REFERENCES books(id) ON DELETE CASCADE | 一本书一条 |
| `file_path` | TEXT | NOT NULL | 本地 TXT 原始绝对/相对路径 |
| `encoding` | TEXT | NOT NULL DEFAULT 'UTF-8' | 导入时识别的编码 |
| `file_len` | INTEGER | NOT NULL DEFAULT 0 | 原文件字节长度 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

#### `read_progress`

从 MD3 `books.durChapterIndex/durChapterPos/...` 拆出的独立进度表，一本书一条当前进度。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `book_id` | TEXT | PK REFERENCES books(id) ON DELETE CASCADE | 一本书一条 |
| `chapter_id` | TEXT | NULL REFERENCES chapters(id) ON DELETE SET NULL | 当前章节 |
| `chapter_index` | INTEGER | NOT NULL DEFAULT 0 | 当前章节序号 |
| `chapter_offset` | INTEGER | NOT NULL DEFAULT 0 | 章节内字符偏移；排版后优先按锚点恢复，不存页码 |
| `chapter_title` | TEXT | NOT NULL DEFAULT '' | 章节标题快照 |
| `device_id` | TEXT | NOT NULL DEFAULT '' | 最后写入设备 |
| `updated_at` | INTEGER | NOT NULL | 最后读取/更新 |

冲突策略：默认按 `updated_at` 合并；若需要多设备各自进度，应改为 `(book_id, device_id)` 复合键，此变更需 ADR。

#### `bookmarks`

书签，导航用，不产生视觉标记。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `book_id` | TEXT | NULL REFERENCES books(id) ON DELETE CASCADE | 所属书 |
| `book_name` | TEXT | NOT NULL DEFAULT '' | 书名快照，换源后仍可识别 |
| `book_author` | TEXT | NOT NULL DEFAULT '' | 作者快照 |
| `chapter_id` | TEXT | NULL REFERENCES chapters(id) ON DELETE SET NULL | 章节 ID |
| `chapter_index` | INTEGER | NOT NULL DEFAULT 0 | 章节序号 |
| `chapter_offset` | INTEGER | NOT NULL DEFAULT 0 | 字符偏移/锚点 |
| `chapter_title` | TEXT | NOT NULL DEFAULT '' | 章节标题快照 |
| `excerpt` | TEXT | NOT NULL DEFAULT '' | 页面摘录 |
| `note` | TEXT | NOT NULL DEFAULT '' | 备注/正文摘录 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

索引：`idx_bookmarks_book_chapter (book_id, chapter_index)`、`idx_bookmarks_name_author (book_name, book_author)`。

#### `book_marks`

用户划线/高亮/笔记，与书签和内容处理独立。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `book_id` | TEXT | NULL REFERENCES books(id) ON DELETE CASCADE | |
| `book_name` | TEXT | NOT NULL DEFAULT '' | 跨源识别快照 |
| `book_author` | TEXT | NOT NULL DEFAULT '' | 跨源识别快照 |
| `chapter_index` | INTEGER | | 章节序号 |
| `chapter_title` | TEXT | NOT NULL DEFAULT '' | 标题快照 |
| `anchor_json` | TEXT | NOT NULL | 章节内锚点（字符范围/上下文哈希） |
| `style_json` | TEXT | | 颜色、线型、背景样式 |
| `note` | TEXT | NOT NULL DEFAULT '' | 用户笔记 |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

索引：`idx_book_marks_book_chapter (book_id, chapter_index)`。

---

### 2.2 书源与规则

#### `book_sources`

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `source_url` | TEXT | NOT NULL UNIQUE | 书源地址，Legado 业务唯一键 |
| `name` | TEXT | NOT NULL | 书源名称 |
| `source_type` | TEXT | NOT NULL DEFAULT 'text' | `text/audio/comic/video/file` |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 总开关 |
| `is_explore_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 发现开关 |
| `manual_order` | INTEGER | NOT NULL DEFAULT 0 | 手动排序 |
| `weight` | INTEGER | NOT NULL DEFAULT 0 | 智能排序权重 |
| `respond_time_ms` | INTEGER | NOT NULL DEFAULT 180000 | 响应时间 |
| `last_update_at` | INTEGER | NOT NULL DEFAULT 0 | 最后更新时间 |
| `book_url_pattern` | TEXT | | 详情页 URL 正则 |
| `explore_url` | TEXT | | 发现 URL 模板 |
| `search_url` | TEXT | | 搜索 URL 模板 |
| `rule_explore_json` | TEXT | | 发现规则 |
| `rule_search_json` | TEXT | | 搜索规则 |
| `rule_book_info_json` | TEXT | | 详情规则 |
| `rule_toc_json` | TEXT | | 目录规则 |
| `rule_content_json` | TEXT | | 正文规则 |
| `rule_review_json` | TEXT | | 段评规则 |
| `header_json` | TEXT | | 请求头 |
| `js_lib` | TEXT | | 公共 JS 库 |
| `login_url` | TEXT | | 登录地址 |
| `login_ui` | TEXT | | 登录 UI |
| `login_check_js` | TEXT | | 登录检测 JS |
| `cover_decode_js` | TEXT | | 封面解密 JS |
| `is_cookie_jar_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | CookieJar |
| `concurrent_rate` | INTEGER（M5-0 结论：保留迁移 `0001` 的 `INTEGER`、`BookSource` 模型 `Option<i64>` 与 `int_field` 导入现状；逻辑稿 `TEXT` 仅为目标记录；1.0 全程 schema v11、不做 `0012+` 类型迁移；若未来统一类型或支持字符串并发率，另立 ADR/计划） | | 并发率配置（`XY-PLAN-013 §12.2 缺3` 结论） |
| `comment` | TEXT | | 注释 |
| `variable_comment` | TEXT | | 变量说明 |
| `extra_json` | TEXT | | 扩展元数据 |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

索引：`uq_book_sources_source_url (source_url)`、`idx_book_sources_enabled_order (is_enabled, manual_order)`、`idx_book_sources_updated_at (last_update_at)`。

#### `book_source_groups` / `book_source_group_members`

MD3 使用逗号分隔的 `bookSourceGroup` 字符串；新模型规范化：

- `book_source_groups`: `id TEXT PK`、`name TEXT NOT NULL UNIQUE`、`sort_order INTEGER`、`is_enabled INTEGER`、`created_at`、`updated_at`；
- `book_source_group_members`: `(source_id, group_id)` 复合主键，两个 FK 均 `ON DELETE CASCADE`；
- 导入/导出 Adapter 负责 “组名数组 ↔ 逗号分隔字符串” 的兼容转换。

#### `replace_rules`

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `name` | TEXT | NOT NULL DEFAULT '' | 规则名 |
| `group_name` | TEXT | | 分组名 |
| `pattern` | TEXT | NOT NULL DEFAULT '' | 匹配模式 |
| `replacement` | TEXT | NOT NULL DEFAULT '' | 替换文本 |
| `is_regex` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 是否正则 |
| `scope_title` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 作用于标题 |
| `scope_content` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | 作用于正文 |
| `scope` | TEXT | | 包含范围表达式 |
| `exclude_scope` | TEXT | | 排除范围 |
| `timeout_ms` | INTEGER | NOT NULL DEFAULT 3000 | 正则超时 |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 | |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

索引：`idx_replace_rules_enabled_order (is_enabled, sort_order)`。

#### `txt_toc_rules`

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID |
| `name` | TEXT | NOT NULL | 规则名 |
| `chapter_rule` | TEXT | NOT NULL DEFAULT '' | 章节标题规则 |
| `volume_rule` | TEXT | NOT NULL DEFAULT '' | 卷名规则 |
| `example` | TEXT | | 示例 |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 | 顺序 |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | |
| `created_at` | INTEGER | NOT NULL | |
| `updated_at` | INTEGER | NOT NULL | |

#### `dict_rules`

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `name` | TEXT NOT NULL UNIQUE | |
| `url_rule` | TEXT NOT NULL | |
| `show_rule` | TEXT NOT NULL DEFAULT '' | |
| `is_enabled` | INTEGER NOT NULL DEFAULT 1 | |
| `sort_order` | INTEGER NOT NULL DEFAULT 0 | |

#### `rule_subscriptions`

书源/订阅源/替换规则订阅（MD3 `ruleSubs`）。

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `name` | TEXT NOT NULL | |
| `url` | TEXT NOT NULL | |
| `rule_type` | TEXT NOT NULL | `book_source/subscription_source/replace_rule/auto` |
| `manual_order` | INTEGER NOT NULL DEFAULT 0 | |
| `is_auto_update` | INTEGER NOT NULL DEFAULT 0 | |
| `last_updated_at` | INTEGER NOT NULL DEFAULT 0 | |

---

### 2.3 搜索

#### `search_keywords`

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `word` | TEXT NOT NULL UNIQUE | 搜索关键词 |
| `usage_count` | INTEGER NOT NULL DEFAULT 1 | 使用次数 |
| `last_used_at` | INTEGER NOT NULL | |

#### `search_content_history`

书内搜索历史。

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `book_id` | TEXT NULL REFERENCES books(id) ON DELETE SET NULL | |
| `book_name` | TEXT NOT NULL DEFAULT '' | |
| `book_author` | TEXT NOT NULL DEFAULT '' | |
| `query` | TEXT NOT NULL | |
| `searched_at` | INTEGER NOT NULL | |

唯一：`uq_search_content_history_book_query (book_id, query)`。

#### `search_result_cache`（派生缓存，可选）

MD3 `searchBooks` 是搜索结果缓存，不是用户权威数据：

- 归属缓存域，`cache_entries` 或独立派生表；
- 至少包含 `book_url`、`source_id`、`name`、`author`、`book_type`、`cover_url`、`intro`、`last_chapter`、`fetched_at`、`expires_at`；
- 清理缓存可删除；书籍加入书架时重新落 `books`，不依赖此表。

---

### 2.4 订阅（多态内容）

#### `subscription_sources`

覆盖 MD3 `rssSources`，并预留多态订阅类型。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | |
| `source_url` | TEXT | NOT NULL UNIQUE | 源地址 |
| `name` | TEXT | NOT NULL | 名称 |
| `icon_url` | TEXT | | 图标 |
| `group_names_json` | TEXT | | 组名数组；导入导出转回逗号字符串 |
| `kind` | TEXT | NOT NULL DEFAULT 'article' | `article/audio/video/comic` |
| `is_enabled` | INTEGER | NOT NULL DEFAULT 1 CHECK(0/1) | |
| `is_single_url` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | 单 URL 源 |
| `rule_config_json` | TEXT | | 列表/标题/正文/图片/链接规则等配置 |
| `web_config_json` | TEXT | | WebView 相关配置 |
| `header_json` | TEXT | | 请求头 |
| `js_lib` | TEXT | | JS 库 |
| `login_url` / `login_ui` / `login_check_js` | TEXT | | 登录配置 |
| `is_cookie_jar_enabled` | INTEGER | NOT NULL DEFAULT 1 | |
| `concurrent_rate` | TEXT | | 并发率（M5-0 结论：保留迁移 `0005` 的 TEXT；`concurrentRate` 解析函数识别 `N/ms` 与纯毫秒；当前无新基线模型使用，1.0 不做 `0012+` 迁移；未来统一另立 ADR/计划） |
| `article_style` | INTEGER | NOT NULL DEFAULT 0 | 列表样式（兼容旧值） |
| `last_update_at` | INTEGER | NOT NULL DEFAULT 0 | |
| `last_update_status` | TEXT | | 成功/失败/部分 |
| `manual_order` | INTEGER | NOT NULL DEFAULT 0 | |
| `created_at` / `updated_at` | INTEGER | NOT NULL | |

#### `subscription_articles`

覆盖 `rssArticles`，兼容文章/音频/视频/漫画。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | |
| `source_id` | TEXT | NOT NULL REFERENCES subscription_sources(id) ON DELETE CASCADE | |
| `article_key` | TEXT | NOT NULL | 源内稳定键（link+sort 或内容 ID） |
| `link` | TEXT | NOT NULL DEFAULT '' | 原文/媒体链接 |
| `sort_key` | TEXT | NOT NULL DEFAULT '' | 排序/批次键（兼容 MD3 sort） |
| `title` | TEXT | NOT NULL DEFAULT '' | |
| `summary` | TEXT | | 摘要/描述 |
| `content` | TEXT | | 正文；超大内容可外置 `content_key`，列可为空 |
| `content_key` | TEXT | | 外部正文缓存逻辑 key |
| `content_type` | TEXT | NOT NULL DEFAULT 'article' | `article/image/audio/video/comic` |
| `cover_url` | TEXT | | 封面/缩略图 |
| `media_url` | TEXT | | 音视频/漫画资源 URL |
| `pub_date` | TEXT | | 发布时间文本（兼容源格式）；可空 |
| `published_at` | INTEGER | NULL | 归一化时间戳，无法解析时为 NULL |
| `fetched_at` | INTEGER | NOT NULL | |
| `group_name` | TEXT | | 条目分组 |
| `variable_json` | TEXT | | 变量 |
| `read_progress` | INTEGER | NOT NULL DEFAULT 0 | 条目内进度：0–100 百分比（所有 `content_type` 统一；精确媒体位置见 `media_progress`） |
| `is_read` | INTEGER | NOT NULL DEFAULT 0 CHECK(0/1) | |
| `updated_at` | INTEGER | NOT NULL | |

唯一：`uq_subscription_articles_source_key (source_id, article_key)`；索引 `idx_subscription_articles_source_published (source_id, published_at DESC)`、`idx_subscription_articles_source_read (source_id, is_read)`。

#### `feed_read_records`

MD3 `rssReadRecords` 的清洁版本，保留独立阅读历史，不因文章缓存清理丢失。

| 列 | 类型 | 约束 |
|---|---|---|
| `device_id` | TEXT | NOT NULL DEFAULT '' |
| `source_id` | TEXT | NOT NULL |
| `article_key` | TEXT | NOT NULL |
| `article_id` | TEXT | NULL |
| `title` | TEXT | |
| `link` | TEXT | |
| `content_type` | TEXT | |
| `read_at` | INTEGER | NOT NULL |
| `read_progress` | INTEGER | NOT NULL DEFAULT 0 | 0–100 百分比，与条目进度同语义 |
| `pub_date` | TEXT | |

主键 `(device_id, source_id, article_key)`；索引 `idx_feed_read_records_read_at (read_at DESC)`。

#### `feed_stars`

收藏条目，字段与文章核心元数据一致，另加 `starred_at`。

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `source_id` | TEXT NOT NULL | |
| `article_key` | TEXT NOT NULL | |
| `title` | TEXT NOT NULL DEFAULT '' | |
| `link` | TEXT NOT NULL DEFAULT '' | |
| `summary` / `content` | TEXT | |
| `cover_url` / `media_url` | TEXT | |
| `content_type` | TEXT | |
| `group_name` | TEXT | |
| `starred_at` | INTEGER NOT NULL | |
| `variable_json` | TEXT | |

唯一：`uq_feed_stars_source_article (source_id, article_key)`。

#### `media_progress`

媒体播放精确进度；与 `subscription_articles.read_progress` 百分比分语义（`XY-ADR-0026` / `XY-SPEC-007 v2.2`）。

| 列 | 类型 | 约束 |
|---|---|---|
| `article_id` | TEXT | PK；REFERENCES `subscription_articles(id)` ON DELETE CASCADE |
| `position_ms` | INTEGER | NOT NULL DEFAULT 0，CHECK `>= 0` |
| `duration_ms` | INTEGER | NOT NULL DEFAULT 0，CHECK `>= 0` |
| `updated_at` | INTEGER | NOT NULL |

- 规划由 `0012_create_media_progress.sql` 在媒体播放实施阶段新增（当前 schema 仍 v11；实施后 v12）；
- 保存时同事务更新 `media_progress` 与 `subscription_articles.read_progress`（百分比）/`is_read`；
- 纳入用户备份，不保存 Cookie/Authorization/临时签名参数；
- 精确的字段与测试约束以 `XY-SPEC-007 v2.2` 为准。

---

### 2.5 阅读记录与统计

遵循“明细是权威，汇总可重建”原则。

#### `reading_sessions`

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `id` | TEXT | PK | 稳定 ID（可同步） |
| `device_id` | TEXT | NOT NULL DEFAULT '' | 设备标识 |
| `book_id` | TEXT | NULL | 可空，书籍删除后保留统计 |
| `book_key` | TEXT | NOT NULL | 作品级稳定统计键（含副本区分时可加 URL hash） |
| `book_name` | TEXT | NOT NULL DEFAULT '' | 快照 |
| `book_author` | TEXT | NOT NULL DEFAULT '' | 快照 |
| `chapter_index` | INTEGER | | 会话所在章节 |
| `start_at` | INTEGER | NOT NULL | 开始时间 |
| `end_at` | INTEGER | NOT NULL | 结束时间 |
| `word_count` | INTEGER | NOT NULL DEFAULT 0 | 本次阅读字数 |
| `created_at` | INTEGER | NOT NULL | |

索引：`idx_reading_sessions_device_start (device_id, start_at)`、`idx_reading_sessions_book_start (book_key, start_at)`。

#### `reading_book_totals`

MD3 `readRecord` 的聚合表；由 sessions 汇总，可重建。

- 主键 `(device_id, book_key)`；
- 字段：`book_id`、`book_name`、`book_author`、`total_read_ms`、`last_read_at`、`updated_at`；
- 禁止直接由 UI 修改，只由 Data 层聚合维护。

#### `reading_daily_stats`

MD3 `readRecordDetail` 的聚合表；由 sessions 按本地日期汇总，可重建。

- 主键 `(device_id, book_key, stat_date)`；
- 字段：`read_ms`、`read_words`、`first_read_at`、`last_read_at`、`updated_at`；
- `stat_date` 为本地日期 `YYYY-MM-DD`；跨时区/改时区按重算策略处理（见下方 VS-20 口径），不新增 `timezone_offset_min` 列。

**VS-20 本地日期归日与重算口径（已落地）**

- 归属规则：每条 `reading_sessions` 以 `start_at` 的本地日期归入 `stat_date`（跨午夜按开始时刻）；`SqliteReaderStore` 构造注入 `Arc<dyn LocalDateProvider>`，`insert_session`、`rebuild_device_summaries_tx`、`rebuild_all_summaries_tx` 与 `backup_store::restore_snapshot` 在事务内用 Rust 读取会话并按 `(device_id, book_key, stat_date)` 聚合写回，**禁止**在 SQL 用 `date(...,'unixepoch')` 或 SQLite `localtime`；
- 聚合列：`read_ms = SUM(MAX(end_at-start_at,0))`、`read_words = SUM(word_count)`（注意来源列是会话 `word_count`，不是 `read_words`）、`first_read_at = MIN(start_at)`、`last_read_at = MAX(end_at)`、`updated_at = MAX(created_at)`；全量重建先清空旧日汇总行再写入，自动替换历史 UTC 行；今日查询 `book_count = COUNT(DISTINCT book_key)`，无记录返回全 0；
- 偏移标记与重算：`app_settings` 保存 `"stats.local_date_offset_min"`（当前用于重算的本地时区偏移分钟）；Host 在启动、备份恢复、进入/刷新首页时比较当前 `LocalDateProvider::current_offset_minutes()` 与标记：缺失、JSON 损坏、越界（`-720..=840` 之外）或不一致 → 调用全量 `rebuild_all_summaries()`，成功后写当前偏移；重建失败保留旧标记并返回可读错误，下次重试；标记读取的存储错误不吞；
- 边界：不新增表/列/迁移（schema v11）；不监听运行中时区变更或午夜事件，跨午夜按会话 `start_at` 归日，回首页/刷新读取当日；时区切换以启动/恢复备份/进入或刷新首页为重算检查点；`app_settings` 整表随备份恢复；
- 说明：`load_daily_totals`/`list_existing_book_totals` 的 Core/Data 端口见 `XY-SPEC-003 §2.12`；`list_existing_book_totals` 在 SQL 先过滤已删/不存在书（`INNER JOIN books`/`book_id IS NOT NULL`）再截断 `HOME_RECENT_LIMIT=3`。

---

### 2.6 配置、缓存与同步

#### `app_settings`

| 列 | 类型 | 约束 |
|---|---|---|
| `key` | TEXT PK | 结构化 key，如 `reader.font_size`、`uikit.theme_mode` |
| `value_json` | TEXT NOT NULL | JSON 值 |
| `updated_at` | INTEGER NOT NULL | |

规则：

- 只存非敏感、非大体积设置；
- 密码、Token、Cookie 加密值不存此表；
- key 必须有命名空间前缀，禁止无主 key；
- 读取由 Data 的 Settings Repository 封装，禁止 Feature 直接拼 SQL；
- VS-19 起实际 key：`"reader.settings"`（阅读设置）、`"appearance.settings"`（应用外观 JSON `version=1`）；VS-20 起：`"reading.goal"`（`ReadingGoal` JSON `version=1`，清除写 JSON `"null"`）与 `"stats.local_date_offset_min"`（整数分钟 JSON，重算标记）；**`XY-PLAN-025 v1.1` 起（待实施）**：`"cache.settings"`（缓存设置 JSON `version=1`，含 `quota_mib` 默认 512/范围 256–4096、`prefetch_next` 默认 3/范围 0–5、`prefetch_prev` 默认 1/范围 0–5、`threshold_percent` 默认 70/范围 50–95、`auto_enabled` 默认 true、`wifi_only` 默认 false（已实施见 `XY-IMPL-067`））；各 key 独立读写互不覆盖，`app_settings` 整表随备份恢复。

#### `cache_entries`

小体积 KV 缓存（MD3 `caches` 的清洁版本）。

| 列 | 类型 | 约束 |
|---|---|---|
| `key` | TEXT PRIMARY KEY NOT NULL | 如 `explore:categories:<source_id>`、`explore:books:<source_id>:<category_key>:<page>:<page_size>` |
| `value` | TEXT | JSON 派生值 |
| `expires_at` | INTEGER NOT NULL DEFAULT 0 | 0 表示不过期；Explore 写入 `now_ms + 30 分钟`，`expires_at > 0 && now_ms >= expires_at` 视为过期 |
| `created_at` | INTEGER NOT NULL | |
| `last_accessed_at` | INTEGER NOT NULL | 命中时更新 |

规则：`cache_entries` 为非权威派生缓存（`XY-SPEC-007 §4.3`），只由 Data 内部窄端口 `ExploreCacheStore`（Platform `SqliteReaderStore` 实现）读写；过期视为未命中，强制刷新/失败时旧条目保留，新值成功后覆盖；不得写入 `content_cache_entries`，不计入备份。迁移 `0010_create_cache_entries.sql` 创建本表。

#### `content_cache_entries`

章节正文/图片/音频等缓存元数据；实际内容放文件。

| 列 | 类型 | 约束 | 说明 |
|---|---|---|---|
| `cache_key` | TEXT | PK | 内容寻址/逻辑 key |
| `kind` | TEXT | NOT NULL | `chapter/image/audio/video/article` |
| `book_id` | TEXT | NULL | |
| `chapter_id` | TEXT | NULL | |
| `source_id` | TEXT | NULL | |
| `article_id` | TEXT | NULL | 订阅文章缓存归属（`article` kind 使用） |
| `relative_path` | TEXT | NOT NULL | 相对缓存目录 |
| `content_hash` | TEXT | | 校验/去重 |
| `byte_size` | INTEGER | NOT NULL DEFAULT 0 | |
| `etag` | TEXT | | HTTP ETag |
| `fetched_at` | INTEGER | NOT NULL | |
| `expires_at` | INTEGER | 可空（迁移 `0001` 实际列；写入按 `0` 处理） | 0 不过期 |
| `last_accessed_at` | INTEGER | NOT NULL | |

清理规则：按 kind/配额/LRU 清理；只删缓存目录与元数据，不碰用户表与 `cache_entries`。VS-18 当前落地口径：`DefaultCacheRepository::overview` 只读本表聚合总条目/总字节（`byte_size` 负值按 0）/固定 6 行（`chapter/image/audio/video/article/other`，未知 kind 归 `other`）/`last_accessed_at` 最大值，不读 Blob；`clear(Some(kind))` 按 kind、`clear(None)` 按全量列出条目，逐条先删 Blob 文件（NotFound 视为成功）再删本表行，任一步失败即停止并保留该行（此前已删行不回滚），错误带阶段与 `cache_key`；`Some(Other)` 不支持单独清理；未知 kind 行仅在概览展示，全量清理时一并处理；不做配额/自动淘汰。

**`XY-PLAN-025 v1.1` 补充（2026-12-29，待实施，不改 schema v11）**：章节正文单层持久化于本表 + `chapters/`；`cache_key` 改用 `chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`（首版逻辑键为章节序号），`chapter_id` 保留作溯源，删书时按 `book_id` 显式清理本表行与 Blob（无外键级联）；配额默认 512 MiB、可调 256 MiB–4 GiB，80% 水位按 `last_accessed_at` LRU，当前书受保护；写入采用临时文件 + 原子 rename，读取校验 `byte_size`/`content_hash` 失败回源自愈；启动后台轻量对账清理孤儿/临时文件；发现页 `cache_entries` 保持独立，仍不进备份/不混入正文清理；旧键 `chapter:<book_id>:<chapter_id>`/`source_content:*` 仅幂等清理。不新增表/列/迁移（`books.source_key` 与 `(source_key, book_url)` 复用迁移 `0001` 既有结构）。

#### `sync_servers`

| 列 | 类型 | 约束 |
|---|---|---|
| `id` | TEXT PK | |
| `name` | TEXT NOT NULL | |
| `provider` | TEXT NOT NULL | 如 `webdav` |
| `endpoint` | TEXT NOT NULL | |
| `username` | TEXT | |
| `credential_ref` | TEXT | 平台安全存储中的引用；禁止存明文密码 |
| `config_json` | TEXT | 非敏感配置 |
| `is_enabled` | INTEGER NOT NULL DEFAULT 1 | |
| `sort_order` | INTEGER NOT NULL DEFAULT 0 | |
| `created_at` / `updated_at` | INTEGER NOT NULL | |

#### `sync_state`

| 列 | 类型 | 约束 |
|---|---|---|
| `provider_id` | TEXT | NOT NULL |
| `dataset` | TEXT | NOT NULL |
| `cursor` | TEXT | 增量游标/ETag |
| `last_sync_at` | INTEGER | NOT NULL |
| `last_result` | TEXT | `ok/partial/failed` |
| `error_message` | TEXT | |

主键 `(provider_id, dataset)`。

#### `cookies`（Platform 网络域）

- 若保留 Cookie 持久化：`id TEXT PK`、`url TEXT UNIQUE`、`cookie_ciphertext TEXT`、`updated_at`；
- 必须由平台安全存储/加密密钥保护，禁止明文入库；
- 登出、清除账号数据时按策略清理。

---

### 2.7 阅读扩展与标记规则

- `highlight_rules`：高亮规则（id, name, pattern, target_scope, is_enabled, sort_order, style_json, created_at, updated_at）；复杂样式统一进 `style_json`，不要把几十个颜色/间距列拆散；
- `highlight_tag_rules`：高亮标签规则（id, title, pattern, is_enabled, sort_order）；
- `book_content_processes`：正文处理管线（id, book_id, chapter_index, kind, stage, target, anchor_json, action_json, style_json, source, ai_artifact_id, source_content_hash, is_enabled, sort_order, status, schema_version, created_at, updated_at）；
- `exact_chapter_page_counts`：分页结果缓存（`book_id`、`chapter_id`、`layout_signature`、`content_hash`、`engine_version`、`page_count`、`updated_at`）；属于派生缓存，可清理重建。

---

## 3. 扩展领域表目录

以下表不属于 Legado 核心闭环，按产品是否启用放在独立能力域；若启用，同样遵守 Data/Platform 分层与迁移规范。

### 3.1 首页与规则扩展

| 表 | 来源 MD3 | 说明 |
|---|---|---|
| `homepage_modules` | `homepage_modules` | 首页模块配置；`id`、`source_url`、`module_key`、`type`、`title`、`args_json`、`layout_config_json`、`url`、`is_enabled`、`sort_order`、`custom_set_id`、`is_user_created`、`custom_title`、`source_json_hash`、`synced_at` |
| `homepage_custom_sets` | `homepage_custom_sets` | 首页自定义集合：`id`、`name`、`sort_order` |
| `tag_group_rules` | `tag_group_rules` | 标签分组规则 |
| `book_character_profiles` / `book_character_events` / `book_character_relations` | `BookKnowledge.kt` | 人物档案、事件、关系；按 `book_id` 归属 |
| `book_knowledge_entries` / `book_outline_nodes` | `BookKnowledge.kt` | 书籍知识条目、大纲节点 |

### 3.2 AI 辅助

| 表 | 说明 |
|---|---|
| `ai_provider_profiles` | 模型提供方配置；凭证用 `credential_ref`，不存明文 key |
| `ai_model_profiles` | 模型配置 |
| `ai_task_presets` | 任务预设 |
| `ai_prompt_presets` | 提示词预设 |
| `ai_artifacts` | 生成产物索引（正文/改写结果） |
| `ai_chat_conversations` / `ai_chat_messages` | 会话与消息 |
| `ai_memory` | 记忆条目 |

约束：

- AI 相关表属于可选扩展域，不进入核心书源兼容路径；
- 消息/产物可含大文本，超过阈值外置文件，数据库保存 `content_key`/摘要；
- 清理 AI 历史不得影响书架、进度、书源等用户核心数据。

### 3.3 听书 / TTS / 配音 / BGM

| 表组 | MD3 来源 | 说明 |
|---|---|---|
| `http_tts_engines` | `httpTTS` | HTTP TTS 引擎 |
| `cloud_tts_engines` | `cloud_tts_engines` | 云 TTS 配置（凭证 `credential_ref`） |
| `read_aloud_voices` | `read_aloud_voices` | 可用音色 |
| `read_aloud_audio_downloads` | `read_aloud_audio_downloads` | 按章音频下载记录，文件放缓存/下载目录 |
| `voice_pools` / `voice_pool_groups` / `voice_pool_members` | `VoicePoolEntities` | 声音池、分组、成员 |
| `cast_characters` / `book_cast_memory` | `CastCharacter` / `BookCastMemory` | 配音角色与书级记忆 |
| `chapter_role_assignments` | `chapter_role_assignments` | 对话→角色分配 |
| `regex_cast_rules` / `regex_cast_groups` | `RegexCastRule/Group` | 正则角色规则与可嵌套分组 |
| `chapter_speech_analysis` / `chapter_speech_segments` | `ReadAloudSpeech` | 章节语音分析与分段 |
| `voice_effect_presets` | `voice_effect_presets` | 变声器预设 |
| `bgm_tracks` / `bgm_pools` / `bgm_pool_groups` / `bgm_pool_members` / `bgm_scene_marks` | `Bgm*` | BGM 曲目、池、分组、场景标记 |

### 3.4 其他

| 表 | MD3 来源 | 说明 |
|---|---|---|
| `keyboard_assists` | `keyboardAssists` | 输入辅助；复合主键 `(type, key)`，或统一升格为 `id` |
| `servers` | `servers` | 统一改为 `sync_servers`，凭证走安全存储 |
| `translation_cache` | TranslationCache | 翻译缓存，可清；外置大文本 |
| `book_source_part`（view） | `BookSourcePart` | 书源列表轻量视图/读模型，不是表 |
| `book_chapter_reviews` | `BookChapterReview` | 段评，可选 |

---

## 4. 核心表 DDL 示例

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;

CREATE TABLE book_sources (
    id TEXT PRIMARY KEY NOT NULL,
    source_url TEXT NOT NULL,
    name TEXT NOT NULL DEFAULT '',
    source_type TEXT NOT NULL DEFAULT 'text',
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    is_explore_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_explore_enabled IN (0, 1)),
    manual_order INTEGER NOT NULL DEFAULT 0,
    rule_search_json TEXT,
    rule_toc_json TEXT,
    rule_content_json TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CONSTRAINT uq_book_sources_source_url UNIQUE (source_url)
);
CREATE INDEX idx_book_sources_enabled_order
    ON book_sources (is_enabled, manual_order);

CREATE TABLE books (
    id TEXT PRIMARY KEY NOT NULL,
    source_id TEXT REFERENCES book_sources(id) ON DELETE SET NULL,
    source_key TEXT NOT NULL DEFAULT '',
    source_name TEXT NOT NULL DEFAULT '',
    book_url TEXT NOT NULL,
    toc_url TEXT NOT NULL DEFAULT '',
    name TEXT NOT NULL,
    author TEXT NOT NULL DEFAULT '',
    book_type TEXT NOT NULL DEFAULT 'text',
    is_private INTEGER NOT NULL DEFAULT 0 CHECK (is_private IN (0, 1)),
    series_id TEXT,
    manual_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CONSTRAINT uq_books_source_key_book_url UNIQUE (source_key, book_url)
);
CREATE INDEX idx_books_name_author ON books (name, author);

CREATE TABLE chapters (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_index INTEGER NOT NULL,
    url TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    is_volume INTEGER NOT NULL DEFAULT 0 CHECK (is_volume IN (0, 1)),
    toc_level INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CONSTRAINT uq_chapters_book_index UNIQUE (book_id, chapter_index)
);
CREATE INDEX idx_chapters_book_id ON chapters (book_id);

CREATE TABLE read_progress (
    book_id TEXT PRIMARY KEY NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_id TEXT REFERENCES chapters(id) ON DELETE SET NULL,
    chapter_index INTEGER NOT NULL DEFAULT 0,
    chapter_offset INTEGER NOT NULL DEFAULT 0,
    chapter_title TEXT NOT NULL DEFAULT '',
    device_id TEXT NOT NULL DEFAULT '',
    updated_at INTEGER NOT NULL
);

CREATE TABLE bookmarks (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT REFERENCES books(id) ON DELETE CASCADE,
    book_name TEXT NOT NULL DEFAULT '',
    book_author TEXT NOT NULL DEFAULT '',
    chapter_index INTEGER NOT NULL DEFAULT 0,
    chapter_offset INTEGER NOT NULL DEFAULT 0,
    chapter_title TEXT NOT NULL DEFAULT '',
    excerpt TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX idx_bookmarks_book_chapter ON bookmarks (book_id, chapter_index);
```

> 说明：以上为 DDL 示例，用于固定类型、命名与约束风格；完整建表脚本由迁移目录按版本维护，本文不重复列出所有扩展表 DDL。

---

## 5. 索引与查询设计

### 5.1 必备索引

| 查询场景 | 索引 |
|---|---|
| 书架列表/排序 | `books.manual_order, source_order`，`books.updated_at` |
| 按书名/作者查重 | `idx_books_name_author` |
| 分组书架 | `book_group_members(group_id, sort_order)` |
| 章节目录 | `chapters(book_id, chapter_index)` |
| 书签/高亮 | `bookmarks(book_id, chapter_index)`、`book_marks(book_id, chapter_index)` |
| 书源筛选/排序 | `book_sources(is_enabled, manual_order)` |
| 书源分组 | `book_source_group_members(group_id)` |
| 搜索历史 | `search_keywords(last_used_at DESC)` |
| 订阅源列表 | `subscription_sources(is_enabled, manual_order)` |
| 订阅文章列表 | `subscription_articles(source_id, published_at DESC)` |
| 未读订阅 | `subscription_articles(source_id, is_read)` |
| 阅读统计 | `reading_sessions(device_id, start_at)`、`reading_daily_stats(device_id, stat_date)` |
| 缓存过期清理 | `cache_entries(expires_at)`、`content_cache_entries(expires_at, last_accessed_at)` |

### 5.2 查询规则

- 列表必须分页/限流加载，禁止全表载入内存再过滤；
- 书名、作者、标签等搜索使用索引或 FTS5 虚拟表；
- 禁止在循环中逐条查询（N+1）；批量操作使用单事务和 batch；
- 大字段（正文、JSON 规则）在列表查询中不 SELECT，需要时按 ID 取；
- `SELECT *` 禁止用于仓储公共查询，显式列名；
- 跨域读取通过 Repository 端口，不直接 JOIN 其他域的表；需要联合查询时由 Data 层提供只读投影。

---

## 6. 迁移与版本管理

### 6.1 版本机制

> **M5-3 实现现状（2026-12-26，`XY-IMPL-039`，`618605f`）**：迁移目录随存储层收口迁至 `crates/xy-reader-store/src/database/migrations/`（原 `crates/xy-reader-platform/src/database/migrations/` 以 git mv 迁入，`0001`～`0011` 与 `mod.rs` 逐文件内容不变）；`SqliteReaderStore`、备份/恢复与诊断同迁入 `xy-reader-store`；schema 仍为 **v11**，无 `0012+` 迁移；本文件规范内容不因目录迁移变化。

- 使用 `schema_migrations` 表或 `PRAGMA user_version` 记录当前版本（项目统一一种）；
- 迁移脚本命名：`0001_initial_schema`、`0002_add_book_series`，递增、不可修改；
- 已发布迁移禁止编辑；只能追加新版本；
- 多平台共用同一组迁移语义，各平台实现同一迁移执行器；
- 禁止开启 destructive fallback 作为默认策略；必须保留失败恢复路径。

### 6.2 迁移内容规则

- 一个迁移只做一组内聚变更；
- 新增列必须提供默认值或可空设计，避免旧数据不兼容；
- 重建表（SQLite 不支持 DROP COLUMN 的旧版本）使用“新表 + 复制 + 校验 + 替换”；
- 迁移必须在事务内完成；大表重建前评估锁时长和磁盘空间；
- 迁移完成后校验关键计数/外键/行数；失败回滚；
- 涉及数据格式变化时保留旧字段到新字段映射，不静默丢弃。

### 6.3 迁移测试矩阵

- 全新安装直接建最新 schema；
- 最近 2–3 个已发布版本升级；
- 中断/失败回滚；
- 重复执行幂等性；
- 旧 MD3 备份/JSON 导入后能正常读；
- 多平台执行结果一致。

---

## 7. 事务、连接与备份

### 7.1 连接设置

- `PRAGMA foreign_keys = ON`；
- `PRAGMA journal_mode = WAL`；
- `PRAGMA busy_timeout = 5000`（按平台调整）；
- 单写者或串行写队列；读并发；禁止长事务；
- 连接由 Platform 管理，Data 只通过 `TransactionRunner` 发起事务，不直接持有连接。

### 7.2 事务边界

- 事务只包裹本地原子写，不跨网络、不等 UI；
- 跨表写入由 Repository 方法或 UseCase 事务边界完成；
- 删除书籍级联章节，但书签/笔记/阅读记录是否保留需按业务定义：
  - `bookmarks`/`book_marks` 保留快照（`book_id SET NULL`）或随书删除需在 Repository 中显式选择；
  - 统计 `reading_sessions` 保留快照，不因删书丢历史；
- 批量导入/迁移使用分批事务，避免长时间锁库。

### 7.3 备份与导入导出

- **用户数据**（书架、进度、书签、书源、订阅、规则、设置）可备份；
- **缓存**（`cache_entries`、`content_cache_entries`、`search_result_cache`、`exact_chapter_page_counts`）不备份；
- **敏感数据**（密码、Token、Cookie、AI 凭证）不进入普通备份；通过 `credential_ref`/平台安全存储恢复策略处理；
- 导出采用版本化格式（如 `backup_v1.json` 或压缩包），必须带 `schema_version`、`exported_at`、`app_version`；
- 导入采用幂等策略：按稳定 ID / 业务唯一键 upsert，不能重复插入；旧数据兼容通过 ImportAdapter 映射；
- 备份文件不写数据库绝对路径、平台临时目录；封面/附件以相对路径或内容哈希引用。

---

## 8. 安全与数据分级

### 8.1 数据分级

| 等级 | 数据 | 策略 |
|---|---|---|
| 用户权威 | 书架、进度、书签、书源、订阅、规则、设置 | 备份、迁移、不可被清缓存删除 |
| 敏感 | Cookie、登录态、WebDAV 密码、AI Key、私密分组/私密书内容 | 平台安全存储/加密；日志脱敏；备份排除或加密 |
| 派生 | 阅读统计汇总、搜索结果、分页缓存 | 可重建；允许清理 |
| 缓存 | 章节正文缓存、图片、HTTP KV 缓存、音频缓存 | 可清理；配额/LRU/TTL；与用户数据隔离 |

### 8.2 约束

- 禁止日志打印 Cookie、密码、Token、正文全文；
- 私密书籍/分组封面和内容不进入公开搜索索引；
- 数据库文件本身如需加密，由 Platform 负责（SQLCipher 或系统文件保护），Data/Core 不感知；
- `credential_ref` 指向平台安全存储 key，不把密钥写进表。

---

## 9. 与 MD3 的映射说明

| MD3 对象/表 | 新设计 | 调整原因 |
|---|---|---|
| `books.durChapterIndex/Pos/...` | `read_progress` 表 | 进度与元数据分离，读写热点独立 |
| `books.group` 单值 | `book_group_members` 关联表 | 支持多分组与查询 |
| `bookSourceGroup` 逗号字符串 | `book_source_groups` + members（导出时还原） | 规范化、可查询、不丢失兼容 |
| `replace_rules` | `replace_rules`（snake_case，字段规范化） | 统一命名、布尔/时间/ID 规范 |
| `txtTocRules` | `txt_toc_rules` | 表名规范 |
| `search_keywords` / `search_content_history` | 同名规范表 | 命名统一 |
| `searchBooks` | `search_result_cache`（缓存域） | 派生结果，不作为权威表 |
| `rssSources` | `subscription_sources` | 多态订阅命名统一 |
| `rssArticles` | `subscription_articles` | 同上，支持 article/audio/video/comic |
| `rssReadRecords` / `rssStars` | `feed_read_records` / `feed_stars` | 表名统一，语义更清晰 |
| `readRecord*` | `reading_sessions` + totals/daily stats | 明细权威、汇总可重建、稳定 ID |
| `caches` | `cache_entries` + `content_cache_entries` | 小 KV 与大对象分离，缓存可清理 |
| `servers` | `sync_servers`（凭证走安全存储） | 明确同步域，避免明文密码 |
| `book_marks` / `book_content_processes` | 保留并规范命名 | 用户标注与内容处理边界清晰 |
| AI / TTS / 配音 / BGM 表 | 保留为可选扩展域表组 | 不污染核心 Legado 数据闭环 |
| `bookSourcePart` | 只读 view/query | 视图不是表，避免把视图当存储模型 |

---

## 10. 评审与验收清单

- [ ] 表名、列名、布尔/时间/JSON 命名符合 `XY-ENG-001`；
- [ ] 可查询字段全部是独立列并有索引，不藏在 JSON；
- [ ] 用户数据、派生数据、缓存、敏感数据已分级；
- [ ] 清缓存不删除书架、进度、书签、书源、订阅、设置；
- [ ] 缓存/附件只存相对 key，不存绝对路径；
- [ ] 每个写事务有明确边界，不跨网络；
- [ ] 迁移脚本版本化、不可回改，并覆盖升级/回滚测试；
- [ ] 外部 Legado 字段只在 Import/Export Adapter 中出现；
- [ ] 多平台 schema 与迁移语义一致；
- [ ] 备份排除敏感/缓存数据，导入具备幂等性。

---

## 11. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 基于 MD3 数据库与 XY-ARCH/XY-ENG 重新设计：核心领域表、扩展域目录、命名/ID/JSON 约定、迁移/事务/备份/安全规范与 MD3 映射 |
| v1.0（补充） | 2026-12-25 | VS-16 同步：§2.6 补 `cache_entries` 列约束/TTL/不备份与 `ExploreCacheStore` 归属；`content_cache_entries` 补 `article_id` 与 `article` kind，并注明 `expires_at` 迁移可空按 0 处理；对应迁移 `0010_create_cache_entries.sql` |
| v1.0（补充） | 2026-12-25 | VS-17 同步：§2.1 `book_groups` 补新基线实现口径注记（以 `XY-SPEC-007 §4.2` 为准：虚拟内置「全部/默认」不 seed、迁移 `0011_normalize_book_groups.sql` 规范化历史非法/保留名行、schema v11；无新增表） |
| v1.0（补充） | 2026-12-25 | VS-18 同步：§2.6 `content_cache_entries` 清理规则补当前统计口径（不读盘/未知 kind 归 Other/负字节归零）、逐条先 Blob 后删行与失败停止保留行、`Some(Other)` 不支持单清、不触碰 `cache_entries` 与用户表；无新表/迁移 |
| v1.0（补充） | 2026-12-25 | VS-20 同步：§1.1 注明 `stat_date` 由 `LocalDateProvider` 本地归日；§2.5 补本地日期归日/重建公式（`read_words=SUM(word_count)`）/全量重算替换旧 UTC 行、`"stats.local_date_offset_min"` 标记缺失/损坏/越界/变更触发重算与失败保留旧标记、备份恢复与运行中边界（无新列/迁移，schema v11）；§2.6 登记 `"reading.goal"` 与 `"stats.local_date_offset_min"` key |
| v1.0（补充） | 2026-12-25 | E1 文档闸门（缺3）：§2.2 `book_sources.concurrent_rate` 加注实际迁移 `0001` 为 `INTEGER`（模型 `Option<i64>`）、逻辑稿保留 `TEXT` 目标、1.0 不改 schema 且类型定论 1.0 后；§2.4 `subscriptions.concurrent_rate` 加注实际迁移 `0005` 为 TEXT 一致与解析口径；schema 仍 v11 |
| v1.0（M5-0） | 2026-12-25 | M5 基线冻结（`concurrent_rate` 类型收口）：`book_sources` 保留 `INTEGER`/`Option<i64>`/`int_field` 现状，`subscriptions` 保留 `TEXT`；逻辑稿 `TEXT` 仅为目标记录；1.0 全程 schema v11、无 `0012+` 迁移，若未来统一类型另立 ADR/计划；证据 `docs/test/evidence/engine-slice/e6-m5/m5_baseline_snapshot_20261225.md` |
| v1.0（M5-3） | 2026-12-26 | 存储层收口现状登记（`XY-IMPL-039`，`618605f`）：迁移目录/`SqliteReaderStore`/备份/诊断迁至 `xy-reader-store`，原 `xy-reader-platform` 数据库实现退出；迁移 `0001`～`0011` 字节不变，schema 仍 v11、无 `0012+`；无表/列/约束变更 |
| v1.0（补充） | 2026-12-29 | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 缓存与设置补充（待实施，不改 schema v11）：§2.5 `app_settings` 登记 `"cache.settings"`（`version=1`，配额 512/256–4096、预取 3/0–5 与 1/0–5、阈值 70/50–95、自动缓存默认开启/仅 Wi-Fi 默认关闭；Phase 1 已落地，见 `XY-IMPL-067`）；§2.6 `content_cache_entries` 补章节 v3 键、单层持久化、原子写/完整性自愈、80% 水位 LRU、当前书保护、删书按 `book_id` 清理、旧键幂等清理；`books.source_key` 复用既有迁移 `0001`，不新增表/列/迁移 |
| v1.0（补充） | 2027-01-02 | 按 `XY-ADR-0026` / `XY-SPEC-007 v2.2` 登记媒体进度口径：§2.4 `subscription_articles.read_progress`/`feed_read_records.read_progress` 明确为 0–100 百分比；新增 `media_progress` 表（规划迁移 `0012_create_media_progress`，当前 schema 仍 v11、实施后 v12），精确毫秒位置与百分比同事务更新；纳入备份；未改代码/schema |
