# XY-IMPL-096：XY-PLAN-032 §4 搜索按钮核心版与 P6 遗留问题收口实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-096 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-032`](../plan/XY-PLAN-032_XY-PLAN-030遗留问题清单与收口方案_v1.0.md) §4 与 §6 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v2.2`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231` |
| 状态 | §4 核心交互、P6-01 方案 B、P6-05 代码落地并本地轻量验证通过；Linux Xvfb GUI 初测两项缺陷已修复并在 `build-linux-017` 复测通过（§5）；P6-02/03/04/06 部分完成或未验，详见 §4 |

## 1. 实施摘要

- **搜索主按钮与状态行（§4 核心版）**：`SearchPage` 搜索框内新增随状态变化的主按钮（开始搜索 / 暂停 / 暂停中… / 继续 / 重新搜索），状态行与独立停止按钮拆到新组件 `ui/components/SearchSessionBar.slint`（54 行），`app.slint` 757 行（≤760），`ui_gate` 0/0；无新增 Route/Overlay/页面 ID/global/依赖。
- **手动暂停链路**：`SourceRequestContext.pause`/`SearchSessionOptions.pause` 新增可选暂停令牌；引擎会话循环监听暂停后 `Running→Draining`、停止派发新源、等待在途收尾进入 `Paused`；App `SearchSession` 新增 `pause()`/`paused_by_user` 与 `BookSearchFeature::pause_search/paused_by_user`；`pause-search` 回调经 `SearchUi` 接线到桌面；状态行文案由 `bindings/search/progress.rs::progress_text` 投影“已扫描 X/N · 在途 Z · 待搜索 Y”及非零成功/失败/超时/取消/deferred/第二轮。
- **P6-01 方案 B（异步 HTTP 端口）**：`HttpFetcher` 新增 object-safe `fetch_async`（默认委托同步 `fetch`，仅内存/测试实现）；`NetHttpFetcher` 覆盖为 runtime spawn + oneshot；`RequestGate` 新增 `Notify`/`enter_async`（5ms 轮询兜底取消），`ScheduledFetcher::fetch_async` 走异步全局/host 许可；`pipeline::fetch` 直接 `tokio::time::timeout` await；移除 `xy-reader-source::blocking` HTTP 阻塞池。合成基准复跑：24/12 并发档位峰值恢复为 **24/12**（2 核 debug，墙钟 724ms/1332ms），P6-G1 关闭（合成口径）。
- **P6-05 校验 JS `java.ajax` 走 Check host gate 2**：新增 `JsRequestClass { Search, Check }`（默认 Search），`JsEvalRequest.request_class`、`RuleContext.request_class` 与 `pipeline` 的 `current_js_request_class()` 透传；`EnginePorts.check_http`/JS worker `Ports.check_http` 按请求类别选端口，桌面生产装配注入 `ScheduledFetcher(RequestClass::Check)`（每 host gate 2），Check 未注入时回退 `http`。
- **验证**：修复测试夹具 `MockFetcher` 在异步端口下用阻塞任务池模拟网络，避免同步 handler 阻塞 runtime；新增 App 手动暂停用例。本地 `xy-reader-source` 全量（lib 21、search_session_phase1 7、source_check_batch 6、content 5、pipeline_core 6、failures 4、synthetic_scale 2）通过；`xy-reader-app --lib` 60 passed；`xy-reader-model --lib` 42 passed；桌面 `cargo check` 通过（Slint 编译通过）；`engine_gate` 0/0、`ui_gate` 0/0（`app.slint=757`）、fmt 通过。

## 2. 接口与文档同步

- `XY-SPEC-003` 升版 **v2.2**（新增 §2.17），旧 v2.1 移入 `docs/archive/spec/` 并登记 `docs/archive/README.md`。
- 同步 `XY-PLAN-032`（§7 实施结果）、`XY-PLAN-030`、`XY-ADR-0020`、`XY-ARCH-010/011 §10`、`XY-ADR-0000`、`phase6_verification.md` 与 `00-项目文档总索引.md`。
- 不新增依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global。

## 3. 基准复跑（P6-01 后）

- 队列会话容量 256/512：711 源完成，首结果事件距 fetch 返回 14ms/4ms，墙钟 425ms/339ms，RSS 增量 18.4MB（全场景累计口径）。
- 加速软截止：20ms 窗口 `paused` scanned 49/pending 662/active 0，继续后 662 源完成，总请求 711。
- 并发档位：24 档 `peak_concurrency=24`、墙钟 724ms；12 档 `peak=12`、墙钟 1332ms。仍为合成 711 源加速基准，不等价真实外网/长窗口。

## 4. 未完成/未验项（不写成达标）

- **P6-02**：真实外网 711 源、低配真机、120/60+30/600s 长窗口与队列 256/512 外网复核未跑；`phase6_bench` 仍为合成加速。
- **P6-03**：Slint 新组件与按钮状态映射已通过桌面 `cargo check`（编译）；Linux Xvfb GUI 已实测：初测发现并修复两项缺陷，`build-linux-017` 复测通过（见 §5）；Windows 真机点击验收未执行，`build-win-005`（同一 commit）供用户复测。
- **P6-04**：书源校验 lane 1、换源补齐 8 仍为同步桥固定 OS 线程；应用层 DB 同步端口未全面 `spawn_blocking`；章节缓存启动维护 1 个一次性线程仍在（按 `XY-ARCH-011 §1.1/§10` 登记受控例外，不在本轮强改）。
- **P6-05 验收缺口**：代码与生产装配已完成，但“两校验源同 host `java.ajax` 峰值 ≤2”专项测试未新增，仅由既有 host gate 单测与编译验证覆盖；真实 JS 校验链路待用户复测/后续补测。
- **P6-06**：基准尚未扩展 P50/P95、分场景 RSS 与重复 key 合并指标；本轮只复跑了现有基准结构。
- GitHub Actions：`c4e0ba8` 后 CI #112（run 52968441314）成功；`c433046` 构建 `build-linux-016`（run 52970475277）与 `build-win-004`（run 52970475083）均成功；`1350a56` 的 `build-linux-017`（run 52974373485）与 `build-win-005`（run 52974373293）均成功；`1350a56` 分支 CI（run 52974364151）因新增测试使 `search_session_phase1.rs` 433 行触发 G5 门禁失败，拆分至 `manual_pause.rs` 后 `6125db7` 分支 CI（run 52977541674）**success**。

## 5. Linux Xvfb GUI 实测与缺陷修复（2026-12-31）

- **环境与夹具**：`build-linux-016`（commit `c433046`）在 Xvfb `:99`（1440x900）+ openbox 运行，数据目录独立；本地慢速 HTTP 夹具 4s 延迟、2 个测试源（SQLite 注入），以及桌面示例源 fixture 搜索。验证了搜索页主按钮/状态行渲染、首结果列表、以及 `开始搜索 → 暂停（暂停中…）` 的即时 UI 反馈。
- **缺陷 1（暂停令牌未透传到引擎）**：`xy-reader-source::sync` 的会话适配未把 `SourceRequestContext.pause` 写入 `SearchSessionOptions.pause`，导致引擎收不到手动暂停：UI 本地显示“暂停中…”，但在途完成后自然结束为完成态并展示结果，未停在“已暂停”。
  - 修复（`1350a56`）：`opts.pause = ctx.pause.clone()`；新增引擎测试 `manual_pause_drains_inflight_then_pauses_with_remaining_sources`（2 并发/4 源，暂停后 `Paused`、`remaining=2`、`scanned=2`、`active=0`、仅 2 次请求），本地通过。
- **缺陷 2（启动时只读数据库写入报错）**：启动时书架分组恢复反复提示 `storage error: attempt to write a readonly database`。根因：`list_book_groups`/`list_group_summaries` 在只读连接池（`query_only=ON`）上调用兼容归一化 `normalize_legacy_builtin_groups` 执行 UPDATE。
  - 修复（`1350a56`）：两个读查询先经单写连接执行归一化并释放锁，再走只读连接查询；新增回归测试 `file_database_group_queries_do_not_write_on_read_pool`，本地通过。
- **`build-linux-017`（`1350a56`）复测**：全新数据目录启动无 `readonly database` 提示；`开始搜索 → 暂停（暂停中… 在途 2/2）→ 已暂停 → 继续 → 完成`；32 源场景（并发档 12、host gate 5）运行中暂停后「已扫描 12/32 · 在途 0 · 待搜索 20 · 成功 12 · 已找到 12 条」，暂停期间仅 12 次请求，继续后仅补发剩余 20 次请求并完成「找到 32 条结果」；运行中点击 `■ 停止` ≤0.25s 进入「已停止」且只提供 `▶ 重新搜索`、无继续入口，取消未等待后台收尾。截图证据归档于 `docs/test/evidence/linux-gui-20261231/xy-impl-096/`，完整记录见 `XY-TEST-005 §12`。
- **新增测试门禁处理**：手动暂停引擎测试初加入 `search_session_phase1.rs` 致该文件 433 行超过 400 行门禁（G5），已拆分到独立 `crates/xy-reader-source/tests/manual_pause.rs`，`engine_gate` 恢复 0/0、`ui_gate` 0/0（`app.slint=757`）。
- **观察项（未改）**：停止后空态历史区垂直留白较大；暂停后继续的进度按本轮剩余重算（如 `0/20` 而非累计 `12/32`），最终结果数正确，是否改累计口径待确认。
- **产物**：`build-linux-017` 二进制 SHA-256 `f0655a5a8f1799d7285ff57f38c21bfc33da2b76d2cf2638f304aca6c1fceda4`；`build-win-005` exe SHA-256 `fe258de41bc48f888779f614fdbcbccb69d8466e6e0674a3e1c06a7c3a59577c`（均与清单一致），Windows 版已交付用户、待真机复测。

## 6. 真实 711 源搜索实测与 challenge 截断修复（2026-12-31）

- **测试夹具**：用户提供的 `reader-book-sources-20261230-195109.json`（711 条，类型分布：文本 686、视频 12、图片 7、其他 5、音频 1）灌入隔离数据库后，在 `build-linux-017` 上搜索“斗罗大陆”；非文本类 25 条不参与文本搜索，故状态行总数为 686。
- **实测现象（修复前）**：搜索可正常流式出结果并展示进度，但约 1 分钟内 `xy-reader-net-io` 线程出现两次 panic：`crates/xy-reader-net/src/challenge.rs:67:21: end byte index 65536 is not a char boundary`（命中中文字符“者”“此”）。进度行可见“成功 49 · 失败 101 · 取消 2”（扫描 153/686 时）。
- **根因**：`detect_html_challenge` 检测 HTML 挑战页时直接 `&body[..min(len, 64KB)]` 做字节切片，中文页面在 64KB 边界落在多字节字符内部即 panic；panic 使请求任务异常中止，对应书源失败/被取消。该缺陷与“WebView 组件是否支持 webView 书源”相互独立，属真实外网语料触发的稳定性缺陷。
- **修复**：先向前回退到最近 UTF-8 字符边界再截取前 64KB，保持“仅前 64KB 匹配”口径不变；新增回归测试 `detect_html_challenge_handles_multibyte_boundary_at_64k`（中文跨 65536 边界不 panic、标记位置语义不变），本地 `cargo test -p xy-reader-net --lib` 通过。
- **未完成/边界**：本修复仅消除该 panic；真实 711 源中仍存在因站点反爬（403/503/Cloudflare 等）、依赖 WebView 页面、登录态/Cookie、缺失 JS 宿主 API 等导致的失败，尚未逐源分类统计；WebView 组件当前仅作挑战 clearance，不是通用渲染器，`webView:true` 源仍按 `XY-COMPAT-001` 1.0 边界不生效。新镜像构建与复测待 CI 通过后进行。

## 7. 附件 711 源规则解析缺口扫描（2026-12-31，仅记录未实施）

- **方法**：用 `xy-reader-rule::compile_source` 对附件 711 条书源逐字段静态编译（临时扫描程序未入库）。
- **结果**：136 条书源至少有一个字段产生 Error 诊断（单字段失败不阻塞整源，只丢弃该字段）；另 18 条仅有告警。
- **缺口分类**：
  - CSS（75 源、151 处）：数字/负数/多值索引 `[0]`、`[-1]`、`p.2`、`td[0,-1,-2]`；无 `@css:` 的 `class.`/`tag.`/`id.` 默认语法；`:contains`/`:eq`/`:not(:contains)`/`[href~/regex/]` 等 Jsoup 扩展；`@JSon:`/`@XPath:` 前缀仅认小写；`+@js:`/`-@js:` 拼接；常量 URL/字面量误入 CSS；`/a/@href` 等 XPath 写法混入。
  - XPath（19 源、27 处）：不支持 `text()` 文本节点、`/@attr` 属性结尾，以及 `contains()`、`text()='…'`、`starts-with()`、`not()`、`position()`/`and`、`class="alt"` 等谓词。
  - URL options（26 源）：20 源 options 为单引号/JS 对象字面量等非严格 JSON；6 源含 `webView:true`。
  - 连接器（21 源）：`&&`/`||` 不允许 CSS 与 JS/正则分支混连（14 源），不允许 JSON 与 CSS 等不同规则家族混连（7 源）。
  - 其他：`@get/@put` 与 JS 组合 3 源；`\h`/`\H`/`\V` 正则 2 源；括号/引号词法 3 源。
  - 明确不支持字段（告警）：`ruleBookInfo.canReName` 18 源、`ruleContent.webJs` 3 源、`ruleContent.sourceRegex` 2 源。
- **说明**：以上为“规则解析”缺口；另有可解析但运行时依赖缺失 JS 宿主 API、登录态或 WebView 页面的失败，未逐源统计。

## 8. 搜索流畅度优化候选与影响评估（2026-12-31，仅记录未实施）

- **现状定位**：`apps/reader-desktop/src/async_tasks.rs` 每 16ms 轮询搜索事件；`bindings/switch_lane.rs` 只要本批有任一事件就调用 `refresh_search_projection`；`bindings/search.rs` 每次重新过滤并用 `slint::VecModel::from(...)` 整体替换 `search_results`。711 源接近千条结果时，仅进度变化也会重建整表，增加 UI 线程开销并可能导致闪烁、滚动位置跳动。
- **候选改动与影响**：
  1. 进度更新与结果更新拆开：进度事件只更新状态栏/计数，仅新结果到达才更新列表模型。收益高、风险低，改 `switch_lane.rs`、`bindings/search.rs`。
  2. 结果列表增量更新（按 `detail_key` 维护行索引，`push`/`set_row_data`）：收益高、风险中，需处理去重合并、排序插入、删除后的索引同步，避免错位或重复。
  3. UI 刷新节流到 100～200ms：收益中高、风险低；暂停/停止/完成/报错必须立即刷新，并在结束时强制 flush 最后进度。
  4. 过滤/分组缓存：收益中、风险中低；关键词、分组、模糊开关变化时须正确失效，避免展示旧过滤结果。
  5. 首屏只渲染前 200～300 条：收益中、风险中；Slint `ListView` 已按可见项实例化，主要成本仍是整表模型替换；交互改为“加载更多”需另行确认，优先级可降低。
  6. 同源候选只更新单行：收益中、风险中低，需保证行身份稳定，避免更新后滚动跳顶。
- **调度侧候选（需单独评估）**：对同 host 连续超时做“本轮降权/提前判失败”可缩短 711 源首轮耗时；不得持久化健康分或误伤恢复中的源；不建议靠提高并发或放宽 host gate 换取速度。与纯 UI 流畅度改动分批实施，不与 1～4 混在同一批。
- **建议顺序与验证**：先做 1+3，再做 2，按需做 4/6；需补行为断言：进度事件不重置结果模型、增量合并结果不丢不重、暂停/停止/完成时最终状态立即刷新；Linux Xvfb 711 源复测滚动/点击，Windows 真机最终验收。
