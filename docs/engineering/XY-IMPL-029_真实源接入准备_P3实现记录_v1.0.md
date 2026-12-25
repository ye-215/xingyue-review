# XY-IMPL-029：真实源接入准备 P3 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-029 |
| 版本 | v1.0 |
| 日期 | 2026-12-25 |
| 状态 | **已完成（P3：Host 双轨接线与 UI 失败提示）**；P4 未开始 |
| 依据 | `XY-PLAN-008 v1.0 §5.3/§5.5/§6/§7`、`XY-ARCH-005/007/009/010/011`、`XY-SPEC-003`、`XY-ENG-002`、`XY-ARCH-008`、`XY-DESIGN-005/006` |
| 结论 | Host 双轨发现与正文三路路由接通生产 `LegacySourceDiscovery`/`LegacyChapterSource`（生产 HttpClient + QuickJS）；搜索页显示「部分源失败/全部源失败」与「重试」；`SourceFailure.kind` 统一友好文案且不暴露 snippet/规则/请求；本地回环 HTTP 夹具跑通真实源端到端；Xvfb 1280×800 与 720×520 实测通过。五 crate **169 passed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 81）、根 workspace **307 passed**、切片 **16 passed**、`app.slint=686`（0 errors/0 warnings） |

## 1. 交付范围与边界

**已完成（P3）：**

- **Core 错误友好文案**：新增 `SourceFailure::user_message()` 与 `ReadingError::user_message()`。`SourceFailure` 仅按 `kind` 与来源名生成短句（如「失败源：网络连接失败」），不包含阶段、规则、请求、原始 `message` 或 `response_snippet`；原 `Display` 保持「`{source}（{stage}）：{message}`」不变，结构日志/测试不受影响。`ReadingError::user_message()` 仅对 `SourceFailed` 做映射，其余变体回退 `Display`。
- **Feature 搜索失败保留**：`SearchState` 新增 `Partial { items, failures }`，`Ready` 语义不变；全部源失败保持 `Error("全部源失败：…")`，部分失败保留成功结果与结构化失败列表；`Err` 基础错误为 `Error("搜索失败：…")`。Feature 层各状态机错误展示统一改用 `ReadingError::user_message()`。
- **Host 双轨发现（`CompositeBookDiscovery`）**：每次发现请求前读取 `BookSourceRepository::list_sources()`，存在「启用 + 文本书源 + `http(s)://`」时只走真实适配器，否则走 `FixtureBookDiscovery`；不混入、不因真实源失败自动回退夹具；`HostFixtureOptions.seed_sample_source` 语义不变（`fixture://xingyue` 不触发真实网络）。仓储读取失败按基础错误返回，不静默切夹具。
- **Host 正文三路路由（`HostChapterSourceRouter`）**：`LOCAL_TXT_SOURCE_KEY` → `LocalTxtFileSource`；`source_key` 为 `http(s)://` → `LegacyChapterSource`（在线）；其余（`fixture://*`、`sample` 等）→ App 注入的夹具源（`SampleSource`/测试 `FixtureSource`）。Host 启动时通过 `with_default_http` 构造真实发现与正文适配器，失败记为 `HostError::Source`。
- **搜索页 UI**：搜索 Binder 支持 `Partial` 并显示「部分源失败：失败源：网络连接失败」，全部失败显示「全部源失败：失败源：网络连接失败」；消息条右侧新增「重试」按钮，复用既有 `run-search` 回调，不新增 Route/属性；`execute_search` 同步写入搜索页输入框，保证从发现页进入与点击重试都保留原关键词；UI 不展示 `response_snippet`、规则或请求细节。
- **测试**：Core 新增 `user_message` 单测；Feature 部分失败测试改为断言 `Partial` 保留 items/failures；Host 新增 `u_p3_real_source_host.rs` 两项集成测试（本地回环 HTTP 站，生产 `with_default_http` + QuickJS）。
- **文档**：`XY-ARCH-009` 网络/规则行更新为「Host/UI 已接入、Linux 本地回环实测 🟡」；`XY-ARCH-005/007/010`、`XY-PLAN-008/009/011`、`README.md`、`00-项目文档总索引.md`（v4.41）、`XY-OVERVIEW-001 v1.7` 同步 P3 状态。

**明确不做（留 P4/后续）：**

- P4：真实词典规则执行器（仍 `FixtureDictionaryExecutor`）、真实 RSS/Atom 订阅抓取（仍 `FixtureFeedFetch`）、旧引擎兼容语料与失败注入回归。
- 真实外网站点与自签证书验证、Windows/Android 实机；本轮 HTTP 站点仅绑定 `127.0.0.1` 的测试内 Mock。
- 全局异步执行架构：见 §8 已知边界（UI 主线程同步调用在线路径）。

## 2. Host 组装与路由

- `crates/xy-reader-host/src/composite_discovery.rs`（新增）：`CompositeBookDiscovery { sources, real, fixture }` 实现 `BookDiscoveryPort` 四方法，统一先 `active()`；`is_online_source_url` 仅判 `http://`/`https://` 前缀（trim 后），`fixture://` 与示例 key 归夹具。
- `crates/xy-reader-host/src/chapter_router.rs`（新增）：`HostChapterSourceRouter { local, fixture, online }` 实现 `ChapterSourceAdapter::fetch_text`，按 `book.source_key` 三路分派；未知非 http(s) key 归夹具（保持既有测试与示例书兼容）。
- `crates/xy-reader-host/src/bootstrap.rs`：`source_repo` 提前构造并克隆为 `Arc<dyn BookSourceRepository>`；`LegacySourceDiscovery::with_default_http` 与 `LegacyChapterSource::with_default_http` 注入 `CompositeBookDiscovery` 与 `HostChapterSourceRouter`；原 `RoutingChapterSourceAdapter` 在 Host 中替换（Data 层旧类型保留给既有测试）。
- `crates/xy-reader-host/src/error.rs`：新增 `HostError::Source(String)`（启动装配失败）。
- `crates/xy-reader-host/src/lib.rs`：登记 `chapter_router`、`composite_discovery` 模块。

## 3. Core / Feature / UI 改动

- `crates/xy-reader-core/src/search/source_failure.rs`：`user_message` 映射 `Network→网络连接失败`、`Timeout→请求超时`、`Parse→页面解析失败`、`Rule→书源规则未匹配`、`Script→书源脚本执行失败`、`Cancelled→请求已取消`、`Unsupported→暂不支持该类型`、`Platform→平台能力异常`；来源名为空回退「书源」。
- `crates/xy-reader-core/src/error.rs`：`ReadingError::user_message()`。
- `crates/xy-reader-feature/src/search/mod.rs`：`SearchState::Partial`；全部失败仅保留友好摘要；部分失败保留失败对象供 UI 展示。全失败判定保持「items 为空且 failures 非空」。
- `crates/xy-reader-feature/src/**/*.rs`：状态机内 `error.to_string()` 替换为 `error.user_message()`（`ReadingError` 的非源错误行为不变）；触及 `book_detail`、`book_switch`、`import_book`、`reader`、`bookmark`、`bookshelf`、`explore`、`home`、`rule`、`settings`、`source`、`subscription` 等。
- `apps/reader-slice/src/bindings/search.rs`：`apply_search_state` 处理 `Partial`，`Error` 直接显示 Feature 的友好串；`execute_search` 抽出 `search_result_items`/`failures_summary` 并同步 `window.set_search_query(query)`；`search_detail_keys` 对 `Ready`/`Partial` 均保留详情键。
- `apps/reader-slice/ui/pages/SearchPage.slint`：既有 `message` 条内增加右侧「重试」按钮（`x: parent.width - 78px; width: 66px; height: 30px`），文本宽度改为 `parent.width - 96px`；全部使用 `Theme.*` token，无硬编码颜色/字号；不新增页面/路由/全局属性。

## 4. 测试与验证

| 项目 | 命令 | 结果 |
|---|---|---|
| 五 crate 测试 | `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **169 passed / 0 failed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host **81**） |
| 根 workspace | `cargo test --workspace --offline` | **307 passed / 0 failed** |
| 切片测试 | `cd apps/reader-slice && cargo test --offline` | **16 passed / 0 failed** |
| 切片构建 | `cd apps/reader-slice && cargo build --offline` | 通过、零告警 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行`；0 errors / 0 warnings（上限 760） |
| 格式检查 | 根与切片 `cargo fmt --all --check` | 通过 |
| 旧 crate 回归 | 包含在根 workspace 全量测试中 | 通过 |

新增测试覆盖（Host `u_p3_real_source_host.rs`）：

1. `p3_host_real_source_end_to_end_and_failed_switch_keeps_old_source`：空库启动 → 导入甲源（搜索字段含 `@js:`，真实走生产 QuickJS，结果名「剑来JS」）→ 真实搜索（不混入夹具《苍穹剑录》）→ 详情 Ready → 加书架 → 更新目录 → 打开阅读正文 `Ready` 且含 mock 正文（`FixtureSource.fetches()==0`）→ 导入乙源生成换源候选 → 令乙源详情返回 500 → `shelf_book_switch_to` 失败，错误为「网络连接失败」、不含 snippet，旧书 `source_key`/来源名/目录数/阅读器来源均保持甲源。
2. `p3_partial_and_all_source_failures_are_friendly_and_never_fall_back_to_fixture`：仅失败源时搜索「苍穹」返回 `Error("全部源失败：失败源：网络连接失败")`，不回落夹具；加入好源后为 `Partial`，保留 1 条结果与 1 个 `Network` 失败，友好文案不含 snippet。

## 5. 界面实测（Xvfb `:100` + Openbox，`docs/test/evidence/p3/`）

环境：Xvfb `:100` 1920×1080；数据目录 `/tmp/p3-ui-data`（启动生成 schema 后以 sqlite 注入指向 `127.0.0.1:18089` 的测试源）；独立 Python 本地 Mock 站；`XINGYUE_SLICE_DATA_DIR=/tmp/p3-ui-data ./apps/reader-slice/target/debug/xingyue-reader-slice`；`import -window` 截图；窗口由 `xdotool` 调整到 1280×800 与 720×520。测试源与数据均为本轮临时夹具，不进入仓库。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 1280×800 全部源失败 | 搜索页降级左侧双栏；消息条显示「全部源失败：失败源：网络连接失败」+「重试」按钮，输入框保留关键词，无夹具示例书 | `01-search-all-failed-1280.png` |
| 720×520 全部源失败 | 单栏搜索页，消息条文案与按钮完整可读、无溢出 | `02-search-all-failed-720x520.png` |
| 1280×800 部分源失败 | 显示「部分源失败：失败源：网络连接失败」+「重试」；结果列表保留甲源「剑来JS / 甲源 · text」（运行生产 JS 规则） | `03-search-partial-1280.png` |
| 720×520 部分源失败 | 单栏下消息条与结果卡片完整可读，输入框显示 `sword` | `04-search-partial-720x520.png` |
| 720×520 真实源详情 | 点击结果后进入详情页，显示《剑来》、作者与简介（真实详情/目录请求成功） | `05-detail-real-source-720x520.png` |
| 720×520 重试 | 点击「重试」后 mock 日志新增 `GET /s?q=sword...&src=fail` 与 `...src=a` 两条请求，保留上次关键词；禁用甲源后再点重试仅请求失败源，消息切换为「全部源失败：失败源：网络连接失败」 | `06-search-retry-after-partial-720x520.png` |

> 证据目录 `docs/test/evidence/p3/` 共 6 张。实测期间发现并修正：从发现页发起搜索后，搜索页输入框未同步关键词，导致首次点「重试」以空关键词重搜；已在 `execute_search` 写入 `search_query` 并复测通过。

## 6. 文档同步

- 更新：`XY-PLAN-008`（P3 已完成、P4 待做、基线 169/307/16、§6.1 进展、§7 失败矩阵、变更记录）、`XY-PLAN-009`（前置改为 P4，P3 完成）、`XY-PLAN-011`（当前 P4 仍走旧引擎）、`XY-ARCH-005`（§4.2 Host 双轨/三路路由、§8.1）、`XY-ARCH-007`（Host 目录树新增两文件）、`XY-ARCH-009`（网络/规则行与变更记录）、`XY-ARCH-010`（§0 现状）、`README.md`、`00-项目文档总索引.md`（v4.41）、`XY-OVERVIEW-001`（v1.7 补充）。
- 新增：本记录 `XY-IMPL-029`。

## 7. 回归确认

- VS-16～VS-21 相关 Host 集成（`a`～`t`）与切片 16 项测试全部通过；无真实源时 `b_find_and_add_book` 等夹具发现/正文路径不变。
- `ui_gate` 通过，`app.slint` 行数维持 686，未新增 Route/页面。
- 切片构建零告警；两个 workspace 格式检查通过。

## 8. 已知边界与后续

1. **UI 主线程同步调用在线路径（未解决）**：P3 按计划完成 Host 双轨与 UI 提示，但切片 Binder 仍在 Slint 回调内同步调用 `host.search_mut()/detail_mut()/reader_mut()` 等；接入真实网络后最长会阻塞到平台适配层单请求超时（旧引擎默认 30s，`SearchCancel` 未在 UI 侧使用），不满足 `XY-ARCH-011`「UI 主线程禁止网络/JS/长事务」的目标。后续需将搜索/详情/换源/阅读正文等耗时操作迁移到后台工作线程 + 事件循环回投，或引入 Host 异步命令/任务句柄；在此之前不宣称在线链路达到正式 UI 线程安全要求。P3 未新增线程池，Host/Platform 每次请求仍由 `call_with_timeout` 创建工作线程。
2. **真实外网与证书**：仅验证 `127.0.0.1` 本地 HTTP Mock；真实站点（HTTPS、重定向、编码、Cookie/Header、自签证书）未实机验证；`XY-ARCH-009` 保持 🟡，不标 ✅；Windows/Android 未运行。
3. **P4 未开始**：真实词典规则执行器、真实 RSS/Atom 订阅、旧引擎兼容语料回归仍待做；`FixtureDictionaryExecutor`/`FixtureFeedFetch` 保留。
4. **`@js:` 仍依赖旧 `xy-js`/QuickJS 运行时**：仅验证简单字段脚本与本地 HTML/JSON 规则；真实站点脚本兼容性与资源占用待外网实测；XY-IR 迁移仍按 `XY-PLAN-011` 不偷跑。
5. **搜索页消息条为单行 elide**：多源同时失败时摘要会被截断（首个失败可见）；当前未做失败明细展开/多行列表，后续可补 Popover 或结果页失败分组。
6. **换源失败 UI 文案**：`BookSwitchFeature` 已保存 `error.user_message()`；但本轮未对换源弹层内失败态单独截图（Host 集成测试覆盖失败保留旧源与友好文案）。
