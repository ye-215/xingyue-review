# XY-IMPL-028：真实源接入准备 P2b 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-028 v1.0 |
| 日期 | 2026-12-25 |
| 阶段 | `XY-PLAN-008 v1.0` **P2b JS 打开** |
| 依据 | `XY-PLAN-008 v1.0 §5–§7`、`XY-ARCH-010 v1.0 §4.3/§5/§6`、`XY-ARCH-011 v1.0`、`XY-ENG-002 v1.0`、`XY-SPEC-003 v1.4` |
| 结论 | Platform 生产引擎已注入 `QuickJsEvaluator` 并安装 `xy-rule` JS 钩子；搜索/详情/目录/正文的 `@js:` 规则、URL 模板与章节正文脚本可在零外网 MockFetcher 下执行；JS 异常统一映射为 `Script`，取消令牌可中断规则钩子内死循环，外层超时/取消优先于内部脚本错误。五 crate **166 passed**（Core 31 / Data 16 / Platform 30 / Feature 10 / Host 79；较 P2 的 163 新增 3）、根 workspace **304 passed**、切片 **16 passed** 且构建通过、`tools/ui_gate.py` 通过（`app.slint=686`，0 errors / 0 warnings）。P3（Host 双轨接线/UI 提示）、P4（真实词典/订阅/兼容回归）未开始 |

## 1. 范围与结论

- **P2b Platform JS 打开（已完成）**：
  - `crates/xy-reader-platform/Cargo.toml` 新增旧引擎依赖 `xy-js`；allowlist 事实更新为 `xy-reader-platform -> {xy-domain, xy-net, xy-source, xy-js}`（`xy-rule` 仍经 `xy-source` 传递，Platform 源码不直接 import `xy-rule`）。
  - `source_bridge/mod.rs` 新增 `production_engine(HttpClient)`：调用 `xy_js::install_js_hook()`，构造 `Arc<dyn JsEvaluator>`（`QuickJsEvaluator::new()`），以 `SourceEngine::new(http, Some(js))` 返回。`LegacySourceDiscovery::with_default_http` 与 `LegacyChapterSource::with_default_http` 统一改走该入口。
  - 规则字段/列表/正文的 `@js:` 通过 `xy-js::QuickJsEvaluator` 钩子执行；每次调用新建隔离 QuickJS Runtime，沿用基线超时 **3000ms**、内存上限 **64MB**（`xy_js::DEFAULT_TIMEOUT_MS` / `MEMORY_LIMIT_BYTES`）；`js_lib` 仅在 `js_lib_enabled=true` 时映射进入旧引擎。
  - **取消传播**：`xy-rule::Env` 新增 `cancel: Option<CancelToken>`；`xy-source::StageContext` 在构造时注入当前阶段 `CancelToken`；`xy-js::rule_js_hook` 读取该令牌并调用 `eval_js_with_cancel`，使规则钩子内的 `@js:` 死循环/长脚本能被源任务取消或超时中断。
  - **错误分类**：`xy-domain` 新增 `JS_SCRIPT_ERROR_PREFIX`；`xy-js::rule_js_hook` 将脚本失败包装为该前缀字符串；`XyError::rule` 识别前缀后转换为 `XyError::Script`，确保字段级 `@js:` 异常不会误归类为 `Rule`。`xy-rule::js_input_degradable` 先剥离前缀再判断输入解析降级，保持原有 JSON 空输入降级行为。
  - **外层超时/取消优先**：`source_bridge/errors.rs::call_with_timeout` 收到内部错误后先检查父取消与 deadline；若外层已取消/超时，映射为 `Cancelled`/`Timeout`，不被内部 JS 被中断产生的 `Script` 覆盖。
  - **线程边界**：搜索走 `SourceEngine::search_batch` 的受控并发工作线程（默认上限 4）；详情/目录/正文走 `call_with_timeout` 工作线程；JS 不在调用线程直接执行。对外同步接口仍会等待结果/外层超时，Host 接线时须在后台任务调用（P3）。
- **明确不做（留后续）**：P3 Host `CompositeBookDiscovery` 双轨路由、在线正文路由、搜索/换源部分失败 UI 提示与 1280×800/720×520 实测；P4 真实词典规则执行器、真实 RSS/Atom 抓取与旧引擎兼容回归；真实外网与自签证书验证仍留 P3；未新增独立 JS 线程池（当前搜索并发上限 4，详情/目录/正文每请求一个受超时约束工作线程）。

## 2. 改动文件

**Platform**（`crates/xy-reader-platform/`）
- `Cargo.toml`：新增 `xy-js` 直接依赖；
- `src/source_bridge/mod.rs`：新增 `production_engine`（安装钩子 + `QuickJsEvaluator`）；更新模块注释为 P2b 启用 JS；
- `src/source_bridge/discovery.rs`、`chapter.rs`：`with_default_http` 改用 `production_engine`，更新注释；
- `src/source_bridge/errors.rs`：`call_with_timeout` 外层取消/超时优先判定；
- `src/source_bridge/tests.rs`：新增 `engine_with_js`、`js_source` 与 3 项 JS 测试。

**旧引擎（仅支撑 JS 取消与错误分类，不改对外契约）**
- `crates/xy-domain/src/error.rs`：新增 `JS_SCRIPT_ERROR_PREFIX`；`XyError::rule` 识别前缀转 `XyError::Script`；
- `crates/xy-rule/src/state.rs`：`Env` 新增 `cancel: Option<CancelToken>`（默认 `None`）；
- `crates/xy-rule/src/rule.rs`：`js_input_degradable` 剥离脚本错误前缀后再判断；
- `crates/xy-source/src/context.rs`：`StageContext::base` 注入 `env.cancel = Some(cancel.clone())`；
- `crates/xy-js/src/lib.rs`：`rule_js_hook` 读取 `Env.cancel` 并调用 `eval_js_with_cancel`，失败时附加 `JS_SCRIPT_ERROR_PREFIX`。

**文档**
- 修改 `XY-PLAN-008`（状态/现状基线/下一步/§6.1 实施进展/依赖 allowlist/变更记录）、`XY-ARCH-009`（平台能力矩阵 JS 行）、`XY-ARCH-010`（现状与变更记录）、`XY-ARCH-005`（Platform `source_bridge` 依赖与进展）、`XY-ARCH-007`（目录树注释）、`XY-SPEC-003`（§2.12 注记与变更记录）、`README.md`、`XY-OVERVIEW-001 v1.7`、`00-项目文档总索引.md`（v4.40）；新增本记录 `XY-IMPL-028`。

## 3. 接口与依赖登记

- **Platform 构造入口**：`LegacySourceDiscovery::with_default_http` / `LegacyChapterSource::with_default_http` 使用 `HttpClient::new()` + `QuickJsEvaluator`；测试继续通过 `with_engine` 注入 MockFetcher/无 JS 或 JS 引擎。
- **JS 执行基线**：单任务 3s 超时、64MB 内存上限、每任务独立 QuickJS Runtime；脚本异常/超时/超内存映射 `XyError::Script` → `SourceFailure.kind=Script`（带 phase/stage、rule、message、snippet≤2048）；取消映射 `Cancelled`；外层超时映射 `Timeout`（`timed_out=true`）。
- **错误分类补充**：字段级 `@js:` 异常经 `JS_SCRIPT_ERROR_PREFIX` 在 `XyError::rule` 转为 `XyError::Script`；不改变非 JS 规则错误仍为 `Rule`。
- **依赖 allowlist 事实**：`xy-reader-platform` 直接依赖旧 crate `{xy-domain, xy-net, xy-source, xy-js}`；`xy-rule` 由 `xy-source` 传递引入，Platform 源码未直接 import；退出条件：XY-IR/新执行引擎落地后移除旧引擎依赖。Core/Data/Feature/Host/App 未新增旧 `xy-*` 边。
- **数据/迁移**：无新表、无新迁移，schema 仍 **v11**；UI/Route/主题/`app.slint` 未改。

## 4. 验证记录

| 验证项 | 结果 |
|---|---|
| 五 crate 测试 `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **166 passed, 0 failed**：Core 31 / Data 16 / Platform 30 / Feature 10 / Host 79（Platform 较 P2 的 27 新增 3 项 JS 测试） |
| 旧 crate 回归 `cargo test -p xy-domain -p xy-rule -p xy-js -p xy-source --offline` | 全部通过（包含取消/JS/规则/源链既有测试；`xy-js` 3s 死循环/超内存/取消、`xy-source` 27 项集成测试保持通过） |
| 根 workspace `cargo test --workspace --offline` | **304 passed, 0 failed**（较 P2 的 301 新增 3） |
| 切片 `apps/reader-slice` `cargo test --offline` / `cargo build --offline` | **16 passed, 0 failed** / 构建通过 |
| `python3 tools/ui_gate.py` | 通过：`app.slint=686` 行（冻结上限 760），errors=0 warnings=0 |
| 格式 | 根 workspace 与切片 workspace `cargo fmt --all --check` 均通过 |

**P2b 新增测试清单**（`crates/xy-reader-platform/src/source_bridge/tests.rs`）：

- `js_rules_execute_for_search_url_and_all_rule_stages`：搜索 URL `@js:` 拼接、搜索 name/author 字段脚本、详情 name 脚本、目录 chapterName 脚本、正文 content 脚本（追加段落）全链路通过；
- `js_exceptions_map_to_script_not_rule`：URL `@js:` 抛异常与字段级 `@js:` 抛异常均映射 `SourceErrorKind::Script`（非 `Rule`），保留 stage/rule/message；
- `js_timeout_and_cancel_are_bounded_with_short_injection`：断言默认 `3_000ms`；以 `JsRequest.timeout_ms=50` 注入验证执行器超时 → `XyError::Script`；以 `SourceRequestContext::new(60)` 验证目录 JS 死循环按外层 `Timeout` 返回；父取消在 40ms 触发时，URL `@js:` 与规则钩子 `@js:` 死循环均快速返回 `Cancelled`（<700ms，不等 3s 默认超时）。

## 5. 自查与复核

- **分层与依赖**：旧引擎类型与 `xy-js` 仅在 Platform `source_bridge` 内部使用；Core/Data/Feature/Host/App 无新增旧依赖；`xy-rule` 新增 `Env.cancel` 只使用 `xy-domain::CancelToken`（既定依赖），未引入新 crate；未新增 `let _ =` 吞错。
- **行为保持**：无 JS 的既有 16 项 `source_bridge` 测试保持通过（`engine_with(..., None)` 路径保留用于回归）；UI/切片/Host 现有行为与测试不变；`with_default_http` 仍使用 `HttpClient::new()`（非 permissive），未隐式网络调用。
- **错误语义**：字段级 JS 异常不再误报 `Rule`；规则钩子取消时内部返回的错误被外层 `call_with_timeout` 的 `Cancelled`/`Timeout` 覆盖；`response_snippet` 仍 ≤2048 字符，不含正文全文/Token。
- **线程边界**：搜索在 `search_batch` 工作线程执行（默认并发 4）；详情/目录/正文在 `call_with_timeout` 工作线程执行；未在调用线程直接执行 JS。对外同步等待特性与 P2 一致，Host 接线时须置于后台任务（P3）。
- **用例自查修正**：测试过程中发现目录调用未传 `toc_url` 时旧引擎按 `book_url` 回退导致 JS 规则未触发，已修正测试显式传 `/toc/1`；发现外层超时/取消被内部 `Script` 覆盖，已在 `call_with_timeout` 修正优先级并复测通过。
- **文档同步**：`XY-PLAN-008`、`XY-ARCH-009/010/005/007`、`XY-SPEC-003`、`README.md`、`XY-OVERVIEW-001`、`00-项目文档总索引.md`（v4.40）已同步；未把真实外网、Host/UI 接线、真实词典/订阅或 Windows/Android 实机标为完成。

## 6. 已知边界与后续

1. **真实外网未验证**：JS 测试全部使用 MockFetcher；自签证书、站点反爬、限流、代理与真实站点编码留 P3 实机验证。
2. **Host/UI 仍未切换**：切片仍走 `SampleSource`/夹具；Host 双轨路由、在线正文分支、搜索部分失败/全部失败提示、换源失败保留旧源与 UI 实测归 P3。
3. **同步接口与线程池**：适配器方法为同步阻塞接口，当前依赖 `search_batch` 并发上限与 `call_with_timeout` 单请求工作线程；尚未建立独立有界 JS 线程池（`XY-ARCH-010 §6` 参考 3 线程），P3 Host 接线时按需统一调度/限流。
4. **脚本执行细节**：`@js:` 钩子默认 3s；规则钩子内取消可中断死循环；超内存由 `xy-js` 既有 64MB 限制覆盖，测试用短超时注入以避免拖慢测试。`js_lib` 仅在 `js_lib_enabled=true` 时生效。
5. **词典/订阅/兼容**：`FixtureDictionaryExecutor` 与订阅夹具保持原状，真实词典/订阅/兼容回归归 P4。
6. **架构门禁**：`tools/ui_gate.py` 通过，但 `XY-ENG-002` 依赖边 allowlist 自动检查尚未落脚本；本记录与 `XY-PLAN-008` 已登记 `{xy-domain, xy-net, xy-source, xy-js}` 事实与退出条件。
7. **平台范围**：仅 Linux 开发环境构建/测试；Windows/Android 新壳未验证，平台能力矩阵对应行仅标 Linux 🟡。

## 7. 复核结论

- **P2b 完成**：Platform 生产路径已打开 `QuickJsEvaluator`，JS 成功/异常/超时/取消与错误分类有单测锁定；五 crate **166** / 根 workspace **304** / 切片 **16** / `ui_gate` 通过（`app.slint=686`）。
- **下一步**：按 `XY-PLAN-008 §6` 进入 **P3（Host 双轨接线与 UI 失败提示）**；P3 完成后再按计划推进 P4（真实词典/订阅/兼容回归），之后进入 `XY-PLAN-009`。