# XY-IMPL-036：E4 `xy-reader-net` 网络层实现记录 v1.0

> 日期：2026-12-25｜阶段：`XY-PLAN-014 §5 E4`（对应 `XY-PLAN-013` M3 子集）｜状态：✅ E4 检查项完成，**待用户确认进入 E5**
> 约束：`xy-reader-net` 只依赖 `xy-reader-model` + 第三方库，不依赖旧 `xy-*`；不引入 `wreq`/WebView/外部 solver；不改 UI/DB/迁移；旧 `xy-net` 保留（词典/订阅与 `Legacy` 回退仍用）。
> 证据：`docs/test/evidence/engine-slice/e4/s5a_http_bench_20261225.{md,json}`。

## 1. 结构与依赖

- `crates/xy-reader-net`（根 `Cargo.toml` members 加入，共 22 个 member）：13 个 `src` 文件（`lib/blocking/challenge/client/cookies/encode/error/ratelimit/request/response/retry/tls/transport`）+ 6 个测试 suite + `tests/support/mod.rs` + 1 个示例（`examples/s5_http_bench.rs`），共 21 个 `.rs`/2887 行；最大 `src/client.rs` 303 行（≤400 门禁）。
- 依赖矩阵：`xy-reader-net → xy-reader-model`（唯一内部依赖）；`reqwest 0.12`（`default-features=false`，features `rustls-tls`/`http2`/`brotli`/`gzip`）、`tokio 1`（`rt-multi-thread`/`time`/`sync`/`net`/`macros`）、`encoding_rs 0.8`、`url 2`、`httpdate 1`、`serde`/`serde_json`。dev-dependencies 另含 `h2 0.4`/`http 1`/`bytes 1`/`brotli 9`（仅本地 h2c+br 基准服务器）与 `tempfile`；`tools/engine_gate.py` errors=0 warnings=0。
- 无 `cfg(target_os)` 平台判断、无 `wreq`/WebView/平台浏览器依赖；`Cargo.toml` 与源码审查通过。

## 2. 请求、重定向、取消与重试

- `request.rs`：`NetConfig` 默认 30s 总 deadline、4MB `max_bytes`、最多 5 次重定向、`max_idle_per_host=8`、幂等方法 3 次尝试（退避 350ms 起、5s 封顶）、严格 TLS；`source_compat()` 仅放宽证书校验以对齐旧 `xy-net::HttpClient::permissive`。`NetRequest` 默认 GET/30s/4MB/`enabled_cookie_jar=true`；`RequestOptions` 可覆盖 `RetryPolicy`；`http2_prior_knowledge` 默认 false，仅本地 h2c 基准显式开启。
- 默认 header：未显式提供时注入 UA 与 `Accept`（大小写不敏感合并，显式值覆盖默认）；`NetClient` 复用同一个 `reqwest::Client` 连接池（每 host 空闲连接上限），关闭 reqwest 自动重定向以逐跳控制。
- 重定向：手动跟随最多 5 跳；`303` 或 `301/302` 且原方法为 `POST` 时改为 `GET` 并清空 body；跨 origin 跳转移除 `Authorization` 与显式 `Cookie`（不带上源凭证），每跳写回 `Set-Cookie`；缺少 `Location`/非法跳转地址/超上限/非法 URL 归协议结构错误，**不重试**。
- 取消与超时：总 deadline 内每次尝试用 `tokio::time::timeout` 包裹，并 `tokio::select!` 监听 `CancelSignal`；超时/取消立即取消在途请求并映射 `Timeout`/`Cancelled`。
- 重试：`RetryPolicy` 对 `Challenge` 永不重试；`RateLimited` 可退避重试；`Network`/`Timeout` 仅幂等方法（GET/HEAD/OPTIONS）重试；`Cancelled`/`Unsupported` 与协议结构错误不重试；退避不越过 deadline；`Retry-After` 秒或 HTTP-date 优先于指数退避且受 `max_delay_ms` 封顶；响应 body 分块读取，超过 `max_bytes` 截断并置 `truncated`。
- 响应解码：字符集优先级 header `Content-Type` > HTML `<meta charset>`/`http-equiv` > `charset_hint` > UTF-8 > GB18030 兜底；修复带引号 `<meta charset="gbk">` 识别。

## 3. Cookie、限流解析与挑战

- `cookies.rs`：`MemoryCookieStore` 仅内存（无文件写入路径，不落盘、不入备份/诊断），支持 host-only/域匹配、path、secure、expires、`Max-Age=0` 删除、按名删除；`enabledCookieJar=false` 时不读不写存储，但显式 `Cookie` 头仍透传；`enabledCookieJar=true` 时跨请求保持，并可被 `NetClient`、JS `java.ajax`/`getCookie`、Host 装配共用同一 `Arc` store；403/503/429 响应清对应源 cookie。跨 origin 重定向保留 jar 内属于新 origin 的 cookie、剥离原请求显式 `Cookie`。
- `ratelimit.rs`：`ConcurrentRate::parse` 支持 `"3/1000"` → `Ratio{concurrency:3, interval_ms:1000}`、`"500"` → `Interval{interval_ms:500}`、空串/空白 → `None`，零值/多斜杠/非数字返回 `None`；不静默丢失原始串（`None` 可由调用方保留诊断）。**仅内存对象与解析单测，不改 DB**（`book_sources.concurrent_rate` 仍 INTEGER，1.0 后定论）；实际每源/每 host 并发与间隔执行留给 E5 调度器。
- `challenge.rs` + `client.rs`：挑战三分类 `ChallengeKind::{HttpStatus(u16), HtmlMarker, TlsHandshakeReset}`；`classify_status` 纯函数识别 403/429/503，`client` 将 403/503 映射 `NetErrorKind::Challenge(HttpStatus)` 且不重试，429 归一 `NetErrorKind::RateLimited`（可退避），2xx HTML 安全验证页标记映射 `Challenge(HtmlMarker)` 且在写 `Set-Cookie` 前判定；TLS 握手阶段连接被直接关闭（本地 loopback TLS 握手 reset）映射 `Challenge(TlsHandshakeReset)` 不重试；传输层其他 reset 保持 `Network`。**401 不视为 Challenge**，按普通 `Ok` 响应返回状态与正文，保留 E3/旧实现语义。
- `error.rs` + `xy-reader-model`：`SourceErrorKind::Challenge`/`RateLimited` 两新变体（`as_str`、`retryable`、`user_message()` 可读文案，不含请求/规则/片段），`xy-reader-platform` 的 `source_bridge/dict.rs` 穷举映射同步补齐。

## 4. URL options 与 `<,{{page}}>`

- `request.rs::apply_url_options`（对应 `XY-SPEC-005 §4.1`）：
  - `charset` → `charset_hint`；`method` 转大写且限 `GET/POST/PUT/PATCH/DELETE/HEAD/OPTIONS`，非法给 issue；
  - `headers` 大小写不敏感覆盖；`body` → bytes；`retry` 支持数字或 bool（内部 `parse_retry_option` 映射 `RetryPolicy`，尝试数 clamp 1–5，非法 issue）；
  - `proxy` 非空 → 显式 `Unsupported` issue（不静默忽略，仍直连）；`type` 非空 → 显式 `Unsupported` issue（语料/规范无明确语义，不猜测）；`webView:true` → `webView is not supported in 1.0 and has no effect` 显式 issue，不生效。
- `<,{{page}}>` 简写：
  - `crates/xy-reader-rule/src/ir/template_compile.rs`：仅在 `TemplateContext::Url` 识别 `<,` 开头、`>` 结尾的分页区域，分隔符不输出，内部递归 `compile_template_in`；缺少 `>` 报 `unclosed_template` 诊断。
  - `crates/xy-reader-rule/src/exec/template.rs`：`parse_url_options` 查找尾部 `,{` 时跳过紧跟 `<` 后的 `,{`，避免把 `<,{{page}}>` 误判为非法 JSON options；普通 RuleField 仍保持字面语义。
  - `crates/xy-reader-rule/tests/exec_js.rs` 新增 3 项（URL 分页渲染且与 `,{"charset":"gbk"}` options 共存、缺 `>` 诊断、普通字段保持字面），规则测试 36→39。

## 5. 同步端口 `NetHttpFetcher` 与 Host 切换

- `blocking.rs::NetHttpFetcher` 实现 `xy_reader_model::ports::HttpFetcher`：首次调用创建独立 std 线程与 2-worker tokio runtime，请求经 `sync_channel(1)` 等待结果，**不使用 `block_on`**；在已是 tokio worker 的上下文调用时直接返回 `HttpFailureKind::Unsupported`（防止嵌套阻塞）；单次请求固定 `RetryPolicy::single()`（重试由调用方/后续调度器语义决定）；`Drop` 只发 shutdown 不 join，避免任意线程退出时阻塞；`cookies()` 返回共享内存 store；透传 `JsHttpRequest.enabled_cookie_jar`；错误映射 `HttpFailureKind::{Network, Timeout, Cancelled, Challenge, RateLimited, Unsupported}`。
- `xy-reader-model::ports::js_bridge.rs`：`JsHttpRequest` 增 `enabled_cookie_jar: bool`；`xy-reader-js` 的 `job.rs` 按源 `enabledCookieJar`（默认 true）传递，`host/dispatch_state.rs` 依据开关注入/写回 Cookie，关闭时不读写 jar（不破坏 E3 `FakeCookies` 测试）。
- Host 切换（`crates/xy-reader-host`）：
  - `Cargo.toml` 新增 `xy-reader-net` 依赖，移除已不再直接使用的 `xy-net`（旧 `xy-net` 仍由 `xy-reader-platform` 的词典/订阅/回退路径使用）；dev-dependencies 增 `tokio` 供装配测试。
  - `src/engine_adapters/` 删除旧 `cookie_store.rs` 与 `http_fetcher.rs`，`mod.rs` 仅保留 `rule_bridge`，重导出 `xy_reader_net::{MemoryCookieStore as SharedCookieStore, NetHttpFetcher}`。
  - `tests/e3_host_adapters.rs` 迁移到 `NetHttpFetcher`/`SharedCookieStore`（`NetConfig::source_compat()`，6 项全过，含 401 普通响应、Challenge 单次、Cookie 往返、取消、SharedCookieStore 域删除）；新增 `tests/e4_net_host.rs` 2 项（JS `enabledCookieJar` true/false 行为、异步 `NetClient` 与 JS/Host 共用同一内存 store）；`examples/e3_ajax_bench.rs` 改用新 `NetClient`/`NetHttpFetcher`（E3 发布的旧引擎压测数据保留为历史，E4 不重跑该基准）。
- 与旧 `xy-net` 的已知行为差异（均为本阶段目标或规格要求）：403/503 从旧重试改为 Challenge 单次不重试；429 新 `RateLimited` 退避；401 维持普通响应；跨 origin 重定向剥离显式凭证；带引号 meta charset 修复；proxy/type/webView 显式 `Unsupported` 不静默；真正可中断的异步超时/取消。

## 6. 测试与压测证据（2026-12-25 实跑）

| 检查 | 结果 |
|---|---|
| `cargo test -p xy-reader-net` | **29 passed**：`behavior.rs` 7、`challenge_retry.rs` 6、`cookies.rs` 4、`encoding.rs` 2、`http_fetcher.rs` 4、`options.rs` 6 |
| `cargo test -p xy-reader-rule` | **39 passed**（含新增 `<,{{page}}>` 3 项） |
| `cargo test -p xy-reader-host --test e3_host_adapters --test e4_net_host` | **8 passed**（E3 Host 回归 6 + E4 Host 装配 2） |
| `cargo test --workspace` | **402 passed / 0 failed / 99 个测试目标（含 20 个 Doc-tests）**（E3 基线 367 → +35：net 29 + host 2 + rule 3 + model 1） |
| 切片 `cargo fmt --check` / `cargo test` / `cargo build` | 通过；**18 passed**；build OK |
| `cargo fmt --all -- --check` | 根 workspace 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0；members=22；`xy-reader-net` 21 个文件、最大 `src/client.rs` 303 行；`xy-reader-rule` 368 行 |
| `python3 tools/ui_gate.py` | errors=0 warnings=0；`app.slint=686` |
| `python3 tools/engine_fixture.py --check` | OK（200 条夹具） |
| UI/DB 零改动 | `git diff --name-only -- apps/reader-slice/ui` 为空；`crates/*/src/database/migrations/` 无 0012+，schema 仍 v11 |
| 代码检查 | `grep` 无 `block_on(` 代码调用；`xy-reader-net` 源无 `std::fs/net/process`；`cargo clippy -p xy-reader-net --lib` 无自家告警（仅 `xy-reader-model` 既有 large Err 告警）；无 `wreq`/WebView 依赖 |

- **S-5a（`cargo run -p xy-reader-net --release --example s5_http_bench`）**：本地回环、真实 `NetClient::fetch`、50 预热 + 8 并发 × 125 = 1000 请求；响应 HTML 2645 B → Brotli 183 B：
  - `h2c_br`（HTTP/2 prior-knowledge + Brotli）：wall 82.52 ms，**12117.6 ops/s**，avg 0.358 ms，p50 **0.305 ms**，p95 **0.523 ms**，p99 **0.825 ms**，max 40.44 ms（首批抖动），RSS 4.36→4.98 MB；
  - `h1_identity`（HTTP/1.1 明文基线）：wall 65.91 ms，**15172.1 ops/s**，avg 0.500 ms，p50 **0.456 ms**，p95 **0.950 ms**，p99 **1.516 ms**，max 2.73 ms，RSS 5.23→5.86 MB。
- 解读：默认栈可完成 H2 多路复用与 Brotli 解码且断言解压长度 2645 B；h2c 短测中位/P95/P99 延迟低于 HTTP/1.1 明文基线，总吞吐短测略低且 `max` 受首批建立抖动影响，仅作量级证据，不代表外网 TLS ALPN 或稳态大样本。**口径**：HTTP/2 采用 h2c prior-knowledge 隔离 TLS 证书变量，不宣称 TLS ALPN 实测；RSS 为进程级 VmRSS 近似；原始 JSON 与 MD 已写入 `docs/test/evidence/engine-slice/e4/` 并回填 `XY-PLAN-013 §6`。

## 7. E4 核查项对照

- [x] 行为回归：header 注入/合并、重定向、超时、编码、取消，对旧 `xy-net` 对齐（单测 + 本地回环）：`behavior.rs` 7 项 + `encoding.rs` 2 项 + loopback 服务器。
- [x] URL options：`retry/proxy/type` 映射或 `Unsupported` 有单测；`webView:true` 不生效并给显式诊断；`<,{{page}}>` 分页简写通过：`options.rs` 6 项、`exec_js.rs` 新增 3 项（39 通过）。
- [x] Cookie：`enabledCookieJar` 开/关、跨请求保持、与 JS 客户端共用（Host 装配）有测试；进程退出/重启不落盘，测试断言无敏感文件写入：`cookies.rs` 4 项（含 `tempdir` 无文件断言）+ `e4_net_host.rs` 2 项。
- [x] 限流解析：`3/1000`、`500`、空串三种输入单测；确认 `"3/1000"` 不再静默丢失（注：DB 仍为 INTEGER，读取路径维持现状，1.0 后统一定论）：`options.rs::concurrent_rate_parses_ratio_interval_empty_and_invalid`。
- [x] 挑战识别：403/429/503、HTML 标记、TLS 握手重置三类测试；`Challenge` 不重试、`RateLimited` 退避；`SourceErrorKind` 两新变体与 `user_message()` 有测试：`challenge_retry.rs` 6 项 + `xy-reader-model` 单测；429 归一 `RateLimited`，403/503→`Challenge(HttpStatus)`。
- [x] 代码检查：tokio worker 无阻塞调用、async 上下文无 `block_on`（grep + clippy + 审查）：`blocking.rs` 专用线程 + `sync_channel(1)`；tokio 上下文调用显式 `Unsupported`（`http_fetcher.rs` 测试）；`grep` 无 `block_on(`；clippy 无自家告警。
- [x] S-5a：本地回环 H2+br 延迟/吞吐写入 013 §6；确认未引入 `wreq`/WebView/平台浏览器依赖（`engine_gate.py` + `Cargo.toml` 审查）：见 §6 与证据；`cargo tree` 生产依赖无 `wreq`/WebView。
- [x] 结构：`xy-reader-net` 只依赖 `xy-reader-model`；无平台判断；`engine_gate.py` 通过：`cargo tree -p xy-reader-net --depth 1` 仅 `xy-reader-model` + 第三方；gate errors=0 warnings=0。
- [x] 回归：根 workspace/切片测试与 `ui_gate` 不降；`apps/reader-slice/ui` 无 diff：根 **402** / 切片 **18** / `ui_gate` errors=0 / UI diff 为空 / fixture OK。

## 8. 已知限制与后置

1. 限流仅完成解析与单测，**不执行每源/每 host 的并发与间隔等待**；实际调度、许可不跨等待持有留给 E5 `xy-reader-source` 调度器（`XY-PLAN-014 §5 E5`）。
2. `NetHttpFetcher` 作为同步 `HttpFetcher` 端口每次请求固定单次尝试（不在同步端口内部重试）；重试、限流和健康度由上层调度统一负责。
3. `proxy`、`type` URL options 当前显式 `Unsupported` 诊断（不静默、不实现）；`webView:true` 显式提示不生效；1.0 不引入 `wreq`/WebView/外部 solver。
4. S-5a 采用 h2c prior-knowledge + Brotli 回环基准，**不是 TLS ALPN 实测**；真实站点/Windows/Android 交叉与 `wreq` 的 S-5b 后置。
5. Host 仍保留旧 `xy-net`（经 `xy-reader-platform` 供词典/订阅/`Legacy` 回退），`xy-domain` 仅用于 `legacy-engine` 示例 `s3_diff`；未删旧引擎。
6. `source_compat()` 为对齐旧引擎允许自签/过期证书；严格模式与安全策略留待 1.0 发布收口统一评估。

## 9. 下一步

- E4 全部核查项已勾选、代码/测试/证据/文档已落库；按计划退出条件等待用户确认后进入 **E5 `xy-reader-source` + Host 切换 + Reader 异步路径回归与耗时验证**（对应 `XY-PLAN-013` M4 子集）。
