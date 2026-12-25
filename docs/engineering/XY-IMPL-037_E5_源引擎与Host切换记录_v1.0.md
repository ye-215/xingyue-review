# XY-IMPL-037：E5 `xy-reader-source` 源引擎与 Host 切换实现记录 v1.0

> 日期：2026-12-25｜阶段：`XY-PLAN-014 §5 E5`（对应 `XY-PLAN-013` M4 子集）｜状态：✅ E5 检查项完成，**待用户确认进入 E6**
> 约束：不改 `apps/reader-slice/ui/**`、不改 UI 桥与 `.slint`、不改数据库 schema（仍 v11、无 `0012+` 迁移）；旧 `xy-source`/`xy-js`/`xy-rule`/`xy-net` 与 `source_bridge` 保留供 `Legacy` 回退、词典与订阅；`EngineBackend` 仅 Host 内部构造开关，UI 无开关。
> 证据：`docs/test/evidence/engine-slice/e5/s7_source_bench_20261225.{md,json}`。

## 1. 结构与依赖

- 新建 `crates/xy-reader-source`（根 membership 22 → **23**；源码 23 个 `.rs`、全部 29 个 `.rs`，共 **5246 行**，最大文件 **378 行** ≤ 400 门禁）：`config / scope / cpu / health / source_map / cache / scheduler / failure / clean / blocking / engine / search_batch / search_batch_runner / sync / lib` + `pipeline/{mod,request,eval,fetch,list,search,detail,content}`；测试拆为 `tests/source_pipeline_{core,failures,content}.rs`（共 14 项）+ `tests/harness/mod.rs`；示例 `examples/s7_source_bench/{main,support}.rs`。
- 依赖矩阵（实际 `Cargo.toml`）：`xy-reader-source → xy-reader-model + xy-reader-rule`；第三方 `tokio`（rt/rt-multi-thread/sync/time/macros）、`serde`、`serde_json`、`regex`；dev-dependencies `xy-reader-js`（仅 JS 搜索/ajax 集成测试）与 `tempfile`。**不直接依赖 `xy-reader-net`/`xy-reader-js` 生产依赖**，网络/JS/缓存均经 `HttpFetcher`/`JsEvaluator`/`SourceCache` 端口注入，也不依赖任何旧 `xy-*`。
- `xy-reader-model` 新增 `ports/source_cache.rs`：`SourceCache`（`get`/`put`）与 `MemorySourceCache`（测试/无持久化装配），`ports/mod.rs` 导出。
- Host `Cargo.toml` 新增 `xy-reader-source` 与 `regex = "1"`；新增 `src/engine_backend.rs`（`EngineBackend { Legacy, Native }`，`#[default] Native`）、`src/native_source/{mod,cache,discovery,chapter}.rs`；`bootstrap.rs` 按 backend 分支装配并保留 Legacy 路径；`lib.rs` 新增 `open_with_engine_backend` / `open_in_memory_with_engine_backend`，旧入口默认 `Native`。
- `tools/engine_gate.py` 依赖白名单同步：`xy-reader-source` 允许内部依赖更新为 `model + rule`（dev 允许 `js`），矩阵说明与 `XY-ENG-002` 对齐。

## 2. `xy-reader-source` 实现

- **`SourceEngine`**：`SourceEngine::new(config, raw_http, js, cache)`（便捷，内部建调度器/作用域）与 `with_parts(config, scheduler, http, js, cache, scope)`；提供 `compiled_for`、`compile_key_for`、`invalidate_compilation`、`compilation_stats`、`health_snapshot`、`health_all`、`reset_health`、`warm_source`、`compiled_snapshot`。`CompiledSource` 缓存键为 `(IR_FORMAT_VERSION, compiler_version, source_hash)`，源变更/版本键变化重编译，`invalidate_compilation` 可清空。
- **五段管线**：`search`（含 fallback/explore 回退）、`explore`（静态 JSON/`名称::url` 行/`@js:`/`<js>` 模板）、`detail`、`toc`（分页 `nextTocUrl` 与章节 URL options）、`content`（分页、`replaceRegex`、清洗与最短正文校验）。正文清洗在 `clean.rs`：去 script/style/注释/标签、块级换行、HTML 实体解码、`normalize_paragraphs`、`effective_char_count` 与 `##p##r##` 替换链；少于 50 个有效字符返回 `Parse`（`正文过短（n < 50 字符）`）。
- **规则求值**：`pipeline/eval.rs` 在 CPU 池执行 `RuleExecutor::eval_string/eval_list/eval_field`，`build_context` 注入 source/base_url/vars/key/searchKey/page/js/headers/book/chapter/js_lib；`pipeline/fetch.rs` 负责单次 HTTP、空正文/403/503/429 归一与原始 JS 求值（`@js:`/`<js>` exploreUrl）。修正 URL options `headers` 解析（原多包一层导致丢失），并验证章节 options 请求头（`X-Source-Opt`）到达真实请求。
- **URL 模板口径**：`searchUrl`/`exploreUrl` 走 `TemplateContext::Url`，`{{...}}` 只允许 JS 表达式并依赖 `JsEvaluator`（`xy-reader-js` 注入 `key`/`searchKey`/`page`）；`StageEnv` 的 `vars` 不能替代 URL JS 求值，`search_rule_with_js_pool_evaluates` 与 `java_ajax_*` 用 JS 池验证。
- **调度与并发**：`SourceScheduler` 实现 `priority_order`（stage rank：Content 0 / Search 等 1 / Warm 2 → `manual_order` ASC → `weight` DESC → `respond_time_ms` ASC（0 视为未知排后）→ name/url）与三层许可：全局在途源（`max_inflight_sources`）、每源作业（`max_jobs_per_source`）、每 host 请求（`max_requests_per_host`）；许可只包单次 HTTP 请求，不跨 JS/子任务等待持有。`ScheduledFetcher` 接入 `java.ajax` 与主抓取，同 host 共用请求门；限额=1 + `java.ajax` 不死锁测试通过。
- **CPU 池与阻塞池**：`CpuPool` 有界 worker（默认 `min(cpu_workers)`，可经 `EngineConfig` 降档，Android 预留配置位）；`blocking.rs` 提供进程内惰性共享固定 OS 线程阻塞池（`CpuPool`，cores×2 clamp 4..16）专门执行同步 `HttpFetcher::fetch`，避免 `NetHttpFetcher` 在 tokio 上下文返回 `Unsupported`（`tokio::spawn_blocking` 线程也不同属于非 tokio 上下文，已实测并纠正）。
- **取消**：`AppScope` 应用级取消 + 每请求 `SourceCancel` + 超时派生 `derive_cancel`；`search_batch` 在取消时收集器立即 `Err(Cancelled)` 不等待后台慢抓取；`fetch_spec` 在 HTTP 返回后再次检查取消并映射 `Cancelled`；取消任务只计健康度 `cancelled`、不写失败、不写库/不刷 UI（E5 未改库/UI）。
- **失败归一化与健康度**：`failure.rs` 将 `HttpFailureKind::{Network,Timeout,Cancelled,Challenge,RateLimited,Unsupported}` 与 `HttpFailure` 状态码（403/503→`Challenge`、429→`RateLimited`、其余≥400→`Network`）、规则错误（`RuleErrorCause`）统一为 `SourceFailure`；URL 去 query/fragment，不泄漏响应片段。健康度口径：`Cancelled` 只计 `cancelled`，离线/退后台只计 `exempted`，`Challenge`/`RateLimited` 独立计数，`Network/Timeout/Rule/Parse/Script` 计失败与连续失败，`Unsupported/Platform` 不计；有 `failure_normalization_and_health_counting` 等测试覆盖。
- **多源搜索合批**：`search_batch`/`search_batch_with_updates` 返回 `Result<SearchBatchOutcome, SourceFailure>`（仅父/应用取消返回 `Err`；全源失败返回 `Ok` + 空 items + failures）；按输入源顺序聚合、按 `book_url`（`decode_detail_key`）去重；流式批次 `SearchBatchUpdate { batch_index, items, completed_sources, total_sources, final_batch }` 按窗口（默认 120ms）/满 `batch_max_items`（默认 8）刷新，**最后一个源完成立即刷尾批**（E5 修复原先等待窗口导致 wall 多 ~120ms 的问题），每批新增去重项之和等于最终去重结果。
- **`SyncSource`**：同步桥（内部 tokio runtime + mpsc 阻塞等结果）供 Host 主线程与同步端口调用，覆盖搜索/详情/目录/正文并测试取消；`lib.rs` 导出全部公开类型（配置、调度、CPU、健康、清洗、失败、五段管线类型、`SyncSource` 等）。

## 3. Host 切换与 Native 适配

- `engine_backend.rs`：`EngineBackend::{Legacy, Native}`，默认 `Native`；Host 内部构造参数，不暴露 UI。
- `native_source/mod.rs`：`build_native_engine*` 组装 `SourceScheduler` → `NetClient::new(NetConfig::source_compat(), MemoryCookieStore)` → `NetHttpFetcher` → `scheduled_fetcher` → `HostRuleBridge` → `JsPool(JsPoolConfig::default(), EnginePorts{http: Some(gated), cookies, rule: Some(bridge)})` → `SourceEngine::with_parts(..., AppScope::new())` → `SyncSource`。Native 复用 E3 JS 池、E4 网络栈与 E2 规则引擎，并共享内存 Cookie store。
- `native_source/cache.rs`：`HostSourceCache` 实现 `SourceCache`，key 为 `source_content:<fnv>`、blob 路径 `source_raw/<fnv>.txt`，写 `CacheEntry kind="chapter"`（随现有章节缓存/清全部回收，无新表/迁移）；读失败按未命中处理，写失败尽力不阻断。
- `native_source/discovery.rs`：`NativeBookDiscovery` 实现 `BookDiscoveryPort`；仅启用文本源、跳过 `fixture://`；空 URL/名称与非法类型映射 `Unsupported`；`search_books` 走 `sync.search_batch` 返回模型结果与 failures；`load_book_detail` 解码 `[source_key, book_url]`、按 id/source_url 找启用非夹具源并 `sync.load_detail`；`fetch_chapters` 复用同源键；`resolve_book_url` 复刻旧逻辑（`bookUrlPattern` 正则优先、非法正则记 `Rule` 并跳过、其余启用源逐个尝试、保留最后失败）。
- `native_source/chapter.rs`：`NativeChapterSource` 实现 `ChapterSourceAdapter`；拒绝夹具、按 `book.source_key` 找启用源、`ensure_text`、`sync.load_content` 返回清洗正文，错误映射 `DataError::SourceFailure`。
- `bootstrap.rs`/`lib.rs`：在线后端按 `backend` 分支（Legacy 保留 `LegacySourceDiscovery` / `LegacyChapterSource`）；`source_bridge`、`CompositeBookDiscovery`、`HostChapterSourceRouter` 未改；提供带 backend 的内部装配与 `open_with_engine_backend`/`open_in_memory_with_engine_backend`；旧入口默认 `Native`。离线/夹具路径不变，`EngineBackend::Legacy` 仍可通过构造参数显式回退。

## 4. 行为回归、灰度与回退演练

- R-1 真实书源验收集 `u_p3_real_source_host` **2 passed**（默认 Native）：本地回环站点含 `@js:` 搜索「剑来JS」、详情/目录、加书架/更新目录、正文「少年推开木门」、换源失败 friendly 且不含 `SECRET_B_SNIPPET`、全失败/部分失败 friendly 且不回落夹具。
- 新增 `tests/e5_native_source_host.rs` **3 passed**：`default_native_backend_full_online_flow`（Native 全链路 + 清缓存后重开阅读器 Ready）、`legacy_backend_fallback_drill_still_works`（显式 `EngineBackend::Legacy` 全流程回退演练通过，无数据回滚）、`native_reader_async_entrypoints_regression`（Native 下依次 `begin_open` → `begin_next_chapter` → `begin_previous_chapter` → `begin_jump_in_book(1,2)` → `begin_retry_current` → `begin_open_at(book_id,1,0)`，每步 `task.run()` + `finish_chapter_load` 并断言章题/offset）。
- 灰度顺序（① 静态 HTML 无 JS → ② `@js:` → ③ `java.ajax` → ④ 编码/重定向/超时/限流边界 → ⑤ 多源并发/换源/缓存清理/Reader 全部异步路径 → ⑥ 默认 Native）：①–⑤ 由 `xy-reader-source` 14 项集成测试、R-1 2 项、E5 Host 3 项与既有 Host 套件/切片 18 项覆盖；⑥ 默认已切 `Native`，`Legacy` 可显式回退并已演练。未做旧 `xy-source` 与 Native 的逐阶段自动差分（E2 S-3 只覆盖规则引擎；行为等价由相同规则的 R-1/夹具/Host 测试与既有测试套件保障）。
- **UI 零改动**：`git diff --name-only -- apps/reader-slice/ui` 为空；`app.slint=686`；`tools/ui_gate.py errors=0 warnings=0`；`RequestGenerations` 9 槽位于 `apps/reader-slice/src/async_tasks.rs` 未改，切片 18 项测试通过。

## 5. S-7 子集与主线程耗时

- 基准命令：`cargo run -p xy-reader-source --release --example s7_source_bench -- --out docs/test/evidence/engine-slice/e5/s7_source_bench_20261225.json`（Linux x86_64 / 2 核 / release / 进程内模拟网络）。证据：`docs/test/evidence/engine-slice/e5/s7_source_bench_20261225.{md,json}`。
  - 20 源并发（含 1 个 `java.ajax` 源）：20/20 成功、3 个流式批次、P50 **53 ms**、P95 **85 ms**、max 99 ms、wall 117 ms；21 次 HTTP 与 host 门计数 21；阻塞池峰值 4；ajax 源名 `ajax-书19`；健康度 20 源全成功。
  - CPU 池饱和（20 源 × 100 书 × 4 字段 = 8000 次字段抽取）：1 worker 下 2000 条/0 失败，P50 140 / P95 178 / wall 185 ms；4 workers 下 P50 122 / P95 164 / wall 170 ms（短测单次，仅量级）。
  - 取消：慢请求模拟 300 ms，30 ms 取消后批次立即返回 `Cancelled`（取消后响应 0 ms），不等待在途慢抓取。
  - 内存：进程 VmRSS 3.84 MB → 9.88 MB（20 源后 +6.04 MB）→ 14.38 MB（CPU 饱和后）；含惰性线程/分配器保留，仅近似。
- **与 E1 基线比较**：E1 仅有规则评估微基准，无 20 源搜索基线；`xy-reader-rule` 在 E5 未改，规则热路径继续沿用 E1/E2 不劣化结论。本子集作为 20 源并发/饱和/取消/内存基线写入 `XY-PLAN-013 §6`，**不宣称真实外网的跨引擎数值对比**。
- **Native vs Legacy 主线程单次调用耗时**（`e5_native_source_host --nocapture`，debug 测试构建，内嵌回环站点，3 次采样）：Native `search 32–35 ms / detail 9–14 ms / reader_open 19–21 ms`；Legacy `search 18–24 ms / detail 20–23 ms / reader_open 18–24 ms`。两者同量级，未出现主线程长阻塞；搜索含首次 JS/网络初始化，单次样本波动大，仅作 E5 观测记录，正式主线程压测/连接级取消仍由 `XY-PLAN-009` R-2 跟踪。
- 衔接注记（缺5）：**引擎对接未改 UI 桥/未改 `.slint`；连接级取消与压测证据由 R-2 跟踪**；`XY-IMPL-031`/`XY-IMPL-032` 的异步边界与 `RequestGenerations` 9 槽保持不变。

## 6. 测试与门禁（2026-12-25 实跑）

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-source` | **14 passed**：`source_pipeline_core` 5、`source_pipeline_failures` 4、`source_pipeline_content` 5（`source_pipeline.rs` 测试已按主题拆分，夹具在 `tests/harness/mod.rs` 以规避 G6） |
| `cargo test -p xy-reader-host --test u_p3_real_source_host` | **2 passed**（默认 Native，本地回环 R-1） |
| `cargo test -p xy-reader-host --test e5_native_source_host` | **3 passed**（Native 全流程、Legacy 回退演练、Reader 异步入口回归） |
| `cargo test --workspace` | **419 passed / 0 failed / 0 ignored**（105 个测试目标 = 84 个运行目标 + 21 个 Doc-tests；E4 基线 402 + E5 新增 source 14 + Host 3 = +17） |
| 切片 `cargo fmt -- --check` / `cargo test` / `cargo build` | 通过；18 passed；build OK |
| `cargo fmt --all -- --check` | 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0；members=23；`xy-reader-source` 29 个 `.rs`、最大 378 行；`xy-reader-net` 303 行、`xy-reader-rule` 368 行 |
| `python3 tools/ui_gate.py` | errors=0 warnings=0；`app.slint=686` |
| `python3 tools/engine_fixture.py --check` | OK（200 条夹具） |
| UI/DB 零改动 | `git diff --name-only -- apps/reader-slice/ui` 为空；无 `0012+` 迁移，schema v11；`apps/reader-slice/ui` 与数据库迁移文件无 diff |
| 依赖/结构检查 | `xy-reader-source` 生产依赖仅 model/rule + tokio/serde/serde_json/regex，不依赖平台/旧 `xy-*`/net；Host 新增 source+regex；无 `cfg(target_os)`；文件 ≤400 行、无万能目录/文件 |

## 7. E5 核查项对照

- [x] 行为回归：搜索/发现/详情/目录/正文结果与旧语义一致（R-1 回环 2 项 + 源引擎 14 项 + E5 Host 3 项 + 既有 Host/切片全量通过）；换源、缓存清理、加书架/更新目录覆盖。
- [x] 并发/死锁：限额=1 + `java.ajax` 不死锁（`java_ajax_with_limit_one_does_not_deadlock_and_uses_same_host_gate`）；许可不跨等待持有（源码审查：许可只包单次 fetch）；取消后不写库不刷 UI（源层无库/UI 调用，收集器立即返回；E5 无库/UI 改动）。
- [x] 健康度：`Cancelled`/离线/退后台不计失败；`Challenge`/`RateLimited` 计数有测试（`failure_normalization_and_health_counting` 等）。
- [x] 合批：20 源流式合批 3 批/按源顺序/去重/尾批立即刷新，无逐条抖动（`twenty_source_streaming_batches_order_and_dedupe` + S-7 证据）。
- [x] 排序：`manual_order`/`weight`/`respond_time_ms` 生效（`priority_order_respects_stage_manual_weight_respond`）。
- [x] 性能：S-7 子集（20 源 P50/P95、含 ajax、CPU 池饱和、取消、内存）写入 013 §6 与 E5 证据；与 E1 旧基线（规则微基准）关系按 §5 如实说明。
- [x] Host：Native/Legacy 均通过 R-1 冒烟（Native 默认 2/2；Legacy 回退演练 1/1）；用户界面无引擎开关。
- [x] UI 零改动：`ui/` diff 为空；`app.slint=686`；`ui_gate` 通过；无新增 Route/Overlay。
- [x] Reader 异步路径回归：`begin_open`/`begin_open_at`/`begin_jump_in_book`/`begin_retry_current`/`begin_next_chapter`/`begin_previous_chapter`/`finish_chapter_load` 在 Native 下全部通过；`RequestGenerations` 9 槽未改（切片测试通过）；不向工作线程传 `Window`/`Rc<RefCell<_>>`。
- [x] 主线程耗时/并发证据：Native/Legacy 打开/切章/重试/换源后打开走异步边界且无主线程长阻塞；单次调用耗时见 §5（debug 观测，R-2 补正式压测）；`save_progress`/会话读写未改。
- [x] `XY-IMPL-031`/`XY-IMPL-032` 衔接注记已写入 §5（未改 UI 桥/未改 `.slint`；连接级取消与压测证据由 R-2 跟踪）。
- [x] 结构：`xy-reader-source` 仅依赖 model+rule（端口注入 js/net，dev 依赖 js），无平台判断/旧 `xy-*`；`engine_gate.py` errors=0 warnings=0。
- [x] 回归：根 workspace 419 passed / 0 failed（105 个测试目标含 21 Doc-tests；≥310）、切片 18、两个 workspace `cargo fmt --check`、`ui_gate` 全过；无 `0012+` 迁移、schema 仍 v11。

## 8. 已知限制与后置

1. **传输面**：S-7 使用进程内 `MockFetcher` 固定时延，不含真实 DNS/TLS/外网站点；真实站点子集、Windows/Android 交叉与完整 S-7（启动、翻页帧时间）留 `XY-PLAN-009` R-2 / 后续。
2. **取消语义**：同步 `HttpFetcher` 端口在途阻塞请求无法立即中断，取消在返回边界生效；收集器对用户/应用取消立即返回，后台任务只记 `cancelled`。连接级取消留 R-2。
3. **等价验证**：E5 未做旧 `xy-source` 的逐阶段自动差分；以相同规则的 R-1/夹具/Host 测试和既有测试套件作行为回归，E2 S-3 仅覆盖规则引擎。
4. **缓存分类**：`HostSourceCache` 复用 `CacheEntry kind="chapter"` 以随现有章节缓存回收，无新表/迁移；若后续按 kind 统计要求更细分类，再随 store 收拢评估。
5. **耗时口径**：Host Native/Legacy 耗时来自 debug 测试内嵌回环 3 次单次采样，波动较大；不据此宣称 Native 更快，仅确认同量级且无主线程长阻塞。
6. **回退**：`EngineBackend::Legacy` 通过 Host 构造参数/装配入口显式启用（旧入口默认 Native）；UI 不暴露开关；回退无需回滚数据。

## 9. 下一步

- E5 全部核查项已勾选、代码/测试/证据/文档已落库；按计划退出条件等待用户确认后进入 **E6 1.0 发布衔接、G0 Go/No-Go 与冻结**（`XY-PLAN-014 §5 E6`，与 `XY-PLAN-009` R-7 合并）。
