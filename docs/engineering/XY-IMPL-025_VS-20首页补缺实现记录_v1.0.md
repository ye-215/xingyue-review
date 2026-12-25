# XY-IMPL-025：VS-20 首页补缺实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-025 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-20 首页补缺（P1，主路径：首页） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-20`、`XY-PLAN-007 v1.3 §5`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-009 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-004 v0.1 P4/§5`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2 §5.2/§5.3`、`XY-DESIGN-005 v1.0`、`XY-ENG-002 v1.0` |
| 结论 | 今日阅读目标（时长/字数）设置与清除、今日进度、14-1 刷新失败保旧、14-3 推荐源按 `source_key` 筛选、14-4 打开阅读失败提示且不跳转、07-3 最近阅读先过滤已删书再截断 ≤3 全部闭环；旧 UTC 汇总按本地日期重建并用 `"stats.local_date_offset_min"` 标记；无新表、无新迁移（schema 仍 v11）；五 crate **119 passed**（Core 22 / Data 5 / Platform 11 / Feature 4 / Host 77）、根 workspace **257 passed**、切片 **12 passed**，两个 workspace `cargo fmt --check` 与构建通过（切片零告警），`ui_gate.py` 通过（`app.slint=660`，上限 760）；Xvfb 720×520 / 960×700 / 1280×800 实测通过，证据 `docs/test/evidence/vs-20/` 共 15 张 |

## 1. 范围与交付

- **Core**：
  - 本地日期端口 `time/local_date_provider.rs`：`LocalDateProvider { local_date(at_ms) -> "YYYY-MM-DD"; current_offset_minutes() -> i32 }`；测试用 `FixedOffsetLocalDateProvider { offset_minutes }`（按固定偏移纯算术归日，等价替代 PLAN-007 所述 `FixedLocalDateProvider { date }`）。
  - 目标模型 `settings/reading_goal.rs`：`ReadingGoal { version=1, daily_minutes: Option<u32>, daily_words: Option<u32> }`，时长范围 `1..=1440` 分钟、字数 `1..=1_000_000`；两项均 `None` 表示清除目标；`GoalProgress { minutes_percent, words_percent }`；`progress()` 用整数 `floor(x*100/denom)` 并 clamp `0..=100`，未设项为 `None`。
  - `SettingsRepository` 扩展：`load_reading_goal/save_reading_goal`、`load_stats_local_date_offset_min/save_stats_local_date_offset_min`；新增用例 `LoadReadingGoal`、`SaveReadingGoal`（`execute(goal)` 两项均 `None` 时清除并返回 `Ok(None)`）。
  - `ReadingSessionRepository` 扩展：`load_daily_totals(device_id, stat_date) -> DailyReadingTotals { stat_date, read_ms, read_words, book_count }`（无记录全 0，`book_count = COUNT(DISTINCT book_key)`）与 `list_existing_book_totals(device_id, limit)`（先过滤已删/不存在书，再按最近阅读截断）。
  - `ReadingHomeView` 新增 `today`、`goal`、`goal_progress`；`HOME_RECENT_LIMIT = 3`；`LoadReadingHome` 注入 `Clock`、`LocalDateProvider`、`SettingsRepository`，按当前时钟的本地日期查询今日汇总与目标进度，最近阅读改走 `list_existing_book_totals`。
  - `BookSearchResult.source_key` 保留并补 `#[serde(default)]` 兼容旧序列化；`FixtureBookDiscovery` 继续透传 `BookDetail.source_key`。
- **Data**：
  - `DefaultSettingsRepository` 新增 key `"reading.goal"`（缺失/`null`/两项 `None` 返回 `None`；清除写 JSON `"null"` 而非删行）与 `"stats.local_date_offset_min"`（缺失/损坏 JSON/越界 `-720..=840` 均返回 `None` 触发重算；存储错误仍返回 `Err`）。
  - `ReadingSessionStore` / `DefaultReadingSessionRepository` 转发两个新查询；原有 `list_book_totals` 保留供其他场景使用。
  - 与 `"appearance.settings"`、`"reader.settings"` 隔离，整表随 `app_settings` 备份。
- **Platform**：
  - 新增 `chrono` 依赖与 `DefaultLocalDateProvider`（`chrono::Local`；不监听运行中时区/午夜事件）。
  - `SqliteReaderStore` 持有 `Arc<dyn LocalDateProvider>`；保留 `open/open_in_memory` 使用系统实现，新增 `open_with_local_date_provider/open_in_memory_with_local_date_provider` 供测试注入。
  - 重写 `reading_session_store.rs` 的日汇总重建：事务内用 Rust 读取会话，按 `start_at` 的本地日期归日，按 `(device_id, book_key, stat_date)` 聚合写回；`read_ms = SUM(MAX(end_at-start_at, 0))`、`read_words = SUM(word_count)`、`first_read_at = MIN(start_at)`、`last_read_at = MAX(end_at)`、`updated_at = MAX(created_at)`；`insert_session`、`rebuild_device_summaries_tx`、`rebuild_all_summaries_tx`、`backup_store::restore_snapshot` 共用同一聚合函数与同一 provider；新增公开 `SqliteReaderStore::rebuild_all_summaries()`。
  - `load_daily_totals` 聚合当日 `read_ms/read_words/book_count`；`list_existing_book_totals` 在 SQL 中 `INNER JOIN books` 且 `book_id IS NOT NULL` 后再 `LIMIT`。
- **Feature**：`HomeFeature::new(load, search, save_goal, device_id)`；新增 `HomeSourceOption { source_key, source_name }` 保留 key+显示名；`HomeState` 增今日读数、目标、进度、目标编辑态、`active_source_key`、`last_success_recommendations/last_success_sources`、`stale`；`refresh` 保存失败旧推荐/源/选中 key 只写 `error/stale`（首次失败空态+错误）；`cycle_source` 按 `source_key`，空 `source_key` 用合成键 `legacy-name:<source_name>` 仅作展示兜底；新增目标编辑/保存/清除命令，保存成功即时按今日读数重算进度，两项留空提示使用清除，非法/越界保留编辑态；`load` 使用 `HOME_RECENT_LIMIT=3`。
- **Host**：
  - `bootstrap.rs` 统一注入同一 `clock`、`local_date` 给 Store 与 `LoadReadingHome`；共享 `app_settings_repo`；构造 `SaveReadingGoal` 与新签名 `HomeFeature`；启动后调用 `ensure_local_date_summaries()`（失败仅输出可读错误，不阻塞启动）。
  - 新增 `ensure_local_date_summaries() -> Result<bool, HostError>`：标记缺失、损坏、越界或与当前 `current_offset_minutes()` 不一致 → `store.rebuild_all_summaries()`；成功后写当前偏移；失败保留旧标记返回 `HostError::Settings`，下次重试；无变化返回 `false`。`refresh_after_restore()` 先调用它并纳入返回值。
  - 测试钩子：`open_in_memory_with_time(...)`、`replace_home_discovery`、`set_summary_rebuild_failure`；`HomeFeature::replace_search`（doc hidden）。
  - 新增 `tests/s_vs20_home_goal.rs` 7 项集成测试；更新 `m_home_completion.rs` 适配 `HomeSourceOption`。
- **UI**：
  - `page_ui.slint` `HomeUi` 扩为 **13 属性/12 回调**（新增 `home-stale`、`home-today`、`home-goal-summary`、`home-goal-progress`、`home-goal-editing`、`home-goal-input-minutes/words` 与 5 个回调 `open-home-goal-editor`、`cancel-home-goal-editor`、`save-home-goal(string,string)`、`clear-home-goal`、`open-home-discover`）；`app.slint` 660 行（上限 760）。
  - `HomePage.slint` 427 行：ScrollView 顶部新增「今日阅读目标」卡片（今日阅读时长/字数、目标摘要/进度、未设目标显示「未设置目标」、设置/修改展开内联分钟/字数输入 + 保存目标 + 清除目标；两项留空走清除提示）；最近阅读空态增加「去发现」按钮；错误条 `stale` 时附「（显示的是上次成功内容）」；0 值正常显示；卡片高度 closed 146px / editing 184px（修复初版 112px 进度行溢出）。
  - `bindings/home.rs` 402 行：投影今日/目标/过期态与输入，`source_label` 按 `active_source_key` 查找显示名；打开首页与刷新前调用 `ensure_local_date_summaries()`；目标编辑/保存/清除接线与失败保留编辑态；`open_home_book` 失败同时写 `home_error` 与 `error_text` 且不改变路由（`open_reading_inner` 仅 `Ready` 后 `replace(Route::Reader)`）；错误文案去重（首轮实现出现「打开书籍失败：打开书籍失败」，自查时改为已含前缀不再重复拼接）。
  - `ui_model.rs` 补齐 `WindowUiExt` 属性 getter/setter 与 4 个目标回调转发；`HomePage` 绑定 `open-home-discover()` → `ExploreUi.navigate-discover()`。

## 2. 改动文件

**Core**（`crates/xy-reader-core/`）
- 新增 `src/time/{mod.rs,local_date_provider.rs}`、`src/settings/reading_goal.rs`、`src/settings/usecases/{load_reading_goal.rs,save_reading_goal.rs}`；
- 修改 `src/settings/{mod.rs,ports/settings_repository.rs,usecases/mod.rs}`、`src/reader/reading_session.rs`、`src/reader/ports/reading_session_repository.rs`、`src/reader/usecases/load_reading_home.rs`、`src/search/book_search_result.rs`、`src/lib.rs`。

**Data**（`crates/xy-reader-data/`）
- 修改 `src/settings/{settings_repository.rs,mod.rs}`、`src/reader/source/reading_session_store.rs`、`src/reader/repository/reading_session_repository.rs`、`src/lib.rs`。

**Platform**（`crates/xy-reader-platform/`）
- 新增 `src/local_date.rs`；修改 `Cargo.toml`（`chrono = "0.4"`，离线 0.4.46）、`src/lib.rs`、`src/database/connection.rs`、`src/database/stores/{reading_session_store.rs,backup_store.rs}`、`src/database/tests.rs`（新增本地日期跨日与旧 UTC 行重建测试）。

**Feature**（`crates/xy-reader-feature/`）
- 修改 `src/home/{state.rs,feature.rs,mod.rs}`、`src/lib.rs`、`src/settings/appearance.rs`（测试 FakeRepo 补 trait 方法）。

**Host**（`crates/xy-reader-host/`）
- 修改 `src/{bootstrap.rs,lib.rs,error.rs}`（`HostError::Settings(String)`）、`tests/m_home_completion.rs`；新增 `tests/s_vs20_home_goal.rs`（7 项）。

**App（`apps/reader-slice/`）**
- 修改 `ui/page_ui.slint`（383 行）、`ui/app.slint`（660 行）、`ui/pages/HomePage.slint`（427 行）、`src/ui_model.rs`、`src/bindings/home.rs`（402 行）。

## 3. 接口与数据登记

- **模型**：`ReadingGoal`、`GoalProgress`、`DailyReadingTotals`（Core Reader/Statistics）；`HomeSourceOption`（Feature Home 只读模型）。
- **端口**：`SettingsRepository` 增 `load_reading_goal/save_reading_goal/load_stats_local_date_offset_min/save_stats_local_date_offset_min`；`ReadingSessionRepository` 增 `load_daily_totals/list_existing_book_totals`；新增 `LocalDateProvider`（Core `time/`，Platform `DefaultLocalDateProvider` 实现）。
- **用例**：`LoadReadingGoal`、`SaveReadingGoal`；`LoadReadingHome` 增注入 `Clock`/`LocalDateProvider`/`SettingsRepository` 并返回 `today/goal/goal_progress`。
- **Feature/Host 命令**：`HomeFeature::open_goal_editor/cancel_goal_editor/save_reading_goal/clear_reading_goal`；`ensure_local_date_summaries()` 由 Host 在启动、恢复备份、打开/刷新首页时调用。
- **数据/迁移**：无新表、无新迁移，schema 仍 **v11**；`app_settings` 新增 key `"reading.goal"`（JSON `{version:1,daily_minutes,daily_words}` 或清除时 `"null"`）与 `"stats.local_date_offset_min"`（JSON 整数分钟）；`reading_sessions` 权威明细语义不变，`reading_daily_stats` 可按本地日期重建；`app_settings` 整表备份，恢复后触发重建。
- **UI 属性/回调**：`HomeUi` 13 属性/12 回调；`HomePage.slint` 427 行；无新增 Route/页面 ID/global。
- **文档同步**：`XY-SPEC-003 §2.12`、`XY-ARCH-005 §2.7/§3/§4.1/§4.2`、`XY-ARCH-007 §1/§2.3`、`XY-ARCH-008 §11.1`、`XY-ARCH-009 §1/§2.5`、`XY-SPEC-006 §1.1/§2.5/§2.6`、`XY-SPEC-007 §4.5/§4.6/§6`、`XY-SPEC-004` VS-20 范围注记、`XY-PLAN-006 §2/§3/§4`、`XY-PLAN-007 §5/§9`、`XY-IMPL-020 §15`、`XY-ENG-002 §6`、`XY-OVERVIEW-001`、总索引升 v4.34、`README.md`。

## 4. 统计与时间口径（实现锁定）

- **归日**：`stat_date` 以会话 `start_at` 的本地日期归属（跨午夜按开始时刻）；Session 重算不在 SQL 用 `date(...,'unixepoch')` 或 SQLite `localtime`，由注入的 `LocalDateProvider` 在 Rust 计算后写回。
- **重算触发**：Host 在启动、备份恢复、打开/刷新首页时比较当前偏移与 `"stats.local_date_offset_min"`；缺失、JSON 损坏、越界或偏移不一致均全量重算；成功后写当前偏移，失败保留旧标记并返回可读错误，下次重试；标记读取的存储错误不吞。
- **运行中边界**：不监听系统时区变更或午夜事件；`load()` 每次用当前时钟与 `local_date` 查询今日日期；跨午夜回到首页/刷新即可得到新日期，时区切换需经上述 Host 检查点触发重算。
- **备份恢复**：`backup_store::restore_snapshot` 使用 Store 同一 `LocalDateProvider`；`refresh_after_restore()` 先执行标记校验，确保旧备份（UTC 汇总）与跨时区备份都按当前本地日期重建。
- **进度**：时长 `floor(read_ms*100/(daily_minutes*60_000))`、字数 `floor(read_words*100/daily_words)`，均 clamp `0..=100`；未设项不显示进度；0 值显示「今日阅读 0 秒 · 0 字」等真实读数，不伪造。
- **14-1**：`refresh` 在已有成功内容时失败只写 `error/stale=true` 并保留推荐、源列表、选中 key；首次失败显示空态+错误（因统计读取成功，`loaded` 可能为 true，但推荐/源为空、`stale=false`，测试已按此锁定）。
- **14-3**：推荐源按 `source_key` 独立分组/筛选，`source_name` 仅展示；空/遗留 `source_key` 用合成键 `legacy-name:<source_name>` 兜底，不与既有 key 合并。
- **14-4**：首页最近阅读点击经 `open_reading(ReaderOpenTarget::Resume)`；仅 `ReaderStatus::Ready` 后才切换 `Route::Reader`；失败写 `home_error`/`error_text` 并停留首页。实测用缺章书点击最近阅读验证（截图 15/16）；当前未单列 Binder 单元测试，见 §7。
- **07-3**：最近阅读 SQL 先 `INNER JOIN books`/`book_id IS NOT NULL` 过滤后 `LIMIT 3`，已删书不占名额；空态「去发现」跳发现页。

## 5. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `apps/reader-slice` `cargo fmt --all --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **119 passed / 0 failed**（Core 22 / Data 5 / Platform 11 / Feature 4 / Host 77；较 VS-19 的 106 新增 13：Core 5 + Platform 1 + Host 7） |
| `cargo test --workspace --offline` | **257 passed / 0 failed**（较 VS-19 的 244 新增 13） |
| `cd apps/reader-slice && cargo test --offline` | **12 passed / 0 failed** |
| `cd apps/reader-slice && cargo build --offline` | 通过、**零告警** |
| `python3 tools/ui_gate.py` | 通过：`app.slint=660 行；errors=0 warnings=0`（上限 760） |

新增/更新的自动化覆盖：
- Core 5 项：目标范围边界与清除态、JSON 往返/未知版本/负值拒绝、进度向下取整与 clamp、固定偏移跨午夜/负偏移归日；
- Platform 1 项（测试内多断言）：东八区 12-25/12-26 跨 UTC 日界归日、旧 UTC 日汇总行被全量重算替换、偏移标记 null/读写；
- Host `s_vs20_home_goal` 7 项：目标进度与真实会话一致/清除/非法校验、跨重启保留目标且不覆盖 `appearance.settings` 与 `reader.settings`、跨午夜+偏移变更+重建失败保留旧标记重试+损坏标记触发重算、备份恢复重建与标记校验、刷新失败保旧/首次失败空态、同名源不同 `source_key` 独立筛选（含 legacy 空 key）、最近阅读先过滤已删书再截断 3 本；
- Host 既有 `m_home_completion` 更新到 `HomeSourceOption`/`active_source_key` 断言；全量既有测试回归通过；
- 自查补强：损坏偏移标记按缺失处理（触发重算并覆盖为当前偏移，而非永久阻塞启动），Host 测试同步断言。

## 6. 界面实测（Xvfb `:100` + Openbox，`docs/test/evidence/vs-20/`）

> 环境：Xvfb `:100` screen 1920x1080；主数据目录 `/tmp/vs20-data`（由 VS-19 数据复制），另用 `/tmp/vs20-broken-data` 注入缺章书验证 14-4 与旧汇总重算；应用 `XINGYUE_SLICE_DATA_DIR=... ./apps/reader-slice/target/debug/xingyue-reader-slice`；窗口截图先 `import -window root` 再按客户区裁剪。浅色主题；目标示例先设 30 分钟/2000 字，后改每日 1 分钟验证非零进度。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 1280×800 首次进入首页（无目标/无最近） | 「今日阅读目标」卡片显示「今日阅读 0 秒 · 0 字」「未设置目标」+「设置目标」；最近阅读空态含「去发现」；概览 0、推荐列表正常 | `01_home_1280_light_unset.png` |
| 展开目标编辑表单 | 点击设置展开内联分钟/字数输入与「保存目标」「清除目标」，卡片无溢出 | `02_home_1280_goal_editing.png` |
| 保存目标（30 分钟 / 2000 字） | 卡片显示「每日 30 分钟 · 每日 2000 字」、进度「时长达成 0%」「字数达成 0%」；高度 146px 无截断 | `03_home_1280_goal_set.png` |
| 重启持久化 | 杀进程重开，目标仍为 30 分钟/2000 字；`appearance.settings`/`reader.settings` 未被覆盖（自动化同断言） | `04_home_1280_goal_persist_after_restart.png` |
| 阅读后回首页（5 秒） | 今日阅读 5 秒 · 0 字、最近阅读 1 本、阅读记录 1 条；推荐正常 | `06_home_1280_progress_recent.png` |
| 再次打开编辑 | 输入预填 30 / 2000，可修改或清除 | `07_home_1280_edit_prefilled.png` |
| 改为每日 1 分钟后 | 今日 5 秒 / 目标 1 分钟，显示「时长达成 9%」（仅时长目标） | `08_home_1280_progress_minutes.png` |
| 推荐源切换（示例源/备用源） | 顶栏/按钮显示「推荐源：星阅示例源」，推荐 2 条；切到「星阅备用源」推荐 1 条；按 `source_key` 独立 | `09_home_1280_source_example.png`、`10_home_1280_source_alt.png` |
| 960×700 断点 | 首页可见目标卡片、推荐、最近阅读与记录；ScrollView 可滚动，无横向溢出 | `11_home_960x700.png` |
| 720×520 顶部/滚动到底 | 目标卡片与推荐可读；向下滚动可见推荐剩余、最近阅读与阅读记录，滚动条可见、无内容丢失 | `12_home_720x520_top.png`、`13_home_720x520_scrolled.png` |
| 720×520 展开目标表单 | 分钟/字数输入与保存/清除按钮同排可读，未溢出 | `14_home_720x520_goal_editing.png` |
| 缺章书 + 旧标记缺失启动重建 | 注入无章节书与会话并删除偏移标记后启动：启动重算显示「已读 1 本 · 累计 1 分钟 · 0 字」，最近阅读置顶「缺章测试书」 | `15_home_broken_recent_before_click.png` |
| 点击缺章书（14-4） | 顶部显示红色错误条「打开书籍失败」，仍停留首页（路由未进阅读页），其余首页内容保留 | `16_home_open_broken_stays_home_with_error.png` |

> 证据目录 `docs/test/evidence/vs-20/` 共 15 张。**已知既有现象**：960×700 与 720×520 的左侧 `AppNavigation` 紧凑态中文标签换行偏挤（"书/书架"等），属 VS-19 已落地的紧凑导航样式，非 `HomePage` 溢出；本轮未改导航，列为后续 UI 优化项。未单独截图深色主题首页：`HomePage` 全部使用 `Theme.*` token 并通过 `ui_gate` 规则 6，深色 token 已由 VS-19 验证。

## 7. 自查与复核

- **分层**：`time/` 与 `settings/reading_goal.rs` 为 Core 纯可移植模型/端口；`chrono` 仅 Platform 使用；Feature 只依赖 Core 用例/端口；UI 只经 Host/Feature 状态与 Binder；未引入 `let _ =`。
- **无新表/迁移**：schema v11 不变；仅 `app_settings` 两个 key 与可重建汇总 `reading_daily_stats` 语义修正；`reading_sessions` 明细未改。
- **数据一致性**：`insert_session` 与两套重建、备份恢复共用同一 Rust 聚合函数与同一 provider；`read_words=SUM(word_count)` 未误用列；备份恢复后校验偏移标记；失败不写新标记保留旧值可重试；损坏/越界标记按缺失触发重算。
- **UI 范围**：仅首页目标卡片、空态「去发现」、错误条 stale 文案与回调接线；无新增 Route/全局；`app.slint` 660 行低于 760 且通过规则 6（无硬编码颜色/字号）。
- **测试/构建**：两 workspace fmt 通过；五 crate 119、根 257、切片 12 全通过；切片构建零告警；`ui_gate.py` 0 errors/0 warnings。
- **未单列项**：14-4 未新增 Binder 层独立单测，现有锁定方式为 `open_reading_inner` 现有 `Ready` 守卫 + Binder 失败分支 + 缺章书实测（15/16）；如后续要求可补轻量路由单测。

## 8. 已知边界与不做项

1. **P4 未全量**：连续天数卡片与「关闭显示首页」开关不在 VS-20 范围（`XY-PLAN-007 v1.3 §9` 待确认），不宣称 P4 全量完成。
2. **运行中时区/午夜事件**：不监听系统时区变化事件；时区切换依赖启动、备份恢复、进入/刷新首页时的标记比较触发全量重算；跨午夜以会话 `start_at` 归属，回首页/刷新后今日读数更新。
3. **跳过独立固定日期实现**：测试用 `FixedOffsetLocalDateProvider { offset_minutes }` 纯算术归日，未另建 `FixedLocalDateProvider { date }`，语义等价并在 Core 单测锁定跨日/负偏移。
4. **最近阅读点击 vs 阅读记录点击**：最近阅读点击直达阅读并在失败时停留首页；阅读记录条目点击沿用既有打开书架详情行为，不在本切片调整。
5. **深色截图与 Windows**：首页深色未单列截图（token 与门禁覆盖）；未在 Windows 实机验证。
6. **紧凑导航标签换行**：960/720 下既有 `AppNavigation` 紧凑态中文换行偏挤，未在本切片修改。
7. **示例源/真实源**：推荐源仍为夹具/示例源；真实网络/JS 源接入仍按 `XY-ARCH-010` 后续推进。

## 9. 复核结论

- **VS-20 单切片闭环完成**；下一阶段为 **VS-21 词典查词应用**（先完成选词入口原型评审，见 `XY-PLAN-007 v1.3 §6/§9`）。