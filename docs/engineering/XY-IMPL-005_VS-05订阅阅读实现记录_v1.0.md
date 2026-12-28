# XY-IMPL-005：VS-05「D 订阅阅读」实现记录 v1.0

> 性质：垂直切片实现记录（对应主路径 D）
> 依据：`XY-DESIGN-004 v1.1`、`XY-ARCH-005 v1.1`、`XY-SPEC-007 v2.0`、`XY-IMPL-004 v1.0`
> 切片：D「订阅阅读」（P0）
> 日期：2026-12-24
> 基线：沿用 `crates/xy-reader-*` 新基线与独立 Slint 壳 `apps/reader-slice`，不改旧 `apps/android` 与旧 `xy-storage`

---

## 0. 本轮结论

VS-05 在既有新分层上完成了 D 主路径「订阅阅读」的 P0 端到端闭环：

```text
书架 → 订阅 → 添加订阅源（选择类型） → 源列表（分组/状态）
→ 打开源 → 刷新拉取条目 → 条目列表（类型/已读/进度）
→ 打开条目：文章分页阅读 / 音频·视频·漫画媒体占位页
→ 保存阅读进度与已读 → 返回列表 / 重启后状态保留
```

覆盖：源 URL 幂等添加、分组去重、首次与再次刷新（新增 + 更新）、抓取失败保留上次有效条目并记录失败状态、刷新 upsert 时保留已有条目的 `is_read` 与 `read_progress`、文章多页排版翻页并保存字符偏移/末页标已读、媒体条目保存进度与标记已读、重启持久化。

---

## 1. 分层落地

| 层 | 位置 | 本轮内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | 新增 `subscription.rs`：`SubscriptionKind`（Article/Image/Audio/Video/Comic）、`SubscriptionSource`、`SubscriptionSourceDraft`、`SubscriptionSourceWriteOutcome`、`SubscriptionArticle`、`FeedArticleDraft`、`SubscriptionRefreshOutcome`、`ArticleReadingView`、`SaveArticleProgressCommand`；`ports.rs` 新增 `SubscriptionRepository`、`FeedFetchPort`、`ArticleContentPort`；新增 `subscription_usecases.rs`：`ListSubscriptionSources`、`AddSubscriptionSource`、`RefreshSubscription`、`ListSubscriptionArticles`、`LoadSubscriptionArticle`、`SaveArticleProgress`；`ReadingError` 增加源/条目不存在错误 |
| Data | `crates/xy-reader-data` | 新增 `SubscriptionRepositoryImpl`；新增夹具适配器 `FixtureFeedFetch` 与 `FixtureArticleContent`；`ReaderStore` 增加订阅源/条目全部读写方法 |
| Platform | `crates/xy-reader-platform` | SQLite 追加迁移 `0005_create_subscriptions`；新增 `subscription_sources`、`subscription_articles` 及索引；实现源 upsert、刷新事务 upsert、失败状态记录、条目进度保存与条目排序查询 |
| Feature | `crates/xy-reader-feature` | 新增 `subscription.rs`：`SubscriptionFeature` 持有六个 Core UseCase 与 `SubscriptionSourcesState`、`SubscriptionArticlesState`、`SubscriptionReaderState`、`active_source_id` |
| App Host | `crates/xy-reader-host` | 装配 `SubscriptionRepositoryImpl`、`FixtureFeedFetch`、`FixtureArticleContent` 与 `SubscriptionFeature`；暴露 `subscription()` / `subscription_mut()` |
| UI | `apps/reader-slice` | 书架顶部新增「订阅」入口；订阅页（URL/名称/分组输入、类型循环、添加、源列表）；条目页（返回、源名、刷新、条目列表）；条目阅读页（文章翻页 / 媒体进度增减 / 保存进度 / 标记已读）；应用标题与副标题更新为 VS-05 |

依赖方向不变：`Host → Feature/Platform/Data → Core`。订阅抓取与正文解析封装在 Data/Platform 适配器内，UI 只消费 Feature 状态，不直接接触仓储或抓取细节。

---

## 2. 数据与迁移

新增迁移：`0005_create_subscriptions`，迁移后 `schema_migrations` 最新版本为 `5`；v1–v4 旧库自动升级，重复打开幂等。

新增表：

- `subscription_sources`：`id TEXT PK`、`source_url`（唯一）、`name`、`icon_url`、`group_names_json`、`kind`（CHECK article/audio/video/comic）、`is_enabled`、`last_update_at`、`last_update_status`、`last_update_error`、时间戳及兼容预留字段；按 `source_url` 幂等 upsert 并保留源已有状态；
- `subscription_articles`：`id TEXT PK`、`source_id`（FK，级联删除）、`article_key`、`link`、`sort_key`、`title`、`summary`、`content`、`content_key`、`content_type`（CHECK article/image/audio/video/comic）、`cover_url`、`media_url`、`pub_date`、`published_at`、`fetched_at`、`updated_at`、`group_name`、`is_read`、`read_progress`；唯一键 `(source_id, article_key)`；索引按源+发布时间、按源+已读状态。

本轮按切片最小数据基础只建上述两张表；`XY-SPEC-007` 中 D 域的 `feed_read_records`、`feed_stars` 留给 P1（收藏/阅读记录）再落地。

---

## 3. 关键行为

### 3.1 添加订阅源与分组

- 同一 `source_url` 重复添加时复用原记录并更新名称/类型/分组，不产生重复源；
- 分组以 JSON 数组存储在源上，写入时去空并去重；
- UI 通过“类型”按钮在文章/音频/视频/漫画间循环选择，添加后源卡片显示“类型 · 分组 · 最近刷新状态”。

### 3.2 刷新是事务 upsert，失败不破坏旧状态

- `RefreshSubscription` 调用 `FeedFetchPort` 抓取并解析，返回条目草稿列表；
- Platform 在单事务内 upsert：`(source_id, article_key)` 已存在时只更新标题/摘要/链接/封面/媒体地址/发布时间等来源字段，**保留 `is_read` 与 `read_progress`**；不存在时插入并更新源的最后刷新时间与成功状态；
- 抓取失败时只写入源的失败状态与错误信息，不删除、不清空上一次有效条目，Feature 重新加载源列表但不销毁已有文章状态；
- 条目列表按 `COALESCE(published_at, 0) DESC, sort_key, article_key` 排序。

### 3.3 条目打开、正文与进度

- 打开条目时由 `ArticleContentPort` 按条目类型生成/解析正文或媒体说明；`content` 初始为空不落库；
- 文章类走排版分页：`LoadSubscriptionArticle` 接收可选请求进度（`None` 时使用条目 `read_progress` 字符偏移），翻到末页时标记已读；
- 保存进度使用 `CASE WHEN is_read = 1 THEN 1 ELSE ?3 END`，已读状态不回退；
- 音频/视频/图片 UI 步进 25（0–100），漫画步进 1（0–4），支持保存进度与手动标记已读；
- 媒体条目阅读页展示来源、媒体地址与文字说明（占位播放页），不包含真实播放/渲染。

### 3.4 UI 流程

1. 书架顶部 →「订阅」；
2. 填写订阅源 URL、名称、分组，选择类型 →「添加订阅源」→ 源列表出现（尚未刷新）；
3. 点击源 → 进入条目页 →「刷新」→ 显示“拉取 N 条，新增 N，更新 N”；
4. 点击条目 → 文章进入分页阅读页（上一页/下一页，保存进度/末页已读）；音频/视频/漫画进入媒体占位阅读页（进度增减、保存进度、标记已读）；
5. 返回条目列表，显示类型、已读标记与进度；返回源列表后重启，源、条目、进度与已读均保留。

---

## 4. 验证证据

### 4.1 自动化测试

命令：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host
```

结果：**30 passed, 0 failed**（Core 10、Platform 6、Host 14；Data/Feature 由集成测试覆盖）。

新增覆盖（`crates/xy-reader-host/tests/reader_slice.rs` 的 `d_path_subscription_add_refresh_read_preserves_user_state_across_restart`）：

- 源添加与同 URL 幂等更新，分组去重；
- 文章源首次刷新拉取 3 条且全为新增；打开文章翻页、末页保存已读/偏移；
- 二次刷新 upsert 3 条 + 新增 1 条，已有条目进度与已读保留；
- 抓取失败（URL 含 `fail` 的夹具）保留旧条目并写入失败状态；
- 音频保存进度 50→100 并标记已读；
- 漫画按页进度 1→4 并标记已读；
- 重启后源、条目、进度、已读保留；
- schema 版本断言更新为 5。

### 4.2 UI 构建与冒烟

- `apps/reader-slice`：`cargo build` 通过；`cargo check --workspace` 通过（仅旧 `s3-render` 有既有 unused import 警告）；
- Xvfb 实际点击验证：
  - 书架 →「订阅」→ 填写 `https://feed.test/rss.xml` / `demo` / `news` 添加 → 显示“分组：news · 尚未刷新”；
  - 打开源 →「刷新」→ 显示“拉取 3 条，新增 3，更新 0”；
  - 打开“星阅周刊 · 第 1 篇”（12 页）→ 下一页到第 2 页、字符偏移 392、提示已保存 → 返回列表显示进度 392；
  - 添加 `demo-audio` 音频源 → 刷新 2 条 → 打开“夜谈音频 · 第 2 期”媒体占位页 → 进度 25%→50%→100%、点击「标记已读」显示“已读”；
  - 重启应用后源、条目、已读与进度仍在；
  - 修复了提示行出现时按钮被压缩/点击错位的问题：订阅阅读控制按钮固定高度 42px，并预留 20px 消息行。

说明：自动化与 UI 冒烟对文章、音频、漫画路径有直接覆盖；视频与图片共用媒体路径和夹具分支，未单独做 UI 冒烟断言。

---

## 5. 边界与后续

本次属于 D P0 范围，不包含：

- 真实 RSS/Atom/OPML 网络抓取与解析：目前由 `FixtureFeedFetch` 与 `FixtureArticleContent` 提供确定性夹具（源 URL 含 `fail` 模拟抓取失败），真实网络适配器留给后续；
- 规则订阅、登录/鉴权、源变量、重定向、源编辑/启停/删除；
- 搜索源/条目、收藏、阅读记录：`feed_read_records`、`feed_stars` 表与 P1 功能未落地；
- 真实音频/视频播放器、真实漫画图片渲染与翻页：当前为占位阅读页与文字说明；
- 缓存管理联动：清缓存不删除订阅源/条目/进度的约束由表职责隔离保证，但缓存管理页面不在本切片；
- 多源导入、OPML 批量导入与导出。

下一步按既定切片表顺序推进的下一个切片（具体编号与范围以切片表为准）。

## 后续口径同步（2026-12-28，P5-A，`XY-PLAN-021 §11`）

- GAP-013/073：已读文章进度保存按 MAX 不回退；新增 `mark_article_read_now` 保留当前 offset 显式写已读，失败不改状态；新增订阅进度回归测试 `article_mark_read_and_save_keep_read_progress_non_regressing`。
- GAP-072：`SubscriptionStagePage` 操作区固定在滚动区外底栏；GAP-015：`bindings/subscription_add.rs` 添加成功关闭弹窗、清筛选、选中真实新源并加载条目。
