# XY-IMPL-030：真实源接入准备 P4 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-030 |
| 版本 | v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已完成（P4：真实词典规则执行器、真实 RSS/Atom 订阅抓取、旧引擎兼容回归与扫描复核）**；`XY-PLAN-008` P1～P4 全部完成 |
| 依据 | `XY-PLAN-008 v1.0 §4.4/§5.4/§6 P4/§6.1/§7`、`XY-ARCH-005/007/009/010/011`、`XY-SPEC-003`、`XY-ENG-002`、`XY-COMPAT-001 v0.4` |
| 结论 | Platform 新增 `RealDictionaryExecutor`（`xy-net` HTTP + 旧 `xy-rule` 显示规则 + `QuickJsEvaluator` 脚本钩子）与 `RealFeedFetch`（旧 `xy-net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF）；Host 新增 `fixture://dict` 与 `fixture://` 订阅双轨路由，真实失败不回落夹具；订阅刷新失败保留旧条目与已读/进度并记录友好错误；本地回环 HTTP 集成测试 2 项通过；Go 工具链、语料 manifest 与 `compat-scan` 复跑结果与归档一致；五 crate **171 passed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host **83**）、根 workspace **309 passed**、切片 **16 passed**、`app.slint=686`（0 errors / 0 warnings） |

## 1. 交付范围与边界

**已完成（P4）：**

- **真实词典执行器（Platform）**：新增 `crates/xy-reader-platform/src/source_bridge/dict.rs`，`RealDictionaryExecutor` 实现 Data 内部窄端口 `DictionaryRuleExecutor`。`url_rule` 支持 `{q}` / `{{q}}` / `{{key}}` 占位符，查询词按 UTF-8 走旧 `xy_source::java_url_encode` 后替换，仅接受 `http(s)://`；`show_rule` 沿用旧 `xy_rule::eval_string`（CSS/JSONPath/正则/`@js:` 等子集），为空时 HTML 经 `xy_source::html_to_text` 取全文、JSON 原样返回；`xy_js::install_js_hook()` + QuickJS 负责显示规则脚本。HTTP 默认 15s、重试 2 次、4MB 上限；网络/超时/HTTP 非 2xx/解析/脚本失败均压成单句可读原因，不输出请求 URL、规则文本或响应摘要，由 `DefaultDictionaryRepository` 收集为 `RuleFailed`。
- **真实订阅抓取（Platform）**：新增 `crates/xy-reader-platform/src/source_bridge/feed.rs`，`RealFeedFetch` 实现 Core `FeedFetchPort`。只接受 `http(s)://` 订阅地址；使用旧 `xy-net::HttpClient`（20s、重试 2 次、8MB、`Accept` 同时声明 RSS/Atom/XML）与 `xy_net::parse_feed`；映射 `article_key=guid`、`link`（相对链接按响应最终 URL 解析）、`title`、`summary`、`content=content_text`（缺失时回退摘要）、`sort_key`（源内序号补零）、`published_at`/`pub_date`、`content_type`（`Image→Article`，其余沿用源类型）；失败映射 `ReadingError::SourceFailed`（`Network`/`Timeout`/`Parse`/`Unsupported`），不伪造条目。
- **Host 双轨路由**：新增 `crates/xy-reader-host/src/dictionary_router.rs`（`CompositeDictionaryExecutor`：`url_rule == "fixture://dict"` 走 `FixtureDictionaryExecutor`，其余走真实执行器）与 `crates/xy-reader-host/src/feed_router.rs`（`CompositeFeedFetch`：`source_url` 以 `fixture://` 开头走 `FixtureFeedFetch`，其余走 `RealFeedFetch`，失败不回落夹具）。`bootstrap.rs` 用 `with_default_http()` 构造两真实适配器并注入仓储/用例，初始化失败记 `HostError::Source`。
- **订阅失败状态文案**：`RefreshSubscription` 记录 `last_update_error` 时改用 `ReadingError::user_message()`；真实抓取失败时记录如「真实 RSS：网络连接失败」，界面不再显示内部 `source failed（stage）：…` 结构文本，仍保留旧条目与已读/进度。
- **测试夹具迁移**：既有 Host 订阅测试源地址由 `https://feed.test|audio.test|comic.test/...` 改为 `fixture://feed/...`，保持夹具路径覆盖；`t_vs21_dictionary` 的占位规则改为 `bad://dict/{q}` 并断言「仅支持 http(s) 查词地址」；`FixtureDictionaryExecutor`/`FixtureFeedFetch` 行为不变。
- **依赖 allowlist**：`xy-reader-platform` 新增直接依赖 `xy-rule`（紧随旧 `xy-domain`/`xy-net`/`xy-source`/`xy-js`），用于评估词典显示规则；旧类型仍只在 `source_bridge` 内出现。
- **兼容回归与扫描复核**：复跑 Go 工具链、语料 manifest 与 `compat-scan`，并与 `docs/compat/corpus/20261222-200/` 归档逐项比对；旧引擎兼容与失败注入测试随根 workspace 全量通过（见 §5）。

**明确不做 / 留后续：**

- UI 主线程异步化：词典查词与订阅刷新仍在 Slint 回调内同步调用 Host（沿用 `XY-IMPL-029 §8` 已登记边界），需在 `XY-PLAN-009` R-2 前专项处理。
- 真实外网、HTTPS/自签证书、Cookie/登录态、Windows/Android 实机验证；本轮仅覆盖 `127.0.0.1` 本地 HTTP 回环。
- RSS/Atom 媒体扩展（`enclosure`/`media:*`）未提取，`cover_url`/`media_url` 暂为 `None`；媒体类订阅条目使用正文说明回退，不做播放器能力。
- 词典规则仅支持 GET URL 模板 + 旧规则子集；不支持 POST/Cookie/Header 定制，不新增规则字段或表。

## 2. 关键实现

### 2.1 词典规则执行（`source_bridge/dict.rs`）

1. 校验 `url_rule` 非空且为 `http(s)://`，替换占位符前先对查询词做 UTF-8 百分号编码；无占位符返回明确配置错误。
2. `HttpRequest::get(url)`：15s 超时、`max_attempts=2`、`max_bytes=4MB`；非 2xx 映射为 `Network`（408/504 归 `Timeout`，408/429/5xx 标 `retryable`）。
3. 响应为空返回「词典响应内容为空」；`show_rule` 为空即取正文纯文本（`xy_rule::detect_kind` 区分 HTML/JSON）；非空则构造独立 `xy_rule::Env`（`base_url` 设为响应最终 URL）调用 `eval_string`，`QuickJsEvaluator` 由 `xy_js::install_js_hook()` 安装，3s 脚本超时沿用旧默认。
4. 提取结果为空 → `Ok(None)`（正常未命中，不伪造释义）；否则 `DictionaryMatch { rule_id, rule_name, title: query, definition, source: final_url }`。
5. 显示规则求值失败区分脚本异常与规则异常，统一输出「词典显示规则脚本执行失败」/「词典显示规则执行失败」；所有错误不携带原文 snippet。

### 2.2 订阅抓取（`source_bridge/feed.rs`）

- 请求头 `Accept: application/rss+xml, application/atom+xml, application/xml, text/xml, */*`；解析失败/根节点不支持返回 `Parse`；非 2xx 与超时映射同上。
- 条目映射：`article_key = guid`（解析器在 guid 缺失时回退 URL/FNV 哈希）；相对 `link` 通过 `xy_net::resolve_url(base_url, url)` 解析；`content` 取 `content_text`，为空时退回摘要；`pub_date` 由毫秒时间戳格式化为 `YYYY-MM-DD`；`published_at <= 0` 置 `None`；`group_name=None`。
- 去重与 Upsert 复用 `RefreshSubscription`（按 `article_key`）与仓储 SQL：刷新失败只写失败状态，不清空旧条目/已读/进度；恢复后成功刷新可继续新增/更新。

### 2.3 Host 路由与装配

- `CompositeDictionaryExecutor::execute` 仅以 `rule.url_rule.trim() == FixtureDictionaryExecutor::URL_RULE` 判夹具，其他（含非法协议）全部交真实执行器，避免不支持的规则被静默当成夹具。
- `CompositeFeedFetch::fetch_articles` 仅以 `source_url.trim().starts_with("fixture://")` 判夹具；`http(s)://` 失败原样返回，不尝试夹具；其他协议由真实适配器返回 `Unsupported`。
- `bootstrap.rs` 在构造 `DefaultDictionaryRepository` 与 `RefreshSubscription` 前分别构造 `RealDictionaryExecutor::with_default_http()` / `RealFeedFetch::with_default_http()`。

## 3. 测试与验证

| 项目 | 命令 | 结果 |
|---|---|---|
| 五 crate 测试 | `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **171 passed / 0 failed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host **83**） |
| 根 workspace | `cargo test --workspace --offline` | **309 passed / 0 failed** |
| 切片测试 | `cd apps/reader-slice && cargo test --offline` | **16 passed / 0 failed** |
| 切片构建 | `cd apps/reader-slice && cargo build --offline` | 通过、零告警 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行`；0 errors / 0 warnings（上限 760） |
| 格式检查 | 根与切片 `cargo fmt --all --check` | 通过 |
| Go 工具链 | `cd tools && go vet ./... && go test ./...`（go1.23.0 linux/amd64） | 通过（`internal/corpus`、`internal/scan` 均 ok） |
| 语料 manifest | `./bin/corpus manifest --manifest ../corpus/snapshots/20261222-200/manifest.json` | `valid: true`；fetched 7568 / valid_json 4458 / deduped 3109 / sampled 200；分层 ENCODING 32、JS 69、JSON 7、LOGIN 13、STATIC 72、WEBVIEW 7 |
| 静态兼容扫描复跑 | `./bin/compat-scan --classified ../corpus/work/classified.json --manifest ../corpus/snapshots/20261222-200/manifest.json --out /tmp/p4-compat --emit-api-freq ... --top 20 --api-list ../docs/compat/api-list.json` | 与归档 `scan.json` 除 `generated_at` 与 `scope` 路径写法外全部字段一致 |

新增 Host 回环集成测试（`crates/xy-reader-host/tests/u_p4_dictionary_feed_host.rs`，生产 `with_default_http` + QuickJS）：

1. `p4_real_dictionary_rule_js_fixture_and_failures`：
   - 夹具规则（sort 0）+ 真实回环规则（sort 1，`show_rule = class.meaning@text@js:result ? result + '（JS）' : ''`）；查「道心」→ `attempted_rules=2`、命中真实规则、释义含 CSS 提取与 QuickJS 拼接结果、`source` 为回环 URL、请求 query 已 URL 编码；
   - 查「未收录」（服务端返回无匹配节点）→ `matched=None`、`attempted_rules=2`，不伪造释义；
   - 查「星阅」→ 夹具命中、`attempted_rules=2` 中短路且回环请求数不变（无网络降级路径可用）；
   - 回环返回 HTTP 500（正文含 `SECRET_DICT_SNIPPET`）→ `error` 含「回环词典」「网络连接失败」，不含 `SECRET_DICT_SNIPPET` 与 `HTTP 500`，`result=None`，不回落夹具。
2. `p4_real_rss_atom_refresh_and_failure_keeps_previous_articles`：
   - 真实 RSS（2 条）刷新：标题/相对链接解析/正文全部来自响应，打开条目含真实 `content:encoded` 文本，不含夹具「示例文章正文」；翻页至末页标记已读并保存进度；
   - 服务端 500 → 刷新失败，错误为「真实 RSS：网络连接失败」，`last_update_status=error`、`last_update_error` 为友好短句，旧 2 条保留且无「星阅周刊」夹具条目混入；
   - 坏 XML → 错误含「页面解析失败」，仍保留旧 2 条；
   - 恢复为 3 条 → `fetched=3/inserted=1/updated=2`，旧条目 `is_read` 与 `read_progress` 保留；
   - 真实 Atom 1.0 → 解析 1 条，标题、`alternate` 链接与 HTML `content` 正确映射到文章阅读。

## 4. 旧引擎兼容回归与 `XY-COMPAT-001` 扫描结果

### 4.1 旧引擎固定夹具回归（随根 workspace 全量通过）

- `xy-net/tests/net.rs`：UTF-8/GB18030 解码、相对 URL、200/404 透传、503 重试后成功、gzip 自动解压、重定向上限、超时、请求取消。
- `xy-source/tests/chains.rs`：静态 HTML、JSON API、JS 规则、GBK 搜索词编码四类固定源，覆盖搜索/发现/详情/目录/正文/分页、章节 options 透传、正文缓存命中、短正文/空目录/缺规则诊断、全局替换与源级 `replaceRegex`、取消短路、JS 空输入降级。
- `xy-source/tests/orchestrator.rs`：多源合并去重与顺序、并发上限、单源超时不阻塞批次、批次取消、超时后迟到结果不覆盖报告。
- `xy-rule/tests/rules.rs`、`xy-js/tests/rule_js.rs`：HTML/JSON 规则、模板与 JS 钩子超时/异常/取消。
- 上述测试与 P4 新增回环测试共同构成“兼容语料 + 失败注入回放”基线；不依赖外网。

### 4.2 `compat-scan` 复核（20261222-200 快照）

| 指标 | 复跑结果（与归档一致） |
|---|---|
| 语料总数 | 4458 |
| 分层 STATIC / JS / JSON / ENCODING / WEBVIEW / LOGIN | 1761 / 1229 / 7 / 989 / 7 / 465 |
| 兼容级别 C1 / C2 / C3 | 2559 / 1892 / 7 |
| 含 JS 脚本 | 1899（42.60%） |
| 调用 `java.*` | 720（16.15%） |
| 依赖 WebView / 登录 | 7 / 465 |
| 非 UTF-8 字符集 | 1080 |
| Rhino 扩展 | 43 源、519 处（Packages 512、importClass 7） |
| API 清单 / 语料未列明 | 92 / 2（`base64Decoder`、`refreshBookUrl`） |
| 警告源数 | `js_bytes_gt_50k` 8、`no_search_and_explore` 347 |

扫描口径仍为静态正则初筛，仅用于归因与优先级排序；是否兼容以真实执行结果为准（`XY-COMPAT-001 §5`）。本轮复跑确认 P4 未改变旧规则/JS 引擎行为，`XY-PLAN-011` XY-IR 迁移仍未启动。

## 5. 文档同步

- 更新：`XY-PLAN-008`（状态改为 P1～P4 全部完成、基线 171/309/16、§6.1 P4 已完成、§7 失败矩阵、变更记录）、`XY-PLAN-009`（前置 P4 已完成、可启动 R-1～R-7 评估/等待确认、基线同步）、`XY-PLAN-011`（P4 已完成，当前过渡适配 P1～P4 全部落地）、`XY-ARCH-005`（§4.2 登记 `RealDictionaryExecutor`/`RealFeedFetch` 与 Host 双轨路由、§8.1）、`XY-ARCH-007`（Platform/Host 目录树新增文件、Data 行更新）、`XY-ARCH-009`（网络/规则/订阅抓取行更新、基线快照）、`XY-ARCH-010`（§0 现状与过渡适配完成）、`XY-ENG-002`（Platform 旧 crate allowlist 增补 `xy-rule` 及退出条件）、`README.md`、`00-项目文档总索引.md`（v4.42）、`XY-OVERVIEW-001 v1.7`（补充记录）。
- 新增：本记录 `XY-IMPL-030`。

## 6. 已知边界与后续

1. **UI 主线程同步调用在线路径（仍未解决）**：P3 已登记；P4 新增的词典查词与订阅刷新同样在 Slint 回调中同步执行，最长阻塞到 15s/20s 单请求超时。发布收口前须按 `XY-PLAN-009` R-2 完成异步化（后台工作线程 + 事件回投）。
2. **真实外网与跨平台未验证**：仅 `127.0.0.1` 本地 HTTP 回环；真实站点 HTTPS/自签证书/重定向/编码/Cookie、Windows/Android 实机未验证，`XY-ARCH-009` 保持 🟡 不标 ✅。
3. **订阅媒体字段未映射**：`enclosure`/`media:*` 未解析，`cover_url`/`media_url=None`；媒体订阅条目仅展示文字说明，不宣称媒体播放可用。
4. **词典规则能力边界**：仅支持 HTTP GET URL 模板（`{q}`/`{{q}}`/`{{key}}`）+ 旧 `xy-rule` 显示规则子集；不支持 POST/Cookie/Header、分页或多结果条目；`show_rule` 语法与 Legado 词典规则的完整差异未做外网实测。
5. **订阅刷新能力边界**：未实现 ETag/Last-Modified 条件请求、分页拉取、feed 标题/图标回写；`article_key` 依赖 feed 提供的 guid/link，若站点频繁改 guid 可能重复插入，后续可在发布收口阶段评估稳定 key 策略。
6. **`DictionaryRuleExecutor` 签名保持 `Err(String)`**：按 `XY-PLAN-008 §5.4` 保持签名，内部已使用结构化 `SourceFailure` 分类并压为单句可读原因；未改为 `Err(DictionaryRuleFailure)`，避免牵动 Data/Core 既有测试与调用，后续如需结构化诊断再单列。

## 7. 回归确认

- VS-16～VS-21 相关 Host 集成（`a`～`t`）与切片 16 项测试全部通过；无真实源/夹具词典/夹具订阅行为保持不变。
- `ui_gate` 通过，`app.slint` 行数维持 686，未新增 Route/页面/依赖；切片构建零告警；两个 workspace 格式检查通过。
- 五 crate 171、根 workspace 309 为 P4 完成后新基线（较 P3 增加 Host 2 项 P4 回环测试，根 workspace 相应 +2）。
