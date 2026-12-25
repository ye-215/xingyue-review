# XY-IMPL-031：UI 在线接口异步化首切片实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-031 |
| 版本 | v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已完成（首切片）**：搜索、详情加载、目录更新、词典查词/重试、订阅刷新、首页推荐、换源候选与换源确认已迁出 UI 主线程；阅读页在线打开/切章/重试已由后续增量 `XY-IMPL-032` 完成 |
| 依据 | `XY-ARCH-011 v1.0 §1.1/§1.2/§2/§9/§10`、`XY-ARCH-008 v1.0`、`XY-ARCH-007 v1.2`、`XY-PLAN-009 §2/R-2`、`XY-IMPL-029 §8`、`XY-IMPL-030 §1/§6` |
| 结论 | App Shell 新增固定后台工作池与 UI 结果队列（`std::sync::mpsc` + Slint 16ms `Timer` 轮询）；在线 Feature 新增 `prepare_*` / `apply_*_result` 任务边界，原同步 API 保留给测试与兼容；UI Binder 提交任务时携带请求代次，重置/重新请求/关闭浮层后丢弃过期结果；切片 **17 passed**（新增任务池测试 1 项）、零告警，五 crate **171**、根 workspace **309**、`app.slint=686` 不变 |

## 1. 交付范围

**已完成：**

- **App Shell 异步任务边界**（`apps/reader-slice/src/async_tasks.rs`）：
  - `AsyncTasks`：4 个固定工作线程（`xy-ui-task-*`）+ 容量 256 的作业队列 + 容量 256 的结果队列；`spawn(job, apply)` 只接受 `Send + 'static` 的作业与结果，UI 回调签名 `FnOnce(T, &Rc<RefCell<AppState>>, &ReaderSliceWindow)` 只在 UI 线程执行；
  - 队列满时溢出到一次性线程并记录日志，结果仍回到 UI 队列，不在 UI 线程阻塞等待；
  - `install_task_polling`：16ms `Timer` 在 UI 线程批量取走完成回调并执行；返回的 `Timer` 由 `main.rs` 栈帧持有到窗口退出；
  - `RequestGenerations`：按操作维护 8 个代次槽（搜索、详情加载、目录更新、词典、订阅刷新、首页刷新、换源候选、换源确认），新请求/重置/关闭时递增，完成回调比对不等即丢弃；
  - 不把 `slint::Weak`、`Window`、`AppState` 或 `Rc<RefCell<_>>` 送入工作线程，避免跨线程共享 UI 对象。
- **Core 用例派生 `Clone`**（仅克隆 `Arc` 端口，不共享可变用例状态）：`SearchBooks`、`LoadBookDetail`、`UpdateCatalog`、`LookupDictionary`、`RefreshSubscription`、`FindBookSourceCandidates`、`SwitchBookSource`。
- **Feature 任务拆分**（原同步方法保留并由 `prepare + run + apply` 组成，既有单测与 Host 测试语义不变）：
  - `BookSearchFeature`：`prepare_search` / `apply_search_result` + `SearchTask`；
  - `BookDetailFeature`：`prepare_load` / `apply_load_result` + `DetailLoadTask`，`prepare_update_catalog` / `apply_update_catalog_result` + `DetailCatalogTask`；
  - `DictionaryFeature`：`prepare_lookup` / `prepare_retry` / `apply_lookup_result` + `DictionaryLookupTask`；
  - `SubscriptionFeature`：`prepare_refresh_source` / `apply_refresh_source_result` + `SubscriptionRefreshTask`（网络抓取与写库在后台；回填后在 UI 线程重载 sources/articles）；
  - `HomeFeature`：`prepare_refresh` 在 UI 线程做本地聚合并返回 `HomeRefreshContext` + `HomeRecommendationTask`，`apply_refresh_result` 回填推荐与错误，保留“失败保留旧推荐并标 stale”语义；
  - `BookSwitchFeature`：`prepare_load_candidates` / `apply_load_candidates_result` + `BookSwitchCandidatesTask`，`prepare_switch` / `apply_switch_result` + `BookSwitchConfirmTask`；候选加载与确认期分别显示“正在加载候选书源…”“正在切换书源…”。
- **UI Binder 接线**：
  - 搜索：提交后台搜索、清空旧结果并显示“正在搜索…”，完成后仅当前代次回填结果/部分失败/全部失败；打开搜索页重置时作废在途请求；
  - 详情：搜索与首页推荐进入详情时先进入详情骨架并显示“正在加载详情…”，后台完成后回填；加载/目录更新代次与当前 `detail_key`/`detail_book_id` 同时校验；
  - 词典：长按查词与重试改为后台任务；关闭词典浮层或离开阅读页时递增代次并清空，过期结果不再弹出；不暂停阅读会话、不改进度；
  - 订阅：刷新订阅源改为后台任务，期间提示“正在刷新订阅源…”，完成后更新 sources/articles 与结果消息；失败保留旧条目语义由 Core/Data 维持；
  - 首页：进入/刷新首页先展示本地统计与最近阅读，推荐源搜索走后台，失败保留旧推荐；
  - 换源：候选书源加载、确认切换均走后台任务；切换成功后的打开新目录仍调用原有阅读打开路径（见 §6）。
- **单测**：`async_tasks::tests::worker_runs_job_and_queues_callback_for_ui_drain` 验证后台作业执行并把回调排入 UI 队列；切片总测试 **17** 项。

**明确不做 / 留后续：**

- `ReaderFeature` 在线路径：打开书籍/指定章节、上一章/下一章、目录跳转、重试当前章仍在 Slint 回调内同步调用 `reader_mut().open/open_at/next_chapter/previous_chapter/switch_chapter_index/retry_current`，最长仍可阻塞到单请求超时；需在下一增量（本记录 §6）完成异步化后再宣称“在线链路不再阻塞 UI 主线程”。
- 换源成功后调用 `open_reading` 仍同步进入上述 Reader 路径；候选与换源本身已异步，但打开新目录仍受 Reader 阻塞。
- Explore 目前依赖夹具源与本地缓存，未接真实发现源；未来接真实源时必须复用本任务边界。
- 未做 Xvfb/真机点击实测、未测 UI 主线程单次事件耗时/并发搜索压力；按 `XY-ARCH-011 §6.1` 不宣称性能阈值已达标。
- 任务取消采用“代次丢弃结果 + 不更新状态”，未对底层 HTTP 做连接级中断；过期请求仍会在后台完成并写库（订阅/目录更新），但不会回填 UI 或污染新请求状态。
- 后台任务队列满时一次性溢出线程仅为防卡死兜底，未形成长期并发配额/背压指标。

## 2. 线程与数据流

```text
UI 回调（Slint）                    固定工作池（4 线程）                    UI Timer（16ms）
  ├─ 校验并递增代次 token
  ├─ prepare_*() 置 Loading 并取任务快照 ──► task.run()（网络/JS/SQLite 写）
  ├─ 立即投影 Loading/本地快照               │
  └─ tasks.spawn(task, apply)                └─ send(AppCallback) ──────────► drain()
                                                                                ├─ 比对 token/当前键
                                                                                ├─ apply_*_result()（UI 线程）
                                                                                └─ 投影 Slint 属性 / 路由刷新
```

- 后台任务只持有 Core 用例克隆（内部均为 `Arc<dyn Port>`/`Arc<Store>`），不持有 Feature、AppState 或 Slint 对象。
- SQLite 写入在后台线程经既有 `Mutex<Connection>` 串行化；UI 线程仅做本地读取/投影与 Feature 状态更新。
- 过期判定：搜索/详情/目录更新/词典/订阅/首页/换源各有独立 token；词典关闭、搜索重置、详情切换同时触发对应 token 递增；换源打开新列表同时作废旧确认。

## 3. 修改文件

| 层 | 文件 | 说明 |
|---|---|---|
| Core | `crates/xy-reader-core/src/{search,dictionary,library,subscription}/...` 7 个用例文件 | 派生 `Clone` |
| Feature | `crates/xy-reader-feature/src/search/mod.rs`、`book_detail/mod.rs`、`dictionary/{feature,mod}.rs`、`subscription/{feature,mod}.rs`、`home/{feature,mod}.rs`、`book_switch/{feature,mod}.rs`、`lib.rs` | 任务类型与 `prepare/apply` 方法、模块导出 |
| Shell/UI | `apps/reader-slice/src/async_tasks.rs`（新增）、`app_state.rs`、`main.rs` | 工作池、结果队列、轮询定时器、代次槽 |
| Binder | `apps/reader-slice/src/bindings/{search,book_detail,home,reader,subscription,book_switch}.rs` | 在线调用迁移、Loading 提示、过期丢弃 |
| 文档 | 本记录、`XY-ARCH-011`、`XY-ARCH-007`、`XY-PLAN-009`、`README.md`、`00-项目文档总索引.md`、`XY-OVERVIEW-001` | 状态、约束与边界同步 |

## 4. 验证

| 项目 | 命令 | 结果 |
|---|---|---|
| 五 crate 测试 | `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **171 passed / 0 failed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 83） |
| 根 workspace | `cargo test --workspace --offline` | **309 passed / 0 failed** |
| 切片测试 | `cd apps/reader-slice && cargo test --offline` | **17 passed / 0 failed**（含 `async_tasks` 1 项） |
| 切片构建 | `cd apps/reader-slice && cargo build --offline` | 通过、零告警 |
| 格式 | 根与切片 `cargo fmt --all --check` | 通过 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686`（上限 760），0 errors / 0 warnings |

## 5. 与既有语义一致性

- 搜索状态机（全部失败/部分失败/空/正常）与错误文案不变；
- 详情节加载/更新目录的 `BookDetailState`/`BookDetailActionState` 取值不变；
- 词典 `DictionaryState` 六态与错误展开不变；
- 订阅刷新失败仍由 `RefreshSubscription` 写失败状态并保留旧条目，`apply_refresh_source_result` 仅在成功后重载文章；
- 首页刷新失败保留旧推荐并标 `stale`；14-4 打开阅读失败停留首页的行为属于 Reader 路径，本切片未改；
- 换源失败保留旧来源与目录由 `SwitchBookSource` 事务语义维持，`apply_switch_result` 只更新提示/错误字段。

## 6. 剩余边界与下一步

1. **ReaderFeature 异步化（已完成，见 `XY-IMPL-032`）**：拆出 `ReaderChapterTask` / `ReaderChapterOutcome` / `ReaderOpenAction` 与 `begin_*` / `finish_*`，新增 `reader_load` 代次槽；打开/切章/目录/书签/重试与换源后打开均已迁出 UI 主线程，`save_progress`/`finish_session` 仍在 UI 线程执行。
2. **换源成功后的阅读打开（已完成，见 `XY-IMPL-032`）**：已改走 `open_reading_async`，移除同步阻塞。
3. **取消与压力**：补充快速切页/连续搜索/订阅刷新并发压测与主线程事件耗时采样，写入 `XY-PLAN-009 R-2` 证据。
4. **后续在线入口**：Explore 接真实源、导入 URL 等其他可能触网入口统一复用 `AsyncTasks` + 代次模式。

## 7. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | 首切片完成：新增 UI 后台任务池/轮询/代次；搜索、详情/目录、词典、订阅、首页推荐、换源候选/确认异步化；切片 17 项测试通过；Reader 在线路径与压力/取消证据留后续 |
