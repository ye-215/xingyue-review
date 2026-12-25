# XY-IMPL-027：真实源接入准备 P1/P2 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-027 v1.0 |
| 日期 | 2026-12-25 |
| 阶段 | `XY-PLAN-008 v1.0` P0 文档复核 + **P1 Core/Data 源端口与错误契约** + **P2 Platform 真实源适配器（无 JS）** |
| 依据 | `XY-PLAN-008 v1.0 §0–§6`、`XY-ARCH-010 v1.0`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-009 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-ENG-002 v1.0` |
| 结论 | D1/D2/D3 已采纳并落地：`BookDiscoveryPort` 四方法带 `&SourceRequestContext`，`search_books` 返回 `SearchBooksResult { items, failures }`；新增 `ReadingError::SourceFailed` 与 `DataError::SourceFailure(SourceFailure)`；Platform `source_bridge/` 以 `LegacySourceDiscovery`/`LegacyChapterSource` 包装旧 `xy-source` 引擎，首期无 JS、零外网 MockFetcher 测试。五 crate **163 passed**（Core 31 / Data 16 / Platform 27 / Feature 10 / Host 79；较 P1 前 138 新增 25）、根 workspace **301 passed**、切片 **16 passed** 且构建通过、`tools/ui_gate.py` 通过（`app.slint=686`，0 errors / 0 warnings）。P2b（JS）、P3（Host 双轨接线/UI 提示）、P4（真实词典执行器）未开始 |

## 1. 范围与结论

- **P0 文档复核（已完成）**：在 `XY-PLAN-008` 新增 §0.1 直接/间接约束清单、§0.2 复核修订与 §6.1 实施进展；修正 `BookSourceType` Legado 数值（Text=0 / Audio=1 / Image=2 / Video=3 / Other=4，Rss 落 4）、`raw_json` 空串策略、`SourceCancel` 回调传播、`search_books` 全失败返回 `Ok(failures)`、`detail_key` 编码、`DataError` 新变体与 `ReadingError::SourceFailed` Display 等歧义/错误；依赖 allowlist 收紧为直接 `xy-domain`/`xy-net`/`xy-source`（`xy-rule` 经 `xy-source` 传递，Platform 源码不直接 import）。
- **P1 Core/Data 契约（已完成）**：
  - Core `search/source_request.rs`：`SourceCancel`（`new/cancel/is_cancelled/on_cancel/child`；父取消向子传播，子不反传）、`SourceRequestContext { cancel, timeout_ms }`（0 表示用适配器默认预算）。
  - Core `search/source_failure.rs`：`SourceErrorKind { Network, Timeout, Parse, Rule, Script, Cancelled, Unsupported, Platform }`、`SourceFailure`（`kind/stage/field/rule/source_key/source_name/request/message/retryable/timed_out/response_snippet`，snippet 按字符截断 ≤ `MAX_SOURCE_SNIPPET_CHARS=2048`）、`SearchBooksResult { items, failures }`。
  - Core `error.rs`：`ReadingError::SourceFailed { failure: SourceFailure }`（`#[error("source failed: {failure}")]`）。
  - Core `BookDiscoveryPort` 四方法改为带 `ctx: &SourceRequestContext`；`search_books -> Result<SearchBooksResult, ReadingError>`；`fetch_chapters(source_key, book_url, toc_url, ctx)`。同步调用点：`SearchBooks`、`LoadBookDetail`、`AddBookByUrl`、`UpdateCatalog`、`SwitchBookSource`、`FindBookSourceCandidates`。
  - Data `error.rs`：新增 `DataError::SourceFailure(SourceFailure)` 并保留 `Source(String)`；`into_reading_error` 将 `SourceFailure` 映射 `ReadingError::SourceFailed`，`Storage`→`Storage`，`Source(String)`/`Blob(String)` 仍 `ContentUnavailable`，`Invalid` 仍 `InvalidInput`；`cache_repository` 穷举匹配补分支；`ChapterContentService` 保留 `SourceFailed`、`Storage` 与 `ContentUnavailable` 分类（失败不写缓存）。
  - Data `FixtureBookDiscovery` 与 Host `ScriptedDiscovery` 等测试替身适配新签名（搜索返回 `SearchBooksResult { items, failures: vec![] }`）。
  - Feature `search`：`Ok(result)` 中 items 空且 failures 非空映射 `SearchState::Error("搜索失败：...")`，空且无失败为 `Empty`，部分失败保留 `Ready(items)`；`HomeFeature` 同口径保留旧推荐。
  - 依赖收紧：`xy-reader-host` 重导出 `xy_reader_data::{ChapterSourceAdapter, DataError}`；`apps/reader-slice/src/fixtures/sample_source.rs` 改用 Host 重导出；`apps/reader-slice/Cargo.toml` 删除 `xy-reader-data` 直接依赖。
- **P2 Platform 真实适配器（已完成，无 JS）**：
  - `crates/xy-reader-platform/Cargo.toml` 新增旧引擎依赖 `xy-domain`、`xy-net`、`xy-source`（未直接加 `xy-rule`）；`src/lib.rs` 注册 `pub mod source_bridge;`。
  - `source_bridge/mapping.rs`：`FIXTURE_PREFIX="fixture://"`、`is_fixture_key`、`legado_source_type`、`to_legacy_source`（`raw_json` 空串、未启用 `js_lib` 不泄漏、空 URL/name 返回 `Unsupported`、`weight as f64` 等）、`ensure_text_source`（非 Text 返回 `Unsupported`，field `sourceType`）、`encode_detail_key`/`decode_detail_key`（JSON 数组 `[source_id, book_url]`）、`chapter_url_with_options`（仅非空对象时 `url,{json}`）；含 5 项单测。
  - `source_bridge/errors.rs`：`legacy_cancel`（同步注册 `on_cancel` 置旧令牌）、`effective_timeout_ms`（默认 30_000ms）、`sanitize_request_url`（去 query/fragment、截断 512）、`map_xy_error`（`Network`→`Network`/超时 `Timeout`、`Rule/Script/Parse/Platform/Quota/Cancelled` 映射、snippet 截断）、`to_reading_error`/`to_data_error`（`Storage` 保留 `Storage`，其他走 `SourceFailure`）、`call_with_timeout`（工作线程 + 20ms 轮询父取消/截止时间）；含 3 项单测。
  - `source_bridge/discovery.rs`：`LegacySourceDiscovery { sources: Arc<dyn BookSourceRepository>, engine: Arc<SourceEngine>, max_concurrency, default_timeout_ms }`，`with_default_http`（`HttpClient::new()` + `SourceEngine::new(http, None)`）与 `with_engine`；实现 `BookDiscoveryPort` 四方法：搜索过滤启用且 Text 且非 `fixture://` 的源，调用 `search_batch`（`max_concurrency`、`per_source_timeout`、`explore_fallback: true`），失败映射到 `failures`（`timed_out` 报告为 `Timeout`）；`load_book_detail` 解码 `detail_key`、取启用源、`detail` + `toc` 拼装 `BookDetail` 并保留 `toc_url`；`fetch_chapters` 按 `source_key` 取启用非夹具源并调 `toc`；`resolve_book_url` 优先匹配 `book_url_pattern`，非法正则记录 `Rule`/`stage="resolve"`/`field=Some("bookUrlPattern")` 并跳过该源，其余按输入顺序尝试 `detail`，全部失败返回结构化 `SourceFailed`（优先 pattern 配置错误）。
  - `source_bridge/chapter.rs`：`LegacyChapterSource` 实现 `ChapterSourceAdapter::fetch_text`；`fixture://` → `DataError::Invalid`，缺失/停用源 → `DataError::Source(String)`，非 Text/转换失败 → `DataError::SourceFailure`；以默认上下文 + `call_with_timeout` 调 `engine.content(&legacy, book_url, chapter_url, chapter_title, None, cancel)`，成功返回清洗后正文，失败映射 `Cancelled/Timeout/XyError`；不挂旧引擎缓存（正文缓存仍归新基线 `ChapterContentService`）。
  - `source_bridge/tests.rs`：8 项零外网 MockFetcher + 内存 `BookSourceRepository` 单测，覆盖多源部分成功/全部失败、夹具与非文本书源隔离、详情+目录、章节 `url,{json}` options 透传（Mock 校验 `Referer` 头）、非法/缺失/停用 `detail_key`、目录坏规则保留 stage/field/snippet、URL pattern 匹配与回退及非法正则、搜索超时/目录超时/预取消、正文适配器拒绝夹具与缺失源。
- **明确不做（留后续）**：P2b `xy-js`/`QuickJsEvaluator`；P3 Host `CompositeBookDiscovery` 双轨路由、在线正文路由、搜索/换源部分失败 UI 提示与桌面实测；P4 真实词典规则执行器；`XY-ENG-002` 自动化依赖门禁尚未落脚本（本记录先登记 allowlist 事实）。

## 2. 改动文件

**Core**（`crates/xy-reader-core/`）
- 新增 `src/search/source_request.rs`、`src/search/source_failure.rs`；
- 修改 `src/{error.rs,lib.rs}`、`src/search/mod.rs`、`src/search/ports/book_discovery_port.rs`、`src/search/usecases/{search_books,load_book_detail,add_book_by_url}.rs`、`src/library/usecases/{update_catalog,switch_book_source,find_book_source_candidates}.rs`。

**Data**（`crates/xy-reader-data/`）
- 修改 `src/{error.rs,lib.rs}`、`src/reader/chapter_content.rs`、`src/cache/cache_repository.rs`、`src/search/discovery_fixture.rs`。

**Feature**（`crates/xy-reader-feature/`）
- 修改 `src/search/mod.rs`、`src/home/feature.rs`。

**Host**（`crates/xy-reader-host/`）
- 修改 `src/lib.rs`（重导出 `ChapterSourceAdapter`/`DataError`）、`tests/s_vs20_home_goal.rs`。

**Platform**（`crates/xy-reader-platform/`）
- 新增 `src/source_bridge/{mod.rs,mapping.rs,errors.rs,discovery.rs,chapter.rs,tests.rs}`；
- 修改 `Cargo.toml`、`src/lib.rs`。

**App（`apps/reader-slice/`）**
- 修改 `Cargo.toml`（移除 `xy-reader-data` 直接依赖）、`src/fixtures/sample_source.rs`（改用 Host 重导出）。

**文档**
- 修改 `XY-PLAN-008`（状态/约束/修订/§6.1 实施进展）、`XY-SPEC-003`（§2.12 契约与变更记录）、`XY-ARCH-005/007/009/010`、`README.md`、`XY-OVERVIEW-001 v1.7`、`00-项目文档总索引.md`（v4.38）；新增本记录 `XY-IMPL-027`。

## 3. 接口与数据登记

- **Core 模型**：`SourceCancel`、`SourceRequestContext { cancel, timeout_ms }`、`SourceErrorKind`、`SourceFailure`（11 字段）、`SearchBooksResult { items, failures }`；错误 `ReadingError::SourceFailed { failure }`。
- **Core 端口**：`BookDiscoveryPort::{search_books, load_book_detail, fetch_chapters, resolve_book_url}` 均带 `&SourceRequestContext`；`search_books` 返回 `SearchBooksResult`；`source_key = BookSource.source_url`；`detail_key = JSON [source_id, book_url]` 不透明串；固定 `page=1`。
- **Data 错误**：`DataError::SourceFailure(SourceFailure)` 新增，`DataError::Source(String)` 保留；映射与缓存失败不落错误缓存规则不变。
- **Platform 适配器**：`LegacySourceDiscovery`（`with_default_http` / `with_engine`）实现 `BookDiscoveryPort`；`LegacyChapterSource`（`with_default_http` / `with_engine`）实现 `ChapterSourceAdapter`；首期 `SourceEngine::with_fetcher(..., None)`，无 JS；不暴露旧类型到 Core/Feature/UI。
- **依赖 allowlist 事实**：`xy-reader-platform` 直接依赖旧 crate `{xy-domain, xy-net, xy-source}`；`xy-rule` 由 `xy-source` 传递引入，Platform 源码未直接 import；退出条件：XY-IR/新执行引擎落地后移除旧引擎依赖。`apps/reader-slice` 不再直接依赖 `xy-reader-data`。
- **数据/迁移**：无新表、无新迁移，schema 仍 **v11**。

## 4. 验证记录

| 验证项 | 结果 |
|---|---|
| 五 crate 测试 `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **163 passed, 0 failed**：Core 31 / Data 16 / Platform 27 / Feature 10 / Host 79（Platform 含 `source_bridge` 16 项：mapping 5 + errors 3 + tests 8；原有 Platform 11 项不变） |
| 根 workspace `cargo test --workspace --offline` | **301 passed, 0 failed** |
| 切片 `apps/reader-slice` `cargo test --offline` / `cargo build --offline` | **16 passed, 0 failed** / 构建通过 |
| `python3 tools/ui_gate.py` | 通过：`app.slint=686` 行（冻结上限 760），errors=0 warnings=0 |
| 格式 | 两个 workspace `cargo fmt --all` 已执行；无新增 `source_bridge` 警告（`xy-reader-data` `with_dicts` 与部分 Host 测试辅助方法未使用为既有告警，未新增） |

**P2 新增测试清单**（`crates/xy-reader-platform/src/source_bridge/`）：

- `mapping.rs` 5 项：Legado 类型码、typed 字段映射与 `js_lib`/`raw_json` 空串、空 URL/name 与非文本拒绝、`detail_key` 含分隔符 URL 往返、章节 options 仅非空对象保留；
- `errors.rs` 3 项：取消监听同步置位旧令牌、`XyError`→`SourceFailure` 各分类与上下文截断、`call_with_timeout` 超时/取消；
- `tests.rs` 8 项：多源部分成功/全部失败、夹具/非文本隔离、详情+目录+options 正文抓取、`detail_key` 校验与停用源拒绝、目录坏规则保留字段/摘要、URL pattern 匹配/回退/非法正则、超时与取消、正文适配器拒绝夹具/缺失源。

## 5. 自查与复核

- **分层**：Core 不依赖旧 `xy-*`/网络/SQL/Slint；Data 只做仓储映射与错误归类；Platform `source_bridge` 是唯一接触旧 `xy_domain`/`xy_net`/`xy_source` 的新基线模块，旧类型仅在 `mapping`/`errors`/`discovery`/`chapter` 内部转换，不进入端口返回值；Feature/Host/App 无旧引擎类型；未新增 `let _ =` 吞错。
- **行为保持**：P1/P2 不改 UI/Route/主题/`app.slint`；切片与 Host 既有测试全绿；`apps/reader-slice` 仍用 `SampleSource` 夹具，真实适配器未在 Host 注入，无隐式外网访问；夹具回归不混入真实源。
- **错误语义**：`search_books` 全部源失败返回 `Ok(failures)`、部分失败保留成功 items；Feature 全失败才能进入 Error；`DataError::SourceFailure` 在正文链路保留 `ReadingError::SourceFailed` 且失败不写缓存；`response_snippet` 统一 ≤2048 字符；请求 URL 脱敏不含 query/fragment/Cookie/Token。
- **错误自查修正**：P2 实现过程中修复 `resolve_book_url` 对非法 `bookUrlPattern` 源未跳过、`fetch_chapters` 对 `fixture://` 源未拦、测试 URL path 解析错误与未使用导入；`XY-PLAN-008` 原文 `ReadingError` Display `{failure:?}` 与 `legacy_source` 命名已按代码修正为 `{failure}` 与 `to_legacy_source`；依赖 allowlist 与 P2 测试路径已按实际落地登记。
- **文档同步**：`XY-SPEC-003 §2.12`、`XY-ARCH-005 §4.2/§8.1`、`XY-ARCH-007 §2.3`、`XY-ARCH-009 §1`（网络/规则行改为 Linux 🟡、Windows/Android 仍 ⬜）、`XY-ARCH-010 §0/§5.1`、`XY-PLAN-008`、README、OVERVIEW、总索引（v4.38）已同步；未把真实外网/JS/跨平台标为已完成。

## 6. 已知边界与后续

1. **首期无 JS**：`SourceEngine::with_fetcher(..., None)`；规则中的 `@js:` 会以 `Script`/`Unsupported` 失败并保留字段上下文，未验证真实 JS 源；P2b 引入 `xy-js`/`QuickJsEvaluator` 后再补 `@js:` 成功/异常/3s 超时/取消测试。
2. **真实外网未验证**：所有测试使用 MockFetcher 零外网；`with_default_http` 采用 `HttpClient::new()`（非 permissive），自签证书/站点编码/限流/连接超时留 P3 实机验证；`XY-ARCH-009` 网络与规则行仅标 🟡。
3. **Host/UI 未切换**：切片仍走 `SampleSource`/夹具；真实书源发现路由、在线正文分支、搜索部分失败/全部失败提示、换源失败保留旧源与 UI 实测均属 P3，当前无真实源端到端 UI 证据。
4. **词典执行器仍夹具**：`FixtureDictionaryExecutor` 不变，真实词典规则执行器属 P4。
5. **架构门禁**：`tools/ui_gate.py` 通过，但 `XY-ENG-002` 的依赖边 allowlist 自动检查尚未落脚本；本记录与 `XY-PLAN-008` 已登记 `xy-reader-platform -> {xy-domain, xy-net, xy-source}` 事实与退出条件，后续补门禁脚本。
6. **平台范围**：仅在 Linux 开发环境构建/测试，未在 Windows/Android 新壳上运行；`apps/reader-slice` 构建通过但无真机/桌面窗口实测（本阶段不改 UI）。

## 7. 复核结论

- **P0/P1/P2 完成**：源端口/错误契约与 Platform 无 JS 真实源适配器已落地，结构化失败/取消/超时/部分成功语义有单测锁定；五 crate 163 / 根 workspace 301 / 切片 16 / `ui_gate` 通过。
- **下一步**：按 `XY-PLAN-008 §6` 由用户确认后进入 **P2b（JS 打开）** 或先做 **P3（Host 双轨接线与 UI 失败提示）**；在真实外网与桌面实测前，不宣称在线书源链路端到端完成。
