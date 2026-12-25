# XY-IMPL-035：E3 `xy-reader-js` JS 层实现记录 v1.0

> 日期：2026-12-25｜阶段：`XY-PLAN-014 §5 E3`（对应 `XY-PLAN-013` M2）｜状态：✅ E3 检查项完成，**待用户确认进入 E4**
> 约束：新 `xy-reader-js` 只依赖 `xy-reader-model` + 第三方库，不依赖旧 `xy-*`；旧 `xy-js` 保留为回退；本阶段不切 Host 生产路径、不改 UI/DB/Route/Overlay。
> 证据：`docs/plan/spike-reports/E3-JS-API-对照表.md`；`docs/test/evidence/engine-slice/e3/{js_pool_bench_20261225,js_ajax_bench_20261225}.{md,json}`。

## 1. 结构与依赖

- `crates/xy-reader-js`（根 `Cargo.toml` members 加入，共 21 个 member）：`src/{lib,pool,worker,runtime_eval,job,prelude,html,t2s,t2s_data}.rs`（21 个 `.rs`、3440 行），`src/host/{mod,args,hash,cipher,legacy_cipher,text,archive,dispatch_state,dispatch_text,dispatch_crypto,dispatch_rule,dispatch_io}.rs`；`src/t2s_data.txt`（4048 条）/`src/s2t_data.txt`（2607 条）外置数据，保持新引擎单文件 ≤400 行（rustfmt 后最大 `src/job.rs` 294 行）。
- 依赖矩阵：`xy-reader-js → xy-reader-model`（唯一内部依赖）+ `rquickjs 0.13`（Android 目标保留 bindgen 特性）、`serde_json`、`sha1`/`sha2`/`md-5`/`hmac`/`hex`/`base64`/`aes`/`cbc`/`des`/`encoding_rs`（旧宿主编码/摘要/对称加密能力迁移；ECB 在 `legacy_cipher.rs` 本地宏实现）、`chrono`、`uuid`、`regex`、`url 2`、`zip 2.6.1`、`sevenz-rust 0.6.1`、`scraper 0.24`；不依赖 `xy-js`/`xy-net`/`xy-rule`/`xy-domain`，`tools/engine_gate.py` errors=0 warnings=0。
- `xy-reader-model` 端口扩展：`JsEvalRequest` 增 `#[serde(skip)] cancel: Option<SourceCancel>`；新建 `ports/js_bridge.rs`（`RuleContentKind`/`RuleEvalRequest`/`RuleItem`/`RuleBridge`、`HttpFailureKind`/`HttpFailure`/`JsHttpRequest`/`JsHttpResponse`/`HttpFetcher`/`CookieStore`），`ports/mod.rs` 统一导出。
- 旧 `crates/xy-js/Cargo.toml` 的 `rquickjs` 由 0.9 升到 0.13（Android bindgen 分支保留）：Host 同时经 `xy-reader-platform` 间接链接旧 `xy-js`，新旧 rquickjs 版本并存导致 QuickJS C 符号重复；升版后旧 `xy-js` 6 项测试全部通过，源码无任何改动。

## 2. JS 线程池、资源与隔离

- `JsPool`（`pool.rs`/`worker.rs`）：默认 4 个专用 OS 线程（配置范围 clamp 到 1–6，默认 4，可配 4/6；1 仅用于测试/降档），每线程长期独占 1 个 `rquickjs::Runtime`，每个 job 新建 `Context`（D3）；任务经 mpsc + 共享响应 channel 投递，`eval_sync` 阻塞等结果。
- 资源上限：默认 `timeout_ms=3000`、`memory_limit_bytes=64MB`；超时/内存超限/致命错误后丢弃并重建该 worker 的 Runtime，`rebuilt_runtimes` 在回包前计数；`JsPoolMetrics{jobs,rebuilt_runtimes}` 可观测。
- 隔离：`JobState` 持有 job 作用域 `vars/cache/content/content_kind/base_url/source/headers/book/chapter/stage/field/deadline/cancel/ports`；`java.put/get` 改为 host 侧 job 作用域，不写全局；`globalThis` 每 job 新 Context 不互漏（测试：串行两 job 的 `globalThis.__leak` 递增从 1 回到 0、`put('k')` 下个 job 为空、4 worker 连续 12 job 轮询、并发 put/get 隔离）。
- 执行：`runtime_eval.rs` 安装 `__host`/prelude/全局变量（`content/content_kind/base_url/source/headers/book/chapter/variables` 等），执行脚本；兼容顶层 `return` 包裹重试；结果优先 global `result`/`sort`，最后走 `__unwrap`（JsoupEl 数组/对象解包）。
- 宿主 API：`src/host/` 从旧 `xy-js/src/host.rs` 按域拆分迁移，prelude 原样迁入；`html.rs` 用 `scraper` 实现 `jsoup_select/text/attr/outer_to_text` 及 CSS 属性归一；`t2s/s2t` 数据外置。`Packages`/`importClass`/`importPackage`/`JavaImporter` 走最小 Rhino 桥（`javax.crypto.Cipher`、`android.util.Base64`、`java.lang.String`、`java.util.ArrayList/HashMap`；`Packages.java.util.*` 可取，未列入最小桥的包访问会报 `rhino_java_interop_unavailable`，与旧 prelude 一致）。`Parser.parseHtml/parseJson/parseXml`、`org.jsoup.Jsoup.parse` 可用。

## 3. 端口、Host 过渡适配与 `java.ajax`

- `src/job.rs`：`ContentKind::detect`（html/json/other）、`parse_headers`、`resolve_url`；`ajax_timeout_ms = min(剩余 JS 预算, 20s)`；`rule_request` 生成 `RuleEvalRequest` 快照。
- `dispatch_state.rs`：`ajax/ajax_all/connect/get/head/post/put/var_get/cache_*/get_cookie/cookie_remove/jsoup_*/webview_ua`；`do_http` 每调用只调用一次 `HttpFetcher::fetch`（不在此重试）；注入共享 `CookieStore` 的 Cookie（若显式 header 带 Cookie 则不覆盖）、回写 `Set-Cookie`、403/429/503 清 Cookie；失败映射 `http_timeout`/`http_challenge`/`http_cancelled`/`http_rate_limited`/`http_unsupported`/`http_error`。
- `dispatch_rule.rs`：`get_string/get_string_list/get_elements/get_element/set_content/refresh_toc_url/log/to_url` 经 `RuleBridge` 端口；`get_string` 传入 `content` 时临时替换、否则用 job 当前 content；`set_content` 更新 job 的 content 与 `content_kind`；`to_url` 基于 `base_url` 解析。
- Host 过渡适配（`crates/xy-reader-host/src/engine_adapters/`，`engine_adapters` 公开导入；Host Cargo 新增 `xy-reader-model/rule/js/domain/net/serde_json/url` 依赖，旧 `xy-js/xy-rule` 改为可选 `legacy-engine` feature）：
  - `SharedCookieStore`：内存按域 Cookie，实现 `CookieStore`；Domain 前缀匹配、过期/Max-Age 清理与 `remove_cookie` 按匹配域删除；不落盘。
  - `LegacyHttpFetcher`：适配旧 `xy-net::HttpClient`（permissive 单例）；`max_attempts=1` 不重试；共享 cookie 注入/回写；403/429/503 → `Challenge`（不交互验证）；`SourceCancel` → 旧 `CancelToken` 回调，响应返回后再补一次取消判定；`timeout_secs` 向上取整到秒。**过渡限制**：旧阻塞 reqwest 无法中断在途 I/O，超时/取消在响应返回后才返回，E4 `xy-reader-net` 承接真正可中断的异步实现。
  - `HostRuleBridge`：`compile_rule` + `RuleExecutor` 调新规则引擎；`RuleContext` 填 stage/field/base_url/vars/search_key/page/source/headers/book/chapter/js_lib；`OnceLock<Weak<JsPool>>` + `set_js_pool` 避免 pool↔bridge Arc 环，并支持规则内嵌 `@js:` 回调（workers=1 时可能自锁，装配需 ≥2 worker，测试用 2 worker）。
- 请求限流口径：E3 的 `java.ajax` 每次仅经唯一 `HttpFetcher::fetch` 出口（测试断言单次调用计数=1，可作为 E4/E5 的请求计数/限流注入点）；`LegacyHttpFetcher` 自身不做每源/每 host 限流，实际限流随 E4 `xy-reader-net` 与 E5 调度器落地，本记录不宣称 E3 已完成 per-host 限流。
- `java.ajax` 401 语义与旧实现一致：401 按普通响应返回 status/body（`connect().code()=401`、`ajax()` 返回 body），不抛错、不当作 Challenge、不重试；本地回环用例 `legacy_http_401_keeps_legacy_js_semantics_loopback` 覆盖。403/429/503 才映射 `Challenge`（`legacy_http_adapter_challenge_single_attempt_no_retry`）。

## 4. API 对照

- `docs/plan/spike-reports/E3-JS-API-对照表.md`：按 `docs/compat/api-list.json` 92 项（A 67 / B 18 / C 7）与 `scan.json` `api_freq` 逐项对照：**支持 77（A 62 / B 15 / C 0）**，**不支持 15（均已登记）**：
  - A 档 5 项：`createAsymmetricCrypto`/`createSign`/`queryTTF`/`queryBase64TTF`/`replaceFont`（非 1.0 目标，后置）；
  - B 档 3 项：`unrarFile`/`getRarStringContent`/`getRarByteArrayContent`（RAR 解码未引入，替代 ZIP/7z/unArchive）；
  - C 档 7 项：`webView`/`webViewGetSource`/`webViewGetOverrideUrl`/`startBrowser`/`startBrowserAwait`/`getVerificationCode`/`openUrl`（显式 `webview_unavailable`，不自动触发交互验证）。
- 行为差异说明：`getWebViewUA` 返回固定 `DEFAULT_UA`（非真实 WebView UA）；`androidId` 返回固定占位值（与旧实现一致）；`t2s/s2t` 由 `dispatch_crypto` 先命中实现（`UNSUPPORTED_APIS` 中残留不影响实际调用）。

## 5. 测试与压测证据（2026-12-25 实跑）

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-js` | **14 passed**（`tests/pool_core.rs` 7：每 job Context 隔离与 put/get 不泄漏、默认 4 worker/1..6 clamp、3s 死循环 Timeout+重建、memory limit+重建、取消中断、端口 future、Packages/importClass 最小桥；`tests/host_ports.rs` 7：ajax timeout=min 剩余预算且单次调用、Challenge 不重试且 webview 不支持、HTTP cancel 透传、Cookie 在 ajax/getCookie 共享、并发 put/get 隔离、RuleBridge 上下文 kind/base/content、base64/md5/hex/t2s |
| `cargo test -p xy-js` | **6 passed**（旧 JS 宿主测试全过，旧 `xy-js` 保留） |
| `cargo test -p xy-reader-host --test e3_js_compat --test e3_host_adapters` | **7 passed**：`e3_js_compat` 1（旧 S2 selftest 19 项经新 JS + HostRuleBridge 等价）；`e3_host_adapters` 6（RuleBridge eval_string/list、SharedCookieStore 域/过期/删除、Challenge 单次无重试、Cookie 往返、取消映射、401 本地回环与旧实现一致） |
| `cargo test --workspace` | **367 passed / 0 failed / 90 个测试二进制**（E2 基线 346 + E3 新增 21） |
| 切片 `cargo fmt --check` / `cargo test` / `cargo build` | 通过；**18 passed**；build OK |
| `cargo fmt --all -- --check` | 根 workspace 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0；members=21；max lines `xy-reader-model 241`、`xy-reader-rule 368`、`xy-reader-js 294` |
| `python3 tools/ui_gate.py` | errors=0 warnings=0；`app.slint=686` |
| `python3 tools/engine_fixture.py --check` | OK（200 条夹具、b1=127） |
| UI/DB 零改动 | `git diff --name-only -- apps/reader-slice/ui` 为空；`crates/*/src/database/migrations/` 无 0012+，schema 仍 v11，无新迁移 |

- **压测 1（纯 JS，`cargo run -q --release -p xy-reader-js --example js_pool_bench`）**：1/4/6 worker 各 1000 job（2KB 文本 + `String.replace(/a/g)` + `java.md5Encode` + `result` 回传），顺序调用：
  - 1 worker：469.0 ops/s，avg 2.13 ms，p50 2.02 ms，p95 2.72 ms，p99 3.06 ms，wall 2132 ms，RSS before→after_run 1.8→5.0 MB（+3.3）；
  - 4 worker：861.8 ops/s，avg 4.52 ms，p50 4.23 ms，p95 8.31 ms，p99 11.25 ms，wall 1160 ms，RSS 3.8→10.0 MB（+6.2）；
  - 6 worker：873.9 ops/s，avg 6.73 ms，p50 6.47 ms，p95 11.94 ms，p99 15.05 ms，wall 1144 ms，RSS 4.7→13.1 MB（+8.5）。
- **压测 2（含 `java.ajax` 本地回环，`cargo run -q --release -p xy-reader-host --example e3_ajax_bench`）**：4/6 worker 各 1000 job（每 job 一次 `java.ajax` 经 `LegacyHttpFetcher`→旧 `xy-net`→reqwest 阻塞客户端，回环 JSON 28B）：
  - 4 worker：1012.4 ops/s，avg 3.93 ms，p50 3.75 ms，p95 6.34 ms，p99 7.85 ms，wall 988 ms，RSS before→after_run 3.5→10.2 MB（+6.8）；
  - 6 worker：1066.6 ops/s，avg 5.53 ms，p50 5.41 ms，p95 9.43 ms，p99 12.00 ms，wall 938 ms，RSS 9.8→12.4 MB（+2.6，进程级近似，前一轮释放后分配器保留）。
- 解读：纯 JS 从 1→4 worker 吞吐约 1.84×，4→6 无显著收益而 p95/p99 上升（每 job 新 Context + prelude 初始化、host md5 是主要成本，两个基准均非 I/O 满负载）；ajax 回环下 4/6 worker 均 >1000 ops/s，6 worker 略高但延迟分位略升。RSS 为 `/proc/self/status` 进程级近似值，仅作量级证据；数据已回填 `XY-PLAN-013 §6`。

## 6. E3 核查项对照

- [x] 宿主 API 覆盖按 `scan.json` TOP API 与 `docs/compat/api-list.json` 逐项对照，缺口列表化（只允许已登记 C 档不实现项）：92 项逐项见 `E3-JS-API-对照表.md`；77 支持 / 15 登记后置不支持（A 5 + B 3 + C 7，与 `XY-COMPAT-001 v0.5 §11.1/§11.2` 的 C2 快照 A 62/67、B 15/18 一致），无未解释缺口。
- [x] `Packages`/`importClass` 用例通过；`java.ajax` 401 源样本行为与旧实现一致（本地回环）：`packages_and_import_class_use_minimal_bridge`、`legacy_http_401_keeps_legacy_js_semantics_loopback`。
- [x] 资源：3s 超时、64MB 上限、无限循环中断、超限线程重建各有测试：`timeout_3s_interrupts_dead_loop_and_rebuilds`、`memory_limit_error_then_rebuild`、`cancel_interrupts_dead_loop_and_returns_cancelled` 等。
- [x] `java.ajax`：超时取 `min(剩余 JS 预算, 单请求超时)`、可取消、计入请求限流（E3 为唯一 `HttpFetcher::fetch` 出口且单次计数=1；per-host 限流由 E4/E5 承接）、不触发交互验证（Challenge 单次不重试不验证）、与主客户端 Cookie 互通，各有测试。
- [x] 隔离：并发 + 串行下两个 job 的 `put/get` 与 `globalThis` 不互漏：`runtime_per_worker_context_per_job`、`put_get_isolated_between_concurrent_jobs`。
- [x] 压测：4/6 线程下 JS 源与 ajax 源吞吐/延迟、单 Runtime 与并发 RSS：见 §5 压测 1/2，证据 `docs/test/evidence/engine-slice/e3/`，已回填 `XY-PLAN-013 §6`。
- [x] 结构：`xy-reader-js` 只依赖 `xy-reader-model`（不依赖旧 `xy-js/net`）；过渡适配在 Host；`engine_gate.py` 通过。
- [x] 回归：旧 JS 测试全过（6）+ 新线程模型测试全过（14+Host 7）；根 workspace 367 / 切片 18 / `ui_gate` 通过；`apps/reader-slice/ui` 无 diff。

## 7. 已知限制与后置

1. `LegacyHttpFetcher` 基于旧阻塞 `xy-net`：无法中断在途 I/O，取消在响应返回后判定；超时按秒向上取整；E4 `xy-reader-net` 替换后提供真正可中断、异步、每 host 连接池与限流。
2. `HostRuleBridge` 在规则内嵌 `@js:` 回调 `JsPool` 时，若池仅 1 worker 可能自锁；E5 装配默认 4–6 worker，测试用 2 worker，不宣称 1 worker 下可重入。
3. 旧 `xy-js` 升级 `rquickjs 0.13` 是跨阶段必需（避免同进程双版本符号冲突），旧测试全过；`s3_diff` 示例在 Host 中需 `--features legacy-engine`（E2 报告命令补注见 `XY-PLAN-014`）。
4. API 缺口：非对称加密/签名、TTF、RAR、WebView（C 档）不实现；`getWebViewUA` 固定 UA、`androidId` 固定占位；`Packages` 仅最小 Rhino 桥。
5. 压测为本地回环/合成脚本，不含真实站点、Android 真机 RSS 与 S-7 20 源并发；真实场景性能按 E5/S-7 复测。

## 8. 下一步

- E3 全部核查项已勾选、证据与文档已落库；按计划退出条件等待用户确认后进入 **E4 `xy-reader-net`**（异步 reqwest H2+br、CookieStore、限流、挑战三分类、`HttpFetcher` 实现，并替换 E3 的 Host 过渡适配）。
