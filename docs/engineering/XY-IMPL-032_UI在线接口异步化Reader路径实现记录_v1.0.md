# XY-IMPL-032：UI 在线接口异步化——Reader 路径实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-032 |
| 版本 | v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已完成（Reader 在线路径异步化）**：阅读打开/指定章节打开、上一章/下一章、目录跳转、书签跳转、当前章重试与换源成功后打开新目录全部迁出 UI 主线程；排版重排只作用于内存正文，不再触发网络补拉 |
| 依据 | `XY-ARCH-011 v1.0 §1.1/§1.2/§2/§9/§10`、`XY-ARCH-008 v1.0`、`XY-ARCH-007 v1.2`、`XY-PLAN-009 §2/R-2`、`XY-IMPL-031` |
| 结论 | Core `LoadChapter` 派生 `Clone` 并新增纯本地 `reflow`；Feature 新增 `ReaderChapterTask` / `ReaderChapterOutcome` / `ReaderOpenAction` 与 `begin_*` / `finish_*` 拆分边界，原同步 API 保留；UI 新增统一 `open_reading_async` + `reader_load` 代次槽，9 个打开阅读调用点全部迁移；切片 **18 passed**、五 crate **172 passed**（Host +1）、根 workspace **310 passed**、`app.slint=686` 不变 |

## 1. 交付范围

**已完成：**

- **Core（`crates/xy-reader-core/src/reader/usecases/load_chapter.rs`）**：
  - `LoadChapter` 派生 `Clone`（字段均为 `Arc` 端口或不可变配置）；
  - 新增 `LoadChapter::reflow(chapter, content, requested_offset, spec)`：只用量化后的章节标题与内存正文重新排版并 clamp 偏移，不访问内容端口、不重跑净化、不触网。
- **Feature（`crates/xy-reader-feature/src/reader/feature.rs` 与模块导出）**：
  - `ReaderChapterTask`：持有 `LoadChapter` 克隆、目标 `Book`/`Chapter`、请求偏移与 `LayoutSpec`；`run()` 在后台执行 `load_chapter.execute` 并返回 `ReaderChapterOutcome`；
  - `ReaderChapterOutcome`：保留目标章节、请求偏移与 `Result<LoadChapterResult, ReadingError>`，供失败时区分“打开失败进 Error 并保留目标章供重试”与“切章/跳转/重试失败保留旧正文/旧进度”；
  - `ReaderOpenAction::{Completed(ReaderStatus), Load(ReaderChapterTask)}`；新增 `begin_open` / `begin_open_at` / `finish_open`、`begin_jump_in_book`、`begin_retry_current`、`finish_chapter_load`、`begin_next_chapter` / `begin_previous_chapter`、`begin_switch_chapter_index`（并移除旧同步 `switch_chapter_index` 私有实现）；
  - `begin_open_at` 在恢复出目录后直接构建目标章加载任务，不再“先读续读章再切目标章”；目标章按章节序号字段优先、目录下标兜底定位；
  - `open` / `open_at` / `retry_current` / `next_chapter` / `previous_chapter` 保留为 `begin + run + finish` 的同步兼容入口，Host 既有测试语义不变；
  - `begin_jump_in_book` 面向已在阅读页的同书目录/书签跳转：提交前不改当前章节/正文/偏移；
  - `apply_viewport` / `apply_settings` 改为对内存正文调用 `LoadChapter::reflow`；无已加载正文（如打开失败态）时仅记录设置/视口并返回成功，等待用户重试或下次打开；
  - 章节加载/重试失败保持既有语义：`finish_chapter_load` 只写 `last_error`，不替换旧章节、旧正文、旧偏移、旧页码；成功统一置 `Ready` 并清错误。
- **UI（`apps/reader-slice`）**：
  - `RequestGenerations` 新增第 9 个代次槽 `reader_load`；打开/切章/跳转/重试/换源后打开共享同一代次，新动作自动作废旧结果；
  - 新增 `open_reading_async(state, window, target, preserve_forward, on_done)`：将目标转为 owned 数据后在 UI 线程 prepare，后台任务完成后回到 UI 线程 `finish_open` / `finish_chapter_load`；提交时记录来源路由，完成时同时校验 `reader_load` 代次与来源路由，用户已离开来源页时丢弃过期结果；
  - 同书目录/书签跳转在阅读器已 `Ready` 时走 `begin_jump_in_book` + `finish_chapter_load`：加载期间保留当前页面，成功后才替换并完成统一收尾，失败保留旧页面；
  - 统一收尾 `finish_open_success`：开始会话、更新 `last_reader_book_id`、清浮层/词典/选区/chrome/退出确认、替换路由（或保留前进栈）、刷新路由投影/浮层/阅读页；
  - `chapter_turn_async`：仅 `Ready/Error` 状态接受切章；提交前在 UI 线程保存旧章进度，后台返回成功后提交新章并再保存，失败保留旧章并走既有 `finish_page_action`；`Loading/Empty` 下忽略切章；
  - 当前章刷新：显示“正在刷新当前章…”，成功后保存进度并按结果提示；保存进度失败现在显式显示“保存阅读进度失败：…”（原先成功刷新但保存失败时不会提示）；
  - 迁移全部 9 个调用点并保留各自错误出口：书架打开、首页打开（14-4 失败停留首页）、详情页打开、书签页跳转、换源确认成功后的打开（失败回放换源快照并写 `switch_error`）、恢复启动路由还原、Alt+Right 前进恢复（保留前进栈）、阅读目录跳转、阅读书签跳转；
  - 换源成功后打开新目录改走 `open_reading_async`，不再同步阻塞；旧阅读会话结束仍发生在打开前，失败分支保持回放旧快照与提示；
  - `apply_settings` / `apply_viewport` 即使章节缓存已被清理，也只重排内存正文，不重新触网。
- **测试**：
  - 切片新增 `async_tasks::tests::request_generations_advance_independently_and_skip_zero`，验证 `reader_load` 与其它槽独立递增、回绕跳过 0；切片共 **18 passed**；
  - Host 新增 `c_reading_resume::local_reflow_and_in_book_jump_use_split_boundaries`：清空章节缓存后设置/视口重排不增加抓取次数且偏移不变；`begin_jump_in_book` 提交前保留旧章，任务完成提交后才切到目标章与偏移；五 crate 共 **172 passed**。

**明确不做 / 仍存边界：**

- `open_reading_async` 的失败回调保留在 UI 线程执行，但失败时不修改来源页状态；仅当任务仍在当前代次且来源路由未变化时才提交结果，被丢弃的任务不会回填 Feature 状态（阅读器可能停留在 `Loading` 中间态，下一次打开/切换会重新 prepare 覆盖）；
- 取消仍为“代次丢弃 + 不更新 UI 状态”，未接入连接级中断；过期在线请求仍会在后台完成并可能写入正文缓存；
- 同书目录跳转期间可继续翻页/触发下一章：`reader_load` 会作废旧跳转并基于当前显示章节计算下一章，属可接受交互，但未做按钮禁用或加载遮罩；
- 未做真实外网、Windows/Android 实机、UI 主线程单次事件耗时与并发压力实测；按 `XY-ARCH-011 §6.1` 不宣称性能阈值已达标；
- `save_progress` 与 `begin_session` / `finish_session` 仍在 UI 线程执行，属轻量本地 SQLite 操作，未迁后台。

## 2. 线程与数据流

```text
UI 回调（Slint）                          固定工作池（4 线程）                 UI Timer（16ms）
  ├─ next(reader_load) 取 token
  ├─ 记录来源路由
  ├─ begin_open/_at / begin_jump_in_book
  │  或 begin_next/previous_chapter / begin_retry_current
  │   └─ 返回 ReaderChapterTask ─────────► task.run()（取正文/净化/排版）
  ├─ tasks.spawn(task, apply)                 └─ send(AppCallback) ─────────► drain()
  │                                                                              ├─ 校验 token + 当前路由
  │                                                                              ├─ finish_open / finish_chapter_load
  │                                                                              └─ 成功收尾或错误回调（UI 线程）
```

- 后台任务不持有 `ReaderFeature`、`AppState`、`Slint` 对象；只持有 `LoadChapter` 端口克隆与 owned 章节数据。
- `apply_settings` / `apply_viewport` 在 UI 线程只做内存重排；打开失败无正文时不会借重排触发在线请求。

## 3. 修改文件

| 层 | 文件 | 说明 |
|---|---|---|
| Core | `crates/xy-reader-core/src/reader/usecases/load_chapter.rs` | `Clone` + 纯本地 `reflow` |
| Feature | `crates/xy-reader-feature/src/reader/{feature,mod}.rs`、`lib.rs` | 章节任务、打开动作、begin/finish 边界与导出；同步 API 保留；本地重排 |
| Shell/UI | `apps/reader-slice/src/async_tasks.rs` | 新增 `reader_load` 代次槽与单测 |
| Binder | `apps/reader-slice/src/bindings/reader.rs` | `open_reading_async`、`finish_open_success`、`chapter_turn_async`、目录/书签/刷新当前章迁移 |
| Binder | `apps/reader-slice/src/bindings/{bookshelf,home,book_detail,bookmark,book_switch,restore}.rs`、`apps/reader-slice/src/shell/window.rs` | 其余 7 个打开阅读调用点迁移，保留各自错误文案/恢复回退/换源快照回放/前进栈语义 |
| 测试 | `crates/xy-reader-host/tests/c_reading_resume.rs` | 本地重排不触网与书内跳转任务测试 |
| 文档 | 本记录、`XY-IMPL-031`、`XY-ARCH-011`、`XY-ARCH-007`、`XY-PLAN-009`、`README.md`、`00-项目文档总索引.md`、`XY-OVERVIEW-001` | 状态、验证基线、边界与索引同步 |

## 4. 验证

| 项目 | 命令 | 结果 |
|---|---|---|
| 五 crate 测试 | `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **172 passed / 0 failed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 84） |
| 根 workspace | `cargo test --offline` | **310 passed / 0 failed** |
| 切片测试 | `cd apps/reader-slice && cargo test --offline` | **18 passed / 0 failed**（新增 `reader_load` 代次单测 1 项） |
| 切片构建 | `cd apps/reader-slice && cargo build --offline` | 通过、零告警 |
| 格式 | 根与切片 `cargo fmt --all --check` | 通过 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686`（上限 760），0 errors / 0 warnings |

## 5. 与既有语义一致性

- 打开书籍/指定章节失败：仍停留来源页并返回具体错误，由各入口显示既有文案（打开书籍失败/打开阅读失败/打开章节失败/跳转书签失败/恢复上次页面失败/恢复阅读页失败/换源成功但打开新目录失败）；阅读器保持 `Error` 且保留目标章节，重试按钮可用；
- 打开失败不开始会话、不替换路由、不写入阅读进度；
- 章节切换失败：旧章节、旧偏移、旧正文保持不变，只更新 `last_error`；切章前的旧进度已先保存，失败后不会再保存新章进度；
- 换源失败仍保留旧来源与目录；换源成功后打开失败会回放换源快照并显示 `switch_error`；
- 14-4 首页打开阅读失败仍停留首页并同时设置首页错误与全局错误条；
- Alt+Right 恢复阅读页仍保留前进栈；启动恢复失败仍回落书架；
- 设置/视口变化保持字符偏移不变，排版失败回滚设置（设置路径）或保留旧布局（视口路径）；清缓存后不再借助重排静默联网。

## 6. 剩余边界与下一步

1. **性能与取消证据（`XY-PLAN-009 R-2`）**：在候选版本上测启动、内存、UI 单次事件耗时、快速切章/快速切页/连续搜索/订阅刷新并发，记录基线；按需把读者代次扩展为连接级取消与加载态禁用；
2. **在线入口复核**：Explore 接真实发现源、导入 URL、其他可能触网入口统一复用 `AsyncTasks` + 代次模式；
3. **`XY-PLAN-009` 启动**：UI 在线接口异步化阻塞项已清除，R-1～R-7 仍待用户确认启动，其中 R-5 架构门禁优先。

## 7. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | Reader 在线路径异步化完成：Core `LoadChapter::reflow`、Feature 章节任务与 begin/finish 边界、UI `open_reading_async` + `reader_load` 代次、9 个打开点与切章/跳转/重试/本地重排迁移；切片 18、五 crate 172、根 310、`app.slint=686` |