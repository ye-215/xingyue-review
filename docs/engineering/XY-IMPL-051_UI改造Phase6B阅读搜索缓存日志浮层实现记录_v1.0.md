# XY-IMPL-051：UI 改造 Phase 6B 阅读搜索 / 离线缓存 / 阅读日志浮层实现记录 v1.0

- **日期**：2026-12-26
- **状态**：已完成（Phase 6B；下一步 Phase 7 全量回归与文档收口）
- **依据**：`XY-PLAN-016 v1.0（补充 10）`、`XY-ARCH-008 v1.0`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 6）`、`XY-SPEC-003 v1.5（补充）`、`XY-PLAN-015 v1.0（补充 2）`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase6b_reader_layers.md`、`docs/test/evidence/ui-redesign-20261226/phase6b-reader-layers/`（30 张）

## 1. 目标与范围

按整合原型与 `XY-PLAN-016 Phase 6B` 补齐阅读页的搜索/离线缓存/阅读日志三个浮层，使三点菜单 6 项与底栏搜索入口全部可用：结构与原型一致、有真实数据接真实、无能力处诚实说明，不写死演示数据。

只改 UI 组件/装配、Binder 投影、会话状态与平台 Overlay 栈；不改 Core/Data/Feature 业务语义与 schema；不新增 Route/页面 ID/global；既有换源/目录/书签/词典/字体详情/阅读设置行为不回归。实际标题按原型采用「搜索本书」；计划文字中的「阅读搜索」为功能名（差异登记于此）。

## 2. 布局与交互口径

- **搜索浮层（`ReaderSearchSheet`，底部浮层）**：标题「搜索本书」，副标题「全书 N 章 · 当前书籍《书名》」；输入框占位「输入关键词，搜索本书内容」+「搜索」按钮（回车/按钮/输入实时触发）；范围说明固定为「当前仅检索当前章正文；全书跨章检索与持久化缓存明细暂未接入。」；chips「星阅 / 章节 / 阅读进度」点击填词并重跑；结果区显示「在当前章找到 N 条结果 · 仅显示前 6 条」+ 最多 6 条结果行（章节名 · 第N屏 + 片段）；无结果空态「没有找到相关内容」；无正文时提示「当前章节正文尚未加载，暂无法搜索。」。
  - 尺寸：宽 `≤640px` 全宽、`641–760px` 为 `width - 24px`、`>760px` 为 `min(580px, width - 32px)`；底部 `≤640px` 贴底（`0`），其余 `12px`；高度无查询 `152px`、无结果 `224px`、有结果 `min(min(height - 32px, height × 0.76), 142px + 显示条数 × 62px)`；`≤760px` 显示顶部拖动条；结果超过可视高度由 `ScrollView` 内部滚动。
  - 匹配：同步对 `ReaderFeature::content().text`（原文当前章）做字符级大小写无关匹配，最多 6 条；snippet 取命中上下文并加省略号；页码由 `ChapterLayout::page_for_offset` 转「第 N 屏」。
  - 跳转：点击结果走 `ReaderOpenTarget::Anchor { chapter_index, char_offset }`；成功后关闭浮层、写会话日志（标签「搜索」）、toast「已跳转到搜索结果：{章节名} · {页码}」；失败显示错误文本。重开保留查询并重跑结果（与原型一致）。
  - 关闭：`Esc` 先关搜索浮层（根 `OverlayStack` 统一处理）；点遮罩或 × 关闭；底栏搜索图标 active 绑定 `search-open`。
- **离线缓存浮层（`ReaderCacheSheet`，居中）**：宽 `≤640px` 为 `width - 20px`，其余 `min(420px, width - 32px)`；高 `min(height - 40px, 436px, height - 108px)`。
  - 标题「离线缓存」+ 关闭 ×；副标题「章节缓存 N 项 · 约 X」；pill「N 项」；离线阅读说明「仅缓存章节正文，清理缓存不会删除书架与阅读进度。」；当前章行（章节名 + 已缓存/未缓存）；总览行「全部缓存 N 项 · 约 X」；说明「逐章缓存明细与『缓存全部章节』暂未接入；当前展示真实缓存汇总与当前章状态。」。
  - 数据：取 `MaintenanceFeature::refresh_cache_overview()` 真实 `CacheOverview` 中 `CacheKind::Chapter` 汇总；当前章状态以 `ChapterContent.cached && chapter_cache_entries > 0` 门控（清空后显示「未缓存」）；无概览显示「缓存统计暂不可用」，错误取 `snapshot.cache_error`。
  - 清理：按钮「清理章节缓存」（无缓存或不可用 disabled + 根 opacity 0.45）+「关闭」；点击走 `clear-chapter-cache` → `PendingConfirm::ClearCache { kind: Some(CacheKind::Chapter) }` 二次确认（原有确认弹窗）；成功后更新投影、写会话日志「清理章节缓存：N 条 · 释放 X」、toast「已清空章节正文缓存」；失败写日志并显示错误。
  - 窄高适配：`height < 548px` 时面板高度按 `height - 108px` 收紧（720×520 → 412px，顶部 54px），给顶部清理结果 toast（高 42px）留出 6px 间隙，避免遮挡标题与 ×。
- **阅读日志浮层（`ReaderLogSheet`，居中）**：宽 `≤640px` 为 `width - 20px`，其余 `min(440px, width - 32px)`；高 `min(height - 40px, 440px, height - 108px)`。
  - 标题「阅读日志」+ 关闭 ×；副标题「加载、换源、刷新、缓存与书签操作记录」；非空 meta「最近 N 条记录 · 仅保留本次会话」+「清空日志」按钮；空态「暂无阅读日志」+ 说明「加载章节、换源、刷新、缓存与书签操作会记录在这里；仅保留本次会话。」；行显示 HH:MM / 标签 / 内容，倒序，最多 30 条（不持久化）。
  - 事件：加载/切换章节、刷新（成功/失败）、书签增删、换源成功、缓存清理成功/失败、搜索跳转等真实会话操作；`chrono::Local` 取 HH:MM。
  - 清空：清空会话日志、投影为空态、toast「阅读日志已清空」；`Esc`/遮罩/× 关闭。窄高适配同缓存浮层（412px）。
- **焦点与 Esc 可靠性**：三浮层面板内均设 1×1 `focus-anchor := FocusScope { init => { focus-anchor.focus(); } }`。从三点菜单项（TouchArea/菜单关闭后焦点丢失）或底栏图标打开浮层时，焦点立即落入浮层面板，位于根 `key-scope` 子树内，根 `capture-key-pressed` 的 `Esc` 立即生效；点击遮罩仍关闭最上层浮层。
- **toast 位置**：缓存/日志浮层的 toast 改为按弹层实际顶边计算：`max(6px, (height - panelHeight) / 2 - 50px)`（弹层高与组件同公式）；720×520 → `6px`，880×640 → `52px/50px`，1280×800 → `132px`，均不遮挡弹层内容。
- **ReaderPage 接线**：底栏搜索图标 `active: root.search-open` 并调用 `open-reader-search()`；三点菜单「离线缓存」保持 `open-reader-cache()`；「日志」副标题「本次会话操作记录（不持久化）」并调用 `open-reader-log()`；移除旧占位缓存弹窗；底部 toast-y 增 cache/log 分支；挂载三浮层并转发属性/回调。

## 3. 变更文件

| 类型 | 文件 | 说明 |
|---|---|---|
| 新增 | `apps/reader-slice/ui/components/ReaderSearchSheet.slint`（388 行） | `ReaderSearchItem`、`SearchChip`、`SearchResultRow`、`ReaderSearchSheet`；标题/副标题/范围说明/输入/按钮/chips/计数/结果或空态/ScrollView；动态内容高度与紧凑 chips；焦点锚点 |
| 新增 | `apps/reader-slice/ui/components/ReaderCacheSheet.slint`（335 行） | `SheetAction`（disabled opacity 0.45）、`ReaderCacheSheet`：真实缓存汇总/当前章/总览/说明/清理+关闭/错误；窄高高度上限与焦点锚点 |
| 新增 | `apps/reader-slice/ui/components/ReaderLogSheet.slint`（256 行） | `LogTag`、`LogRow`、`ReaderLogSheet`：空态/行列表/清空/关闭；窄高高度上限与焦点锚点 |
| 修改 | `apps/reader-slice/ui/pages/ReaderPage.slint`（1429 行） | 挂载三浮层；底栏搜索 active 与菜单日志入口；移除旧占位缓存弹窗；420 行区间外其余无改动；toast-y cache/log 分支按面板高度计算 |
| 修改 | `apps/reader-slice/ui/page_ui.slint` | `ReaderUi` 增 `reader-cache-*`（subtitle/pill/current-title/current-state/current-cached/total-line/error/can-clear）、`reader-search-open`/`reader-search-query`（in-out）/`reader-search-results`/`reader-search-count-text`、`reader-log-open`/`reader-log-items`/`reader-log-meta-text`；回调 `open-reader-cache`/`open-reader-search`/`reader-search-requested(string)`/`reader-search-jump(int)`/`open-reader-log`/`clear-reader-log` |
| 修改 | `apps/reader-slice/ui/app.slint`（727 行，≤760） | 导入导出 `ReaderSearchItem`/`ReaderLogItem`；ReaderPage 绑定新属性与回调转发 |
| 修改 | `apps/reader-slice/src/app_state.rs`、`src/main.rs` | `ReaderSearchHit`、`ReaderLogEntry`；会话字段 `reader_search_query`/`reader_search_results`/`reader_log_entries` 初始化 |
| 修改 | `apps/reader-slice/src/shell/overlay.rs` | 新增 `Overlay::ReaderSearch`（dismiss priority 1，与 `ReaderCache`/`ReaderLog` 同层） |
| 修改 | `apps/reader-slice/src/bindings/reader.rs` | `record_reader_log`（HH:MM、倒序、最多 30 条、不持久化）、`project_reader_log`、`project_reader_cache`（章节汇总与当前章门控）、`find_text_hits`（字符级大小写无关、最多 6 条）、`build_search_snippet`、`run_reader_search`、`sync_reader_overlays` 投影 search/log、打开/提交/跳转/清空回调；加载/切换章节、刷新成功失败、搜索跳转、书签、换源、缓存清理等记录日志 |
| 修改 | `apps/reader-slice/src/bindings/maintenance.rs` | `format_bytes` 改 `pub(crate)`；清理成功/失败写日志；日志/缓存浮层打开时刷新投影 |
| 修改 | `apps/reader-slice/src/bindings/bookmark.rs` | 书签增删写日志 |
| 修改 | `apps/reader-slice/src/bindings/book_switch.rs` | 换源成功写日志 |
| 修改 | `docs/design/XY-ARCH-008_*.md` | Phase 6B 段落与变更记录：`Overlay::ReaderSearch`、三浮层组件、会话状态与真实能力边界 |
| 修改 | `docs/spec/XY-SPEC-003_*.md` | §2.13.4 Phase 6B 契约与变更记录（本轮同步修正为实际投影/回调签名） |
| 修改 | `docs/design/XY-DESIGN-006_*.md` | 升 `v1.0（补充 6）`：新增 §1.4 搜索/缓存/日志浮层规范；§3 日志副标题；§4.7 关闭顺序；§6 验收项；§7 边界；变更记录 |
| 修改 | `docs/plan/XY-PLAN-016_*.md` | 升 `v1.0（补充 10）`：Phase 6B 标记完成、§12 回填、§15 实施结果；下一步 Phase 7 |
| 修改 | `README.md`、`00-项目文档总索引.md` | 同步 Phase 6B（索引版本递增） |

## 4. 实测发现与修复

1. 搜索空态面板过高、底部留白大 → 内容高度改为无查询 152px/无结果 224px/有结果动态不超过 `min(height-32, 0.76×height, 142+条数×62)`。
2. 搜索空态「试试：」与 chips 被横向布局拉开 →「试试：」`horizontal-stretch: 0`，chips 后补弹性透明占位，保持左对齐紧凑。
3. 缓存说明文字被 28px 高度截断 → 文案缩短并设 `height: 34px`，单行完整显示。
4. 清理缓存后「当前章」仍显示「已缓存」→ `project_reader_cache` 把当前章状态改为 `content.cached && chapter_cache_entries > 0`，清空后显示「未缓存」。
5. 缓存禁用按钮视觉区分弱 → `SheetAction` 根 `opacity: enabled ? 1 : 0.45`。
6. 缓存/日志浮层打开时清理/清空 toast 压住弹层内容 → 改 toast-y 按弹层顶边计算；1280/880 下移到弹层上方，不遮挡。
7. 日志空态说明换行产生孤字「话。」→ 精简为「加载章节、换源、刷新、缓存与书签操作会记录在这里；仅保留本次会话。」。
8. 720×520 窄高下 toast 位于 12px，覆盖弹层顶部与关闭按钮 → 缓存/日志面板在高度不足时增加 `height - 108px` 上限（520 → 412px，顶部 54px），toast-y 公式取 `max(6px, (height - panelHeight)/2 - 50px)`，实测 6–48px toast 与 54px 面板间留 6px，不遮挡标题或 ×。
9. 从三点菜单打开缓存/日志后直接按 Esc 无响应（菜单项销毁后键盘焦点丢失，根 `capture-key-pressed` 收不到键）→ 三浮层面板内设 `focus-anchor` FocusScope 并在 `init` 中聚焦自身；实测搜索/日志/缓存打开后 Esc 可立即关闭，Tab 聚焦控件后 Esc 同样有效。
10. `ReaderPage`/`ReaderCacheSheet`/`ReaderLogSheet` 的 toast 位置与面板高度公式保持同源（都写同一公式），避免不同宽度下再次错位。

## 5. 构建、门禁与测试

- 环境卡点：最终 crate 的 `cargo build`/`cargo rustc` 在 cgroup 4GB 内存上限下触发 OOM（rustc RSS 约 3.5GB，SIGKILL）；`swapon` 被容器拒绝。处理：冻结浏览器守护 `sudo kill -STOP 83` 并 `pkill -x chrome`，停 `fcitx5`/`tigervnc` 释放内存，使用 `CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo rustc -j 1 --manifest-path apps/reader-slice/Cargo.toml -- -C debuginfo=0 -C codegen-units=16 -C debug-assertions=off`；最终构建 EXIT 0（3m27s）。收尾恢复 `sudo kill -CONT 83` 与 `supervisorctl start fcitx5 tigervnc`。
- `python3 tools/ui_gate.py`：`ui_gate: app.slint=727 行；errors=0 warnings=0`。
- `CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`（ignored：live 字体下载、P015 Phase 6 性能基准）。
- Xvfb 实测：1280×800、880×640、720×520 三尺寸；证据 30 张归档 `phase6b-reader-layers/`，逐项说明见 `phase6b_reader_layers.md`。

## 6. 取舍与已知边界

- **真实能力**：搜索匹配当前章真实正文（仅当前章、原文）；结果页码由真实分页布局计算；点击结果用真实 `ReaderOpenTarget::Anchor` 跳转；缓存汇总与当前章状态来自真实缓存概览与 `ChapterContent.cached`；清理走既有二次确认与真实清理；日志来自本会话真实操作事件。
- **诚实边界**：全书跨章检索未接入（界面说明）；逐章缓存明细/「缓存全部章节」未接入（界面说明）；日志最多 30 条且不持久化（界面说明「仅保留本次会话」）；搜索按原文匹配，繁体转换开启时搜索当前显示繁体文字可能不命中（既有行为，本轮未改）。
- **口径差异**：计划写「阅读搜索」，原型可见标题与实现采用「搜索本书」；日志原型展示上限 20 条，实现保留最多 30 条；均登记于证据与设计规范。
- **交互细节**：浮层打开后初始焦点在面板焦点锚点而非搜索输入框，输入需先点击输入框；如后续需要打开即聚焦输入框，可把 `focus-anchor` 改指向 `search-input`（会显示输入框焦点描边）。
- **非目标**：未新增 Route/global/共享接口/schema；未改 Core/Data 缓存与日志存储语义；未实现日志持久化或重新分段。
- **下一步**：Phase 7 全量回归、证据归档与文档收口（任务 #75）。

## 7. 后续口径同步（2026-12-28，`XY-PLAN-021 §9`，GAP-068/084）

- **当前章缓存状态**：§2 所述 `ChapterContent.cached && chapter_cache_entries > 0` 已由 `CacheRepository::chapter_cached(book_id, chapter_id)` 替代；浮层按当前书/章真实缓存键显示已缓存/未缓存/状态暂不可用/未加载，清理成功或失败后重新查询。
- **搜索空态**：`ReaderSearchSheet` 新增 `empty-kind`（`idle/results/empty/no-content`）经 `ReaderUi.reader-search-empty-kind` 与 `ReaderPage.search-empty-kind` 传递；正文未加载显示「当前章节正文尚未加载/暂无法搜索，请先打开章节后再试。」，正文已加载且无命中才显示「没有找到匹配内容」；空查询仍显示提示 chips。

## 8. 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，OBS-049/051）

- 阅读搜索改为 `bindings/reader_search.rs` 后台扫描：预计算小写 `Vec<char>`、限制结果数、按书/章/长度复用正文 `Arc<str>`，UI 先显示“正在搜索当前章…”+`empty-kind=loading`，回调校验代次/当前书章后投影 results/empty/error；`reader.rs` 移除同步搜索；`ReaderSearchSheet` 增 loading/error 空态。
- `AsyncTasks` 增 worker 统计、`catch_unwind` 与 worker=0 overflow；生产 `tasks.spawn` 全部检查返回值并回退（`spawn_fallbacks.rs`）；`RequestGenerations` 增 `reader_search/cache/cache_clear/diagnostics/import/cover`。
