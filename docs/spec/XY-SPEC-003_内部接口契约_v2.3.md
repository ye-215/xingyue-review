# XY-SPEC-003：内部接口契约（trait、命令与线程模型）v2.3
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-003 |
| 版本 | v2.3（2027-01-01：发现书单与书架按行虚拟化模型——`ExploreUi`/`ShelfUi` 直接替换平铺 `books` 为 `book-rows` 行模型，新增列数/总数/网格视图投影与回调；原 v2.2（补充 1：WebView 页面执行端口）归档保留为 `XY-SPEC-003_内部接口契约_v2.2.md`，内容不变） |
| 日期 | 2026-12-26（2026-12-29 缓存契约补充；2026-12-31 搜索会话契约 Phase 0～6 补充；2027-01-01 v2.3 发现书单/书架行模型契约） |
| 状态 | 评审中（§1–§2.11 为 Phase 1a 旧基线；§2.12 起为新基线契约；§2.13 为新基线 UI 契约） |
| 关联 | XY-ARCH-005 v1.2、XY-ARCH-007 v1.3、XY-ARCH-008 v1.0、XY-ARCH-010 v1.2、XY-ARCH-011 v1.2、XY-ADR-0020 v1.0、XY-ADR-0021 v1.0、XY-ARCH-013 v1.0（补充 1）、XY-PLAN-030 v1.0、XY-DESIGN-003 v0.4、XY-DESIGN-004 v1.2、XY-DESIGN-005 v1.0、XY-SPEC-005 v0.2、XY-SPEC-007 v2.1、XY-ADR-0012、XY-ADR-0013、XY-PLAN-006 v1.1、XY-PLAN-008 v1.0、XY-PLAN-013 v1.0（补充 2）、XY-PLAN-014 v1.0；保留 Phase 1a 关联 |

## 1. 边界与依赖方向

```
xy-app ──► xy-ui ──► ViewModel ──► xy-source / xy-library / xy-local / xy-text / xy-render
             │                         │
             └── PlatformBridge ◄──────┤（trait 定义放 xy-domain，由 xy-platform 实现）
xy-rule ──► JsEvaluator (trait, xy-domain) ◄── xy-js
xy-render ──► xy-text（PageScene）+ xy-domain（PageFrame / ReaderSurface）
xy-reader ──► xy-local（章节源）+ xy-text（排版）+ xy-render（光栅）+ xy-storage（进度）+ xy-domain（实体）
xy-cli（read 子命令）──► xy-reader
apps/android（Slint 同进程壳）──► xy-storage / xy-local / xy-reader / xy-source / xy-net / xy-js
xy-text 不依赖 UI/渲染/网络/存储；xy-net 不懂书源语义
```

- `xy-domain` 不依赖 UI、网络、存储实现；所有 trait 对象安全（`Send + Sync`，除 `ReaderSurface` 绑定 UI 线程的约束另注）。
- 依赖方向实现说明（T17）：`PageScene` 当前定义在 `xy-text`，因此 `xy-render` 单向依赖 `xy-text`（取 `PageScene`）与 `xy-domain`（`PageFrame`/`ReaderSurface`）；`xy-text` 不依赖 `xy-render`，`xy-render` 不依赖 Slint 与任何 `spikes/*`。后续若把 `PageScene` 迁入 `xy-domain`，可去掉 `xy-render → xy-text` 边。
- 跨 FFI/跨进程只传可序列化 DTO（`serde`），不传 trait 对象与 `anyhow`。
- `xy-rule` 的 XY-IR 方案实施待定（ADR-0008 v1.1）；本契约只冻结 `JsEvaluator` 抽象与规则阶段输入/输出，不绑定内部规则实现。
- 1a-2 实现说明：为支持规则内嵌 JS（`@js:` / `<js>` / `getString` 递归）并避免 `xy-rule` ↔ `xy-js` 循环依赖，`xy-rule` 暴露进程级 `install_js_hook` 钩子，由 `xy-js::install_js_hook()` 安装；对外统一通过 `xy-domain::JsEvaluator`（默认实现 `xy-js::QuickJsEvaluator`）调用。
- T18 实现说明：`xy-reader` 是阅读编排层，单向依赖本地书/排版/光栅/存储/领域实体，不反向依赖 UI；`xy-local`/`xy-text`/`xy-render` 均不感知 `xy-reader`。
- T19 实现说明：`apps/android`（独立 `[workspace]`，crate `xingyue-android`）是 Slint + 核心同进程壳；UI 层不持有核心 trait 对象，通过 `app_core`/`UiContext` 调用 `xy-reader`/`xy-storage`/`xy-source`；搜索 HTTP/JS 在后台线程，结果经 `mpsc` 回 UI；不改变核心 crate 依赖方向。

## 2. 核心 trait

### 2.1 `JsEvaluator`（xy-domain）

```rust
pub struct JsRequest {
    pub script: String,
    pub phase: SourcePhase,           // Search/Explore/Detail/Toc/Content
    pub bindings: serde_json::Value,  // key/page/baseUrl/book/chapter/source 等
    pub timeout: Duration,            // 默认 3000ms
    pub memory_limit_bytes: u64,      // 默认 64MB
    pub cancel: CancelToken,
}
pub struct JsResponse { pub value: serde_json::Value, pub logs: Vec<String>, pub elapsed_ms: u64 }

pub trait JsEvaluator: Send + Sync {
    fn eval(&self, req: JsRequest) -> Result<JsResponse, XyError>;
    fn eval_sync_bridge(&self, req: JsRequest) -> Result<JsResponse, XyError>; // 允许 java.ajax 阻塞桥（工作线程池内）
}
```

- 实现：`xy-js`（rquickjs + Rhino-lite，复用 S2 harness 语义）；每次调用独立 Runtime 或受限池，超时/取消/内存上限必生效；`XyError::Script` 携带 `message/stack/phase`。
- 同步桥 `java.ajax` 在 JS 工作线程内阻塞 HTTP 客户端（独立 HTTP 客户端，不复用 tokio 主运行时），超时与取消沿用 `JsRequest`。

### 2.2 `PlatformBridge`（xy-domain）

```rust
pub trait PlatformBridge: Send + Sync {
    fn platform(&self) -> Platform;                       // Windows/Android/Desktop
    fn app_dirs(&self) -> AppDirs;                        // data_dir/cache_dir/log_dir/backups_dir
    fn read_file(&self, uri: &str, max_bytes: u64) -> Result<Vec<u8>, XyError>;
    fn write_file(&self, dir: AppDirKind, name: &str, bytes: &[u8]) -> Result<String, XyError>;
    fn delete_file(&self, uri: &str) -> Result<(), XyError>;
    fn pick_file(&self) -> Result<Option<PickedFile>, XyError>;   // 桌面 rfd / Android SAF
    fn show_toast(&self, msg: &str);
    fn copy_text(&self, text: &str) -> Result<(), XyError>;
    fn open_url(&self, url: &str) -> Result<(), XyError>;
    fn log(&self, level: LogLevel, target: &str, msg: &str);
    fn network_status(&self) -> NetworkStatus;
}
```

- `WebViewBridge` 作为独立可选 trait（Phase 1b）：`open(&self, req: WebViewRequest) -> Result<WebViewResult, XyError>`，仅 Android 实现；未注入时依赖 WebView 的源返回可解释 `XyError::Platform("webview_unavailable")`。

### 2.3 `ReaderSurface`（xy-domain，由 `xy-render` 实现）

```rust
pub trait ReaderSurface {
    fn resize(&mut self, width_px: u32, height_px: u32, scale: f32);
    fn present(&mut self, frame: &PageFrame);   // CPU 后端：RGBA8 缓冲；GPU 后端可走纹理句柄
    fn clear(&mut self);
}
```

- `xy-render` 只输出页图/场景，不依赖 Slint；Slint 通过 `slint::Image` 显示。页面 LRU 见设计 §4.4。
- T17 实现：`xy_render::CpuReaderSurface`（CPU 表面）实现本 trait：`resize` 记录视口/缩放并清空上一帧；`present` 保存 `PageFrame` 克隆并累计 `present_count`；`clear` 丢弃上一帧；`last_frame()`/`dimensions()`/`scale()` 供 UI/测试读取。`PageFrame` 像素为 RGBA8（不透明背景，alpha=255），与 `slint::Image::from_rgba8` 对齐。

### 2.4 `TtsEngine`（Phase 2 实现，先冻结）

```rust
pub trait TtsEngine: Send + Sync {
    fn speak(&self, req: TtsRequest) -> Result<TtsHandle, XyError>;
    fn stop(&self, handle: &TtsHandle) -> Result<(), XyError>;
    fn pause(&self, handle: &TtsHandle) -> Result<(), XyError>;
    fn resume(&self, handle: &TtsHandle) -> Result<(), XyError>;
}
```

### 2.5 `ContentCache` 与 `SourceEngine::content`（xy-source，T13）

```rust
// 旧接口仅保留为过渡/清理对照，禁止新实现调用：
pub fn content_cache_key_legacy(book_url: &str, chapter_url: &str) -> String;

// XY-PLAN-025 v1.1 章节正文缓存键（v3）：
// `chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`
// 首版 logical_chapter_key = 章节序号（chapter_index，十进制字符串）
pub fn content_cache_key(book_id: &str, source_key: &str, logical_chapter_key: &str) -> String;

pub trait ContentCache: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, XyError>;
    fn put(&self, key: &str, content: &str) -> Result<(), XyError>;
}

pub struct ContentOutcome {
    pub title: String,
    pub content: String,
    pub from_cache: bool,
    pub pages: usize,
}
```

- **缓存键（2026-12-29 补充，XY-PLAN-025 v1.1）**：新键为 `chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`，首版逻辑章节键为章节序号；旧的 `book_url + "\n" + chapter_url` / `source_content:*` / `chapter:<book_id>:<chapter_id>` 仅作过渡与幂等清理对照，不再作为新读路径。只缓存成功清洗并通过 50 字阈值的正文。命中时 `from_cache=true`、`pages=0`，不发起网络请求。缓存读写属尽力而为：存储层异常不阻断在线正文获取。
- `MemoryContentCache` 为进程内实现（测试/CLI 冒烟）；**生产持久化唯一落点归阅读层 `ChapterContentService`**（`xy-reader-store`，单层 `chapters/`），源引擎生产改用进程内 `MemorySourceCache`，不再写 `source_raw/`，`xy-source` 不反向依赖存储。
- **Phase 2 实现接口（2026-12-29，XY-IMPL-068）**：`ChapterContentPort` 增加 `load_content_force(book, chapter)`（默认回退 `load_content`），强制刷新绕过读取缓存、成功后覆盖当前源 v3 键，失败保留旧缓存；`ChapterContent` 增加 `cache_source_key: Option<String>`（`#[serde(default)]`），命中缓存记录写入正文的 `source_key`，换源只读回退时标明旧源，新抓取为 `None`。`ChapterContentService` 提供 v3 键辅助（`chapter_cache_key_v3/parse_chapter_cache_key_v3`）、`enforce_quota_for`、`cleanup_legacy_entries`、`reconcile`、`maintain_background`；`CacheStore` 增加默认 `touch_cache_entry`/`list_cache_entries_by_book`，`BlobStore` 增加默认 `list_paths`。`xy-reader-app::ChapterCacheExists` 仍按 `book_id + chapter_id` 查询当前条目，换源后新 `chapter_id` 的跨源状态联动归 Phase 4 换源/删除用例。
- **Phase 3 实现接口（2026-12-29，XY-IMPL-069）**：`ChapterContentPort` 增加默认 `is_cached(book, chapter) -> Result<bool, ReadingError>`（默认 `Ok(false)`；`ChapterContentService::has_cached_content` 只读检查当前源 v3 或同书旧源回退，不发起网络）。模型新增 `CacheTaskState`、`CacheRangeMode`、`CacheJobPriority`（`Current/Next/Manual/Prefetch`）、`CacheTaskSnapshot`、`select_cache_chapters`、`CacheConnectivityPort::is_wifi() -> Option<bool>` 与 `UnknownConnectivity`。App 新增 `ChapterCacheService`（`on_reading_progress`、`start_manual_batch`、`pause_manual_batch`、`resume_manual_batch`、`cancel_manual_batch`、`retry_failed_batch`、`snapshot`、`wait_until_manual_idle`）与 `ChapterCacheOptions`（默认 `worker_count=2`、`retry_backoff_ms=80`）；进程内队列按 `book_id:chapter_index` 去重，手动批次不跨进程持久化；仅可重试 `SourceFailed` 自动重试最多 2 次。Platform 新增 `BackgroundPlatform`、`NotificationPermission`、`CacheExecutionRoute` 与 `resolve_auto_cache_route`/`resolve_manual_cache_route` 策略函数（Android 实际前台服务/通知尚未实现，归 `XY-PLAN-010`）。Host 新增 `start_chapter_cache_batch`/`pause_chapter_cache_batch`/`resume_chapter_cache_batch`/`cancel_chapter_cache_batch`/`retry_failed_chapter_cache`/`chapter_cache_task_snapshot`/`wait_chapter_cache_idle`；当前不新增 UI 投影，UI 接线留 Phase 6。
- **Phase 4 实现接口（2026-12-29，XY-IMPL-070）**：`CacheRepository` 增加默认方法 `chapter_cached_by_index(book_id, chapter_index)` 与 `clear_book_source_stale(book_id, source_key, keep_chapter_indices)`；`ChapterCacheExists` 在 `chapter_id` 直接查询未命中时按章节逻辑序号回退查询，换源后新 `chapter_id` 仍能识别旧源缓存。`SwitchBookSource` 默认保留正文缓存（`DEFAULT_SWITCH_OPTIONS` 不再包含 bit 128），仅显式 `SWITCH_OPTION_DELETE_CACHE` 清理当前书全部正文缓存。`UpdateCatalog` 对当前 `source_key` 按「逻辑序号存在且标题/URL/卷标识未变化」保留章节缓存，其余当前源条目清理且不影响其他源。`LoadChapter::execute_with_anchor_force` 与 `ReaderChapterTask` 的 `force_refresh` 承载手动刷新当前章（绕过读取缓存并覆盖当前源缓存）；删书/批量删书继续先清理该书 v3 缓存行与 Blob。
- **换源读取补充**：同一 `book_id` 换源后当前 `source_key` 未命中时，可由 `ChapterContentService` 按逻辑章节键只读回退旧 `source_key` 条目并标明正文来源；手动刷新/重新下载走强制刷新绕过读取缓存并覆盖；禁止跨 `book_id` 或错章复用。旧源条目与 `chapter_id` 保留作溯源，删书按 `book_id` 清理行与 Blob（详见 `XY-PLAN-025 v1.1 §4.3/§5`）。
- `SourceEngine::content(source, book_url, chapter_url, chapter_title, chapter_options, cancel)` 支持 `ruleContent.title/content/nextContentUrl`、章节 `,{options}`（headers/charset 等）透传、多页正文拼接（上限 `CONTENT_MAX_PAGES = 10`）、去脚本/样式/注释/标签与块级换行、实体解码、有效正文 ≥50 字校验；错误统一带 `stage=content`、`field`、`rule` 与 2KB `response_snippet`。
- 正文下一页沿用前页请求头与非显式覆盖时的 charset；循环 URL 去重（记录每页最终重定向 URL）；`chapter_options` 中的 headers 优先于书源默认 header。
- T14 正文净化顺序：提取规则结果 → HTML 规范化（去脚本/样式/注释/标签、块级换行、实体解码，保留原始空白）→ 书源 `ruleContent.replaceRegex`（`##` 或 `@js:`/`<js>`）→ 段落清理 → 全局替换规则 → 50 字阈值校验并写入缓存。
- 注意：缓存的是替换后的正文；全局替换规则变更时由上层负责清空/失效章节缓存（`xy-source` 不感知规则版本）。

### 2.6 编排器、取回抽象与替换净化（xy-source，T14）

```rust
// xy-domain：取消令牌（T14 增加单向继承子令牌）
impl CancelToken {
    pub fn child(&self) -> CancelToken; // 父取消 → 子生效；子取消不反向影响父
}

// xy-source：HTTP 取回抽象（生产默认 HttpClient；离线回放/测试可注入）
pub trait HttpFetcher: Send + Sync {
    fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError>;
}
impl SourceEngine {
    pub fn with_fetcher(fetcher: Arc<dyn HttpFetcher>, js: Option<Arc<dyn JsEvaluator>>) -> Self;
    pub fn with_replace_rules(self, rules: Vec<ReplaceRule>) -> Self;
    pub fn search_keys(&self, source: &BookSource, key: &str, fallback_keys: &[String], page: i64, cancel: CancelToken) -> Result<SearchOutcome, XyError>;
    pub fn search_with_fallback(&self, source: &BookSource, key: &str, fallback_keys: &[String], page: i64, cancel: CancelToken) -> Result<SearchOutcome, XyError>;
    pub fn search_batch(&self, sources: &[BookSource], key: &str, page: i64, options: &SearchBatchOptions, cancel: CancelToken) -> Result<SearchBatchOutcome, XyError>;
    pub fn search_batch_default(&self, sources: &[BookSource], key: &str, page: i64, cancel: CancelToken) -> Result<SearchBatchOutcome, XyError>;
}

pub struct SearchBatchOptions {
    pub max_concurrency: usize,          // 默认 4
    pub per_source_timeout: Duration,    // 默认 30s
    pub fallback_keys: Vec<String>,      // 备用关键词
    pub explore_fallback: bool,          // 关键词全部失败后是否回退 exploreUrl 首分类（默认 true）
}
pub struct SourceSearchResult { source_url, source_name, ok, items, via, used_key, warnings, error, timed_out, elapsed_ms }
pub struct SearchBatchOutcome { items, sources, succeeded_sources, failed_sources, deduped_count, elapsed_ms }

// 替换净化
pub fn parse_legacy_replace_rule(raw: &str) -> Vec<(String, Option<String>)>;
pub fn apply_legacy_replace_regex(text: &str, raw_rule: &str) -> String;
pub fn apply_replace_rules(text: &str, rules: &[ReplaceRule], target: ReplaceScope) -> Result<String, XyError>;
```

- 单源/多源统一走 `search_batch`：按 `max_concurrency` 控制在途源数量；每源独立子 `CancelToken` 与 wall-clock 超时；父令牌取消时整体返回 `Err(XyError::Cancelled)`；单源失败/超时记录在 `sources[*]`，不中断其他源。
- 结果合并：按输入源顺序收集成功源条目，按 `book_url` 去重并保留首次出现；`deduped_count` 记录去重条数。
- 超时错误口径：`XyError::Network { status: None, url: source.url, message: "source_timeout_<ms>ms", retryable: true }`，`timed_out=true`。
- 书源 `ruleContent.replaceRegex`：支持 `##pattern##replacement`（多段连续 `##`、单段删除、非法正则退化为字面量）以及 `@js:` / `<js>...</js>`（`result` 为提取内容，JS 环境保留 `src`/书源变量）；`<js>` 后可跟尾部 `##` 规则。
- 全局替换规则：仅启用项生效；`ReplaceScope` 为 `title`/`content`/`all`；按 `sort_order` 稳定排序；`is_regex=true` 走 Rust `regex`（无效正则返回 `XyError::Parse`），否则字面量替换；空 pattern 忽略。书源 `replaceRegex` 先执行，全局规则后执行。
- `sourceRegex` 暂未进入 T14 最小集（保留字段，后续正文/资源阶段再定）。

### 2.7 调试 CLI（xy-cli，T14）

- 子命令：`search`、`explore`、`detail`、`toc`、`content`、`chain`（串联 5 链路并输出 JSON 报告）；`chain` 支持多候选书详情重试（`--detail-attempts`，默认 3）；T18 新增 `read`（本地 TXT 阅读/排版/光栅事件流与 SQLite 进度恢复，见 §2.10）。
- 离线模式：`--replay <manifest.json>` 注入 `ReplayFetcher`，manifest 条目按 URL 精确匹配优先、前缀匹配其次返回录制响应；不访问网络。`--replace-rules <json>` 加载全局替换规则。
- 用途：开发调试、真机外冒烟与 S2 录制语料离线回放回归；不进入 Android APK。

### 2.8 本地书（`xy-local`，T15）

`crates/xy-local` 迁入 Phase 0 S4 的 TXT 能力；EPUB 只冻结接口，当前返回 `Unsupported`。依赖仅 `encoding_rs` / `regex` / `serde`（不引入 zip/XML 依赖）。

```rust
pub enum LocalFormat { Txt, Epub }                     // from_path() 大小写不敏感
pub struct LocalOpenOptions { pub custom_toc_rule: Option<String> }

pub struct TxtChapter { pub title: String, pub start: u64, pub end: u64 }
pub struct TxtIndex {
    pub encoding: String,
    pub file_len: u64,
    pub streaming: bool,
    pub chapters: Vec<TxtChapter>,
}
pub struct LocalBookIndex {                            // 统一 DTO（format + TxtIndex 字段）
    pub format: LocalFormat,
    pub encoding: String,
    pub file_len: u64,
    pub streaming: bool,
    pub chapters: Vec<TxtChapter>,
}

pub struct TxtBook { /* 内存模式 text: Some；流式模式 path: Some + text: None */ }
impl TxtBook {
    pub fn from_bytes(bytes: &[u8], custom_toc_rule: Option<&str>) -> Result<Self, LocalError>;
    pub fn open(path: &Path, custom_toc_rule: Option<&str>) -> Result<Self, LocalError>;
    pub fn encoding(&self) -> &str;
    pub fn file_len(&self) -> u64;
    pub fn is_streaming(&self) -> bool;
    pub fn path(&self) -> Option<&Path>;
    pub fn chapters(&self) -> &[TxtChapter];
    pub fn decoded_text(&self) -> Option<&str>;         // 仅内存模式有值
    pub fn index(&self) -> TxtIndex;
    pub fn chapter_text(&self, index: usize) -> Result<String, LocalError>; // 换行规范化为 \n
}

pub enum LocalDocument { Txt(TxtBook) }                // 后续可扩展 Epub 变体
impl LocalDocument {
    pub fn format(&self) -> LocalFormat;
    pub fn index(&self) -> LocalBookIndex;
    pub fn chapters(&self) -> &[TxtChapter];
    pub fn chapter_text(&self, index: usize) -> Result<String, LocalError>;
}

pub trait LocalParser: Send + Sync {
    fn format(&self) -> LocalFormat;
    fn open(&self, path: &Path, options: &LocalOpenOptions) -> Result<LocalDocument, LocalError>;
}
pub struct TxtParser;                                  // 已实现
pub struct EpubParser;                                 // 占位：open 返回 Unsupported
pub fn parser_for(format: LocalFormat) -> Box<dyn LocalParser>;
pub fn open_local(path: &Path, options: &LocalOpenOptions) -> Result<LocalDocument, LocalError>;

pub enum LocalError {
    Io(String), Decode(String), Rule(String),
    Unsupported { format: String, message: String },
    OutOfRange { index: usize, len: usize },
}

pub fn decode_text(bytes: &[u8]) -> Result<(String, &'static str), LocalError>;
pub fn index_chapters_str(text: &str, rule: Option<&str>) -> Result<Vec<TxtChapter>, LocalError>;
pub fn index_txt_streaming(path: &Path, rule: Option<&str>) -> Result<TxtIndex, LocalError>;
pub fn read_txt_range(path: &Path, start: u64, end: u64) -> Result<String, LocalError>;
pub fn normalize_newlines(s: &str) -> String;
```

- **编码检测**：BOM（UTF-8 / UTF-16LE / UTF-16BE）优先 → 严格 UTF-8 → GB18030 与 Big5 严格解码候选按常用字比例择优；全失败返回 `LocalError::Decode`。BOM 不包含在解码文本内。
- **分章**：内置规则支持中文 `第N章/回/节/卷/部/集/篇`、`序章/楔子/引子/前言/尾声/后记/番外`、英文 `Chapter N`；标题行 trim 后 ≤60 字符。`custom_toc_rule` 为额外正则，空白视为未设置；非法正则返回 `LocalError::Rule`（不 panic）。无标题行与空文件返回 0 章（与 S4 黄金口径一致，兜底展示由阅读服务决定）。
- **打开策略**：文件 ≤ `DEFAULT_STREAM_THRESHOLD`（2MiB）或非 UTF-8 大文件走全量解码内存模式；>2MiB 的 UTF-8 文件优先流式索引（仅按行扫描，不载入正文）。非 UTF-8 大文件在流式检测到非 UTF-8 后回退全量解码，保证 GBK/UTF-16 可读。
- **流式索引**：固定 64KiB 块读取，逐块严格校验 UTF-8（跨块多字节序列拼接到下一块校验），单行缓存上限 512 字节（超长行不可能是标题，直接跳过）；支持标题行跨块边界。偏移为原始文件字节偏移（UTF-8 BOM 计入，首章 `start` 可为 3）。
- **读章**：`chapter_text` 小文件从解码文本切片，大文件按 `start..end` seek 读取；统一把 `\r\n`/`\r` 规范化为 `\n`，会保留章节标题行。流式区间严格要求为合法 UTF-8。`read_txt_range` 返回原始换行、校验 `start ≤ end`、不越界且单次 ≤ `MAX_READ_RANGE_BYTES`（256MiB）。
- **TXT 偏移语义**：内存模式的 `start/end` 是解码后 UTF-8 文本的字节偏移；流式模式是原文件字节偏移。持久化 `TxtIndex` 时需同时保存 `streaming` 与文件路径，不可混用。
- **EPUB**：`EpubParser::open` 固定返回 `LocalError::Unsupported { format: "EPUB", ... }`，不读文件；后续实现替换占位即可，`LocalParser` 与 `LocalDocument` 接口不变。
- **实现验收（T15）**：S4 黄金样本 TXT 19/19 编码与解码 SHA-256 一致、69/69 分章一致；`xy-local` 15 项测试（黄金 2 + 接口/错误 6 + 流式/大文件 7）；Linux release 100MB UTF-8 流式索引 394.3ms / 1200 章（目标 ≤3000ms）；`aarch64-linux-android` check 通过。K40 真机耗时沿用 S4 基线，T15 不新增真机结论。

### 2.9 页面光栅与缓存（`xy-render`，T17）

```rust
pub const DEFAULT_PAGE_CACHE_BYTES: usize = 32 * 1024 * 1024; // XY-PLAN-025 Phase 5 已调整

pub enum RenderError { EmptyFont, InvalidDimensions { width: f32, height: f32 },
                       GlyphRun(String), InvalidFrame { expected: usize, actual: usize } }

pub struct RenderTheme { pub background: [u8; 3], pub ink: [u8; 3], pub divider: [u8; 3],
                         pub image_fill: [u8; 3], pub image_stroke: [u8; 3] }
impl RenderTheme { pub const fn paper() -> Self; pub const fn sepia() -> Self; pub const fn dark() -> Self; }
impl Default for RenderTheme { /* paper */ }

pub struct PageRenderer; // 单字体；内部复用 RenderContext / Resources / Pixmap
impl PageRenderer {
    pub fn new(font_data: &[u8]) -> Result<Self, RenderError>;
    pub fn font_bytes(&self) -> usize;
    pub fn render_scene(&mut self, scene: &PageScene, theme: &RenderTheme)
        -> Result<PageFrame, RenderError>;
}
pub fn render_single_page(font_data: &[u8], scene: &PageScene, theme: &RenderTheme)
    -> Result<PageFrame, RenderError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PageCacheKey { pub scene_hash: u64, pub theme_hash: u64, pub page: usize }
pub fn cache_key(scene: &PageScene, theme: &RenderTheme) -> PageCacheKey;
pub fn scene_fingerprint(scene: &PageScene) -> u64; // FNV-1a，覆盖视觉字段
pub fn theme_fingerprint(theme: &RenderTheme) -> u64;

pub struct PageCache;
impl PageCache {
    pub fn new(capacity_bytes: usize) -> Self; // Default = 32 MiB（Phase 5 已落地）
    pub fn get(&mut self, key: PageCacheKey) -> Option<&PageFrame>; // 命中即刷新 LRU
    pub fn insert(&mut self, key: PageCacheKey, frame: PageFrame) -> bool; // 超容量淘汰 LRU；单页过大不缓存
    pub fn get_or_render<F>(&mut self, key: PageCacheKey, render: F) -> Result<CachedFrame<'_>, RenderError>
        where F: FnOnce() -> Result<PageFrame, RenderError>;
    pub fn remove(&mut self, key: PageCacheKey) -> Option<PageFrame>;
    pub fn clear(&mut self);
    pub fn len(&self) -> usize; pub fn used_bytes(&self) -> usize; pub fn capacity_bytes(&self) -> usize;
}
pub enum CachedFrame<'a> { Cached(&'a PageFrame), Rendered(PageFrame) } // Deref<Target=PageFrame>

pub struct CpuReaderSurface; // 实现 xy_domain::ReaderSurface（见 §2.3）
impl CpuReaderSurface {
    pub fn new() -> Self; pub fn with_viewport(width_px: u32, height_px: u32, scale: f32) -> Self;
    pub fn dimensions(&self) -> (u32, u32); pub fn scale(&self) -> f32;
    pub fn last_frame(&self) -> Option<&PageFrame>; pub fn present_count(&self) -> u64;
}
```

- **光栅**：`vello_cpu 0.5`（`features=["text"]`）直接消费 `xy-text::PageScene`；`PageRenderer` 复用 `RenderContext`/`Resources`/像素缓冲，页面尺寸变化（四舍五入到 `u16`，要求 1..=65535）时重建缓冲。输出 RGBA8、背景整页重绘，重复渲染逐字节一致。
- **主题**：颜色在光栅阶段烘焙；默认 `paper()` 与 S3 / Phase 0 参考配色一致（背景 `#F5EFE3`、正文 `#2B2B2B`、分隔线 `#888888`、图片占位 `#C9D7E6` / `#8AA4C0`）；同时提供 `sepia()` 与 `dark()`。
- **内容限制**：当前单字体（与 `xy-text` 一致）；图片块只画占位框与描边，真实图片解码/裁剪留待后续任务；未实现 GPU 纹理句柄（Phase 3）。
- **页面缓存**：键 = 场景视觉指纹（含几何、字形 id/位置、字号、文本、图片 id、分隔线）+ 主题指纹 + 页码/DPR/字体/繁简；按字节容量 LRU 淘汰，默认 **32 MiB**；单页超过总容量时 `insert` 返回 `false`，`get_or_render` 返回 `CachedFrame::Rendered` 且不缓存。
- **Phase 5 内存窗口接口（2026-12-29，`XY-IMPL-071`）**：
  - `xy-reader-render`：`DEFAULT_STREAM_CACHE_BYTES = 16 MiB`；`SharedPageFrame { width: u32, height: u32, rgba: Arc<Vec<u8>> }` 提供 `from_page_frame`（直接转移缓冲不复制）与 `downsample_half`；`PagedBitmapCache` 提供 `set_window(key) -> generation`、`full(key)`、`thumbnail(key)`、`insert_full(key, generation, frame) -> bool`、`clear()`、`used_bytes()`/`len()`，窗口为当前原图 + 相邻两页 0.5× 缩略图、默认 ≤32 MiB、不落盘。
  - `xy-reader-text`：`GeometryMode { Paginated, Scroll }`、`GeometryCache`（`set_scope(scope, mode)`、`focus_chapter`、`insert`、`insert_neighbor`、`get`、`clear`，以及 `insert_neighbor_with_layout(chapter_index, snapshot, layout, signature)`、`has_layout`、`find_layout_by_signature`、`allows_prelayout`、`scope`）、`DEFAULT_GEOMETRY_CACHE_BYTES = 16 MiB`、`estimate_snapshot_bytes`；窗口 current±1、按模式裁剪互斥布局、当前章不因软上限淘汰、不落盘，条目可携带同次排版的 `ChapterLayout` 与输入签名。`TextChapterLayout` 新增 `sync_current_geometry(scope, mode, chapter_index, expected_title)`、`prelayout_geometry_chapter`（经 `ChapterLayoutPort::prelayout_chapter_with_images` 默认兼容方法调用：仅写入 current±1，锁外排版、写入前复核作用域/窗口/签名）、`layout_chapter_with_images` 同签名命中直接复用既有布局、`clear_geometry_cache()`、`clear_geometry_window()`、`reset_geometry()`、`geometry_summary()`：几何激活时 `last_render_snapshot()` 从窗口当前章读取，切书/切模式清窗，标题不匹配的过期快照不覆盖当前章；当前章与相邻章预排/复用均已接入桌面分页/滚动渲染桥。`LoadChapter::prelayout_neighbor(book, chapter, scope, chapter_index, spec)` 复用净化/繁简/图片锚点链路，仅预排已有正文缓存的网络相邻章或本地 TXT（不隐式联网）；`ReaderFeature::begin_neighbor_prelayout()` 返回去重键与 `ReaderPrelayoutTask`（下一章优先于上一章；后台失败静默）；桌面 `reader_page_prelayout.rs` 在 Ready 后提交任务并按书/章/规格去重，切缓存/离开阅读页清空去重键并重置几何。
  - `xy-reader-local`：`TxtIndexCache`（默认 `DEFAULT_TXT_INDEX_CACHE_ENTRIES = 4`，`open(path, rule) -> Arc<TxtBook>`、`clear()`）；键含路径/规则/文件长度/修改时间，仅内存；已接入 `LocalTxtFileSource`（`new` 默认创建，`with_txt_cache` 可注入），小文件/非 UTF-8 复用解码文本，UTF-8 流式大文件通过 `read_txt_book_range` 按章节区间 seek 读取（含 BOM 偏移校正），不再整文件解码。
  - 壳层：`CoverMemoryCache` 默认 ≤8 MiB（Pending/Loading 不计字节且不被淘汰），内存条目键含基键与后台探测得到的文件长度/mtime（`基键#cover:<len>:<mtime_ns>`，UI 线程不读盘/stat）；`ReaderPageRenderer::clear_reader_memory()` 在切章/切书/切模式/清缓存时释放内存；`RenderedPage.rgba` 为 `Arc<Vec<u8>>`，分页原图直接共享位图窗口（桌面不再经 `PageCache` 二次缓存），滚动视口复用可写 `scroll_buffer`（旧帧仍共享时 `Arc::make_mut` 换新）构成显示帧+可写缓冲双缓冲；`RenderedPage.placeholder` 标识 0.5× 缩略占位帧，桌面壳在占位展示后用单次 Slint 定时器调用 `ReaderPageRenderer::upgrade_page` 升级原图（重绘先取消旧定时器，回调校验路由/模式/章节/页码）。
- **T17 验证**：
  - `crates/xy-render/tests/render.rs` 10 项通过：Phase 0 布局指纹 `e7b294a6d938d4de5d72a540d7cd3b0fc125cc9412214ce0a005b3c4fa829d1c` 与 S3 参考一致；Phase 0 样本第 1/2 页渲染像素 SHA-256 与 S3 `vello_cpu` 参考逐字节一致（`7a4e29e8…f75c` / `163c51a4…7a86`）；主题/图片/分隔线、输入校验、`CpuReaderSurface` 生命周期、LRU 淘汰与 `get_or_render`、缓存键变化、尺寸切换复现。
  - Linux release 1080×2400 单页 30 次：P50 **3.74 ms**、P90 **3.79 ms**、max 4.04 ms（门槛 P90 ≤30ms；`cargo run --release -p xy-render --example bench`）。
  - `aarch64-linux-android` check 通过；无 Slint/`spikes/*` 依赖。

### 2.10 阅读/排版服务与进度（`xy-reader`，T18）

`crates/xy-reader` 是阅读编排层：把章节来源、`xy-text` 排版分页、`xy-render` 页面光栅与 `xy-storage` 进度持久化串成闭环。依赖 `xy-domain`/`xy-local`/`xy-storage`/`xy-text`/`xy-render`。

```rust
pub const PROGRESS_DEBOUNCE: Duration = Duration::from_millis(500);
pub const LOCAL_SOURCE_URL: &str = "local://local";

pub enum ReaderError {
    ChapterOutOfRange { idx: usize, count: usize }, PageOutOfRange { page: usize, count: usize },
    NoChapterOpen, EmptyBook, EmptyLayout,
    Io(std::io::Error), Local(LocalError), Layout(LayoutError), Render(RenderError), Storage(XyError),
}

pub trait ChapterSource {
    fn chapter_count(&self) -> usize;
    fn chapter_title(&self, chapter_idx: usize) -> Option<String>;
    fn chapter_text(&self, chapter_idx: usize) -> Result<String, ReaderError>;
}
pub struct LocalBookSource;  // open(path, &LocalOpenOptions); title/to_book/storage_chapters/register_in_storage
impl ChapterSource for LocalBookSource; // TXT 0 章时以「正文」单章兜底
pub struct MemoryBook { pub title: String, pub chapters: Vec<MemoryChapter> }
impl MemoryBook { pub fn long(title, chapter_count, chars_per_chapter) -> Self; }
pub fn chapter_doc_from_text(title: &str, text: &str) -> ChapterDoc;

pub trait ProgressStore {
    fn save_progress(&mut self, progress: &Progress) -> Result<(), XyError>;
    fn load_progress(&mut self, book_id: i64) -> Result<Option<Progress>, XyError>;
}
impl ProgressStore for Storage;          // 直接委托 Storage::save_progress/get_progress
pub struct MemoryProgressStore { /* 内存实现，记录 save_calls */ }
pub struct ProgressManager;              // 500ms trailing debounce，注入 Instant
impl ProgressManager {
    pub fn new(debounce: Duration) -> Self;
    pub fn record(&mut self, progress: Progress, now: Instant);
    pub fn take_due(&mut self, now: Instant) -> Option<Progress>;
    pub fn flush(&mut self) -> Option<Progress>;
}

pub struct ReaderConfig { pub book_id: i64, pub book_title: String, pub device_id: Option<String>,
    pub layout: LayoutOptions, pub theme: RenderTheme, pub cache_capacity_bytes: usize,
    pub progress_debounce: Duration }
pub struct ReadingService;
impl ReadingService {
    pub fn new(font_data: &[u8], source: Box<dyn ChapterSource>, config: ReaderConfig,
               store: Box<dyn ProgressStore>) -> Result<Self, ReaderError>;
    pub fn open_chapter(&mut self, chapter_idx: usize, char_offset: usize) -> Result<ChapterOpened, ReaderError>;
    pub fn open_resumed(&mut self) -> Result<ChapterOpened, ReaderError>;
    pub fn load_saved_progress(&mut self) -> Result<Option<Progress>, ReaderError>;
    pub fn render_page(&mut self, page: usize) -> Result<PageRendered, ReaderError>;
    pub fn stream_chapter(&mut self, chapter_idx: usize, char_offset: usize, max_pages: Option<usize>,
                          sink: &mut dyn FnMut(ReaderEvent)) -> Result<ChapterOpened, ReaderError>;
    pub fn go_to_page(&mut self, page: usize) -> Result<ReaderViewModel, ReaderError>;
    pub fn next_page(&mut self) -> Result<Option<ReaderViewModel>, ReaderError>;
    pub fn prev_page(&mut self) -> Result<Option<ReaderViewModel>, ReaderError>;
    pub fn view_model(&self) -> Option<ReaderViewModel>;
    pub fn tick_progress(&mut self) -> Result<Option<Progress>, ReaderError>;
    pub fn tick_progress_at(&mut self, now: Instant) -> Result<Option<Progress>, ReaderError>;
    pub fn flush_progress(&mut self) -> Result<Option<Progress>, ReaderError>;
    pub fn shutdown(self) -> Result<Option<Progress>, ReaderError>;
}

pub struct ChapterOpened { pub chapter_idx: usize, pub title: String, pub chapter_count: usize,
    pub page: usize, pub page_count: usize, pub char_count: usize,
    pub anchor: Anchor, pub block_anchor: xy_text::Anchor }
pub struct PageRendered { pub chapter_idx: usize, pub page: usize, pub page_count: usize,
    pub char_offset: usize, pub frame: PageFrame, pub cached: bool }
pub enum ReaderEvent { ChapterOpened(ChapterOpened), PageRendered(PageRendered) }

pub struct ReaderViewModel { // 纯数据、可序列化；另有 ReaderViewModel::fixture()/sample_view_model()
    pub book_id: i64, pub book_title: String, pub chapter_idx: usize, pub chapter_title: String,
    pub chapter_count: usize, pub page: usize, pub page_count: usize, pub anchor: Anchor,
    pub percent: f64, pub can_prev_page: bool, pub can_next_page: bool,
    pub can_prev_chapter: bool, pub can_next_chapter: bool,
    pub page_indicator: String, pub chapter_indicator: String,
}
```

- **章节打开/事件流**：`open_chapter` 切章前先立即 flush 上一章 pending 进度；`chapter_doc_from_text` 规范 `\r\n`/`\r`、逐行 trim、忽略空行，首个非空行与章节标题完全相同时剥离（标题由 UI 单独展示，使 `char_offset` 只统计规范化正文）。随后 `LayoutEngine::try_layout` 分页，`char_offset` 夹到 `[0, char_len]` 后经 `locate_char_offset` 定位起始页与块锚点。`stream_chapter` 先发 `ChapterOpened`，从恢复页起逐页调用 `render_page` 发 `PageRendered`；页图复用 40MiB `PageCache`（键含场景/主题/页码），命中返回 `cached=true`。
- **进度节流**：翻页/跳页/打开章节调用 `record_current_position`，按 **500ms trailing debounce** 覆盖合并（窗口内多次只保留最后一份并重置到期时间）；`tick_progress`/`tick_progress_at` 到期写库；切章（`open_chapter`）、`flush_progress`、`shutdown` 立即 flush；`Drop` 尽力 flush 兜底。`Progress.updated_at` 使用 Unix 毫秒，`device_id` 来自配置；跨端后写胜出由 `Storage::save_progress` 的条件更新保证（Phase 3 同步协议另实现）。`percent = (chapter_idx + char_offset / chapter_char_len) / chapter_count`，夹到 `[0,1]`。
- **本地书入库**：`LocalBookSource::register_in_storage` 以 `source_url="local://local"`、`book_url`/`local_path`=规范化路径、`local_format="txt"` upsert `books`，并用 `Storage::replace_chapters` 写入目录；TXT 无标题行（T15 返回 0 章）时生成 1 个「正文」兜底章，读写该单章全文。`url` 章节目录为 `local:{idx}`。
- **T18 验证**：
  - `crates/xy-reader/tests/reader.rs` 12 项通过：文档规范化/标题剥离；500ms 合并与即时 flush；章节→分页→光栅事件流（先 `ChapterOpened` 后 `PageRendered`、1080×2400 RGBA、二次渲染命中缓存）；ViewModel 翻页/切章边界与 JSON fixture；切章立即 flush + `shutdown` flush；SQLite 服务重启后 `open_resumed` 恢复同章同偏移；0 章 TXT 单章兜底；**20 万字长文（40 章×5000 字）连续切章**在 12MiB 页面缓存下缓存始终 ≤1 页且 `used_bytes ≤ capacity`（结构化验证无累积泄漏，未做真机 RSS 断言）；主题切换缓存键隔离；`Drop` 兜底 flush。
  - `crates/xy-cli/tests/reader_cli.rs` 1 项通过：**真实双进程**依次运行 `xy-cli read --chapter 1 --offset 33 ...` 与 `xy-cli read --resume ...`，第二次从同一 SQLite 恢复第 2 章偏移 33。
  - workspace 全量 **129** 测试通过（原 116 + `xy-reader` 12 + `xy-cli` 1）；`aarch64-linux-android` check（`-p xy-reader -p xy-cli`）通过；`cargo clippy --no-deps -D warnings` 对两 crate 通过（既有 `xy-net`/`xy-storage`/`xy-domain` 告警不在本轮修改范围）。
- **当前限制**：在线正文→章节源适配器尚未接入（`ChapterSource` trait 已留口，`xy-source::ContentCache` 后续可适配）；仅本地 TXT/内存来源；单字体与图片占位框沿用 T15/T17；无跨章预取；无真机 RSS/PSS 结论（环境无 adb，结构化缓存上限与状态替换已验证）。

### 2.11 Android 最小壳（`apps/android`，T19）

- **工程形态**：独立 `[workspace]`（不进入根 workspace、不参与根 `cargo test`）；crate `xingyue-android`（`crate-type=["cdylib","rlib"]`，`lib name = xingyue_android`）；`build.rs` 调 `slint_build::compile("ui/app.slint")`；包名 `com.xingyue.reader`，应用名「星阅」，`minSdk 26 / targetSdk 35`，`has_code=false`，`uses_cleartext_traffic=true`，`INTERNET` 权限，`android.app.NativeActivity` + `windowSoftInputMode="adjustResize"` + `config_changes=orientation|keyboardHidden|screenSize|screenLayout|smallestScreenSize|density`；release `opt-level="s"` / `strip=true`，debug 签名（`~/.android/debug.keystore`）。
- **依赖**：`slint = "=1.19.1"`（feature `backend-android-activity-06`）、`jni = "0.22.5"`（仅 Android）、`slint-build = "=1.19.1"`；核心 `xy-domain`/`xy-storage`/`xy-local`/`xy-reader`/`xy-source`/`xy-net`/`xy-js` 以 path 依赖；测试用 `tempfile`。
- **模块边界**：
  - `src/app_core.rs`：无 Slint/Android 依赖，可在 Linux 主机运行单测；包含 `ensure_sample_book`、`load_shelf`、`import_sources_json`、`perform_search`、主题读写、`NavState`、`ReaderSession`（封装 `ReadingService` + `LocalBookSource` + `open_resumed`）与 `FONT_DATA`（`include_bytes!("../../../assets/fonts/XingYueTestSans.otf")`）。
  - `src/lib.rs`：`UiContext`（UI 线程状态：`Storage`、`ReaderSession`、`NavState`、主题、搜索 `mpsc::Receiver`）、Slint 属性/回调绑定、Android IME JNI、`android_main`、`run_ui`。
  - `ui/app.slint`：5 页签（书架/阅读/搜索/书源/设置）；只接收 `BookItem`/`SearchItem`/`image`/字符串等纯数据 property，核心对象不进 Slint。
- **核心接口（app_core）**：
  - 示例书：`ensure_sample_book(&Storage, data_dir) -> Result<i64,String>` 首次写 `星阅示例书.txt`（`include_str!`，3 章，约 2.2k 字），每次启动复用 `LocalBookSource::register_in_storage` upsert；`load_shelf(&Storage) -> Vec<ShelfBook{id,title,subtitle,progress,local_path}>`。
  - 阅读：`ReaderSession::open(db_path, &Book, RenderTheme)` 打开独立 `Storage` 进度连接、`LocalBookSource`、`ReadingService`（`device_id="android"`、默认 `LayoutOptions`、`open_resumed`）；`render_current() -> Result<PageFrame,String>`；`next_page/prev_page` 在章末/章首返回 `false` 时自动切到下一章开头/上一章末页（`open_chapter(idx±1, 0|usize::MAX)`）；`next_chapter/prev_chapter`、`set_theme`、`tick_progress`、`flush_progress`、`shutdown`。`ReaderUi{frame,vm}` 经 `SharedPixelBuffer<Rgba8Pixel>` 拷贝转 `slint::Image::from_rgba8`（RGBA8 1080×2400）。
  - 搜索：`perform_search(&[BookSource], query) -> Result<SearchReport,String>` 校验空关键词/空源；后台线程内构造 `SourceEngine::permissive(Some(Arc::new(QuickJsEvaluator::new())))`，`SearchBatchOptions{max_concurrency:2}` 调 `search_batch(..., CancelToken::new())`；输出 `SearchReport{items:Vec<SearchItemView{title,subtitle,book_url}>, succeeded_sources, failed_sources, message}`。`UiContext::start_search` 禁止并发搜索（`search_busy`），UI 200ms `Timer` 轮询 `poll_search`；错误（含线程断连）转为状态文字。
  - 书源导入：`import_sources_json(&Storage, &str) -> Result<ImportReport,String>`；`ImportReport{added,updated,failed,enabled,total,message}`；空文本与非法 JSON 返回中文可读错误；示例 JSON 为 `example.invalid` 占位源，仅验证导入链路。
  - 设置：`THEME_SETTING_KEY="reader_theme"`；`load_theme`/`save_theme` 仅接受 `paper/sepia/dark`（未知值读取回退 paper、写入报错）；`theme_name(theme)` 反向映射；`settings_message` 输出版本、数据目录、DB、当前主题、书架/书源计数；`UiContext::set_theme` 写入 `app_settings`，若存在阅读会话则立即 `set_theme` + 重绘当前页并返回新 `PageFrame`。
- **返回手势（`NavState`）**：`tab: i32`（0 书架/1 阅读/2 搜索/3 书源/4 设置）、`overlay_open: bool`、`last_back_at: Option<Instant>`；`on_back(now) -> BackAction`：
  1. `overlay_open` → 置 false，`CloseOverlay`；
  2. `tab==1` → 距上次 ≤ `BACK_CONFIRM_WINDOW_MS=2500ms` 则 `GoShelf`（tab=0），否则记录 `now` 并 `InterceptAndHint`；
  3. `tab!=0` → tab=0，`GoShelf`；
  4. `tab==0` → `Exit`（不拦截，允许系统退出）。
  - UI 侧 `FocusScope` 拦截 `Key.Back`；`GoShelf`/`Exit` 前 flush/关闭阅读会话；`InterceptAndHint` 显示红色提示并由 2.5s 单次 Timer 自动隐藏。
- **生命周期与线程**：`android_main` 保存 `app.activity_as_ptr()` 到 `static AtomicUsize`（必须 `static`，不能 `const`），`internal_data_path` 作为数据目录；`slint::android::init_with_event_listener` 监听 `Pause`（flush 进度）与 `Destroy`（flush + 关闭会话）；`ui.run()` 返回后再 flush 兜底。IME：`InputMethodManager.showSoftInput` 对当前焦点 View（空则 DecorView）；`search-focus` 立即发起并 120ms/280ms 两次重试；`Palette.color-scheme = ColorScheme.light` 避免浅底白字。
- **T19 验证（Linux 开发机）**：
  - `apps/android` 主机 `cargo test --lib` **10 passed**：示例书注册与 `ReadingService` 阅读/页图/进度恢复；书架进度；书源示例导入/重复导入/非法输入；搜索空输入/空源前置校验；主题持久化与非法值；返回手势状态机（浮层/首次拦截/2.5s 内回书架/超时/其它页签/书架退出）；设置信息；页图转换（2×2 RGBA）；`UiContext` 主链路（打开→翻页→切主题→返回拦截→回书架保存）与导入/搜索前置。
  - `cargo clippy --all-targets --no-deps -- -D warnings` 通过；`cargo check --lib --target aarch64-linux-android` 通过；`cargo apk2 build --target aarch64-linux-android --lib --release` 产出 `dist/星阅T19-shell.apk`（21,484,004 字节 / 约 20.5 MiB，sha256 `def54f8884c954769a8a2bc80019c021940e8183498f40a7ab19747a9ab3a37b`，apksigner v2/v3 通过，arm64-v8a）。
  - 根 workspace 129 测试保持通过（T19 未改核心 crates）。
- **当前限制（1a 最小）**：仅本地 TXT/内置示例书可读，无 SAF 文件选择器；搜索仅显示结果，不落库/不打开在线书（在线 `ChapterSource` 适配器仍待后续）；单字体 `XingYueTestSans.otf`（约 11MB 全字库，未子集化）；未接入应用图标（三张候选在 `assets/icons/`）；排版/光栅与轻量 SQLite 读写仍在 UI 线程同步执行（示例书规模可接受），未引入渲染线程池/跨章预取；K40 真机未验证（环境无 adb），已提供单 APK + `PHASE1A-T19-DEVICE-CHECKLIST.md`。
- **T18 复查记录**：`XY-SPEC-001 §2` 的「本地书 `source_url` 存 `local://<id>`」与 T18 实现/本契约 §2.10 的固定 `local://local` 文案不一致；本地书以 `(source_url="local://local", book_url=规范化路径)` 唯一，功能与测试无影响，待下一次 `XY-SPEC-001` 修订统一为 `local://local` 口径（本轮不改核心 crate 以免影响已验证产物）。

### 2.12 新基线端口与用例契约（应用层载体 `crates/xy-reader-app`，VS-01～VS-21 已落地）

> 说明：`§2.1–§2.11` 记录 Phase 1a（`xy-*` + 旧 `apps/android`）的已冻结契约，保留备查；本小节同步新基线端口与用例清单，不跨层暴露 SQL/路径/HTTP 类型。**M5-2 应用层载体注记（2026-12-26，`XY-IMPL-038`）**：原 `xy-reader-core` 剩余用例、`xy-reader-feature`、`xy-reader-host` 已合并为 `crates/xy-reader-app`（简称“应用层/Core 用例载体”），其默认正常依赖只允许 `xy-reader-model`（模型/端口/错误）；`xy-reader-data`/`xy-reader-platform` 继续实现端口并改为依赖 `xy-reader-model`；具体存储/平台/新引擎实现由壳层组合根 `apps/reader-slice/src/composition/` 经 `ReaderAppParts` 注入应用层。本小节历史行中的 `xy-reader-core`/`xy-reader-feature`/`xy-reader-host` 名称按该映射理解，旧三 crate 已归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312`；端口/用例语义与 UI 契约不变。

> **M5-3 存储/平台与执行器载体注记（2026-12-26，`XY-IMPL-039`，`618605f`）**：原 `xy-reader-data` 与 `xy-reader-platform` 的 DB/备份/blob/诊断实现已合并为 **`crates/xy-reader-store`**（默认只依赖 `xy-reader-model`；`compat-ports` 可选 feature 过渡承接 `TextChapterLayout`/`LayoutOptions`/`LocalTxtParser`/`LocalTxtFileSource`，M5-4 迁出至 `xy-reader-text/local` 后删除）；`SqliteReaderStore`/`FileBlobStore`/`FileBackupArchive`/`DiagnosticService` 等实现与导出迁至 store，schema 仍 v11、迁移 `0001`～`0011` 字节不变、无 `0012+`。`xy-reader-platform` 只保留 `clock/local_date/system_theme`、`lifecycle.rs`（`Lifecycle` 驱动 `xy-reader-model::AppScope` 启停/取消）与 `browser/` 降级占位（不引入 WebView、不实现 L2），删除 `source_bridge/` 与旧 `xy-*` 依赖。`DictionaryRuleExecutor` 端口上移 `xy-reader-model`；真实词典执行器改为 `xy-reader-rule::RealDictionaryExecutor`（`HttpFetcher`+可选 `JsPool` 注入），真实订阅解析/抓取改为 `xy-reader-net::feed::RealFeedFetch`（`NetHttpFetcher::fetch_net` + RSS 2.0/Atom 1.0/RDF/OPML 解析）；`LegacySourceDiscovery`/`LegacyChapterSource` 仅留存 `xy-reader-app/test-support` 的回退对照 `legacy_bridge`，生产壳层组合根只装配 Native，M5-5 删除旧实现。本小节历史行中的 `xy-reader-data`/`source_bridge`/旧 `xy-*` 执行器名称按该映射理解；端口语义、`ReadingError`/`SourceFailure`/`DataError` 契约与 UI 契约不变。

**Core 端口（`Send + Sync`，由 Data/Platform 适配实现）**

| 端口 | 归属域 | 能力边界 |
|---|---|---|
| `BookSourceRepository` / `BookSourceImportPort` | Source | 书源 CRUD/启停/分组；`set_manual_order`/`set_source_pinned` 单事务置顶排序（`SOURCE_PIN_BASE=-1_000_000_000_000`，只改 `manual_order` 不改 `updated_at`）；Legado JSON 导入预检与幂等导入 |
| `RuleRepository` | Source | 三类规则（替换/TXT 目录/词典）读取、保存、启停、排序、删除 |
| `BookRepository` | Library | 书架查询、加书架、删书、置顶、整书原子替换（书+目录+进度+书签+本地映射）；`set_book_pinned`（同事务取 max，取消写 0 不改 `updated_at`）、`set_books_manual_order`（单事务重排 `BOOK_PIN_BASE-1-index`）、`delete_books`（单事务级联批量删除） |
| `BookGroupRepository` | Library | 书架分组：虚拟「全部/默认」汇总 `list_group_summaries`、自定义分组 CRUD/重排/删除、批量移动与默认归属查询；分组名 ≤12 字、拒绝空名/保留名/重名（VS-17 落地） |
| `ChapterRepository` | Library | 目录查询与整体替换 |
| `BookmarkRepository` | Library/Reader | 书签切换、列表、按锚点查找、删除 |
| `LocalBookFileRepository` | Library | 本地文件映射保存/查询 |
| `LocalTxtParserPort` | Library/Platform | TXT 读取、编码识别、按规则分章与全文兜底 |
| `ReadingProgressRepository` | Reader | 进度读取、覆盖保存、清空/重定位 |
| `ChapterContentPort` | Reader | 章节正文读取（缓存命中 → 来源/本地适配） |
| `ChapterLayoutPort` | Reader/Platform | 章节分页排版 |
| `ChapterTextFilterPort` | Reader/Data | 替换净化过滤（不写回原始缓存） |
| `ContentCacheRepository` | Cache | 正文/文章/图片/音视频等缓存元数据写入、命中、按 key 清理与旧 `clear_chapter_cache` 兼容入口；不得触碰用户表 |
| `CacheRepository` | Cache | `overview()` 聚合 `content_cache_entries` 总条目/总字节/固定 6 行 `by_kind`/最近访问（未知 kind 归 `Other`，不读盘）；`clear(Option<CacheKind>)`：`None` 全量、`Some(Other)` 返回 `InvalidInput`；逐条先删 Blob 再删行，失败即停并保留该行，返回 `ReadingError::Storage` 带阶段与 key；不触碰 `cache_entries` 与用户表（VS-18 落地） |
| `ReaderSettingsRepository` | Reader | 阅读设置读写 |
| `BookDiscoveryPort` | Search/Explore | 搜索、详情、URL 解析与加书架（实际找书端口）；四个方法统一接收 `&SourceRequestContext`（`SourceCancel` + `timeout_ms`，0 用适配器默认 30s）；`search_books` 返回 `SearchBooksResult { items, failures }`（全部源失败仍返回 `Ok` 且 `items` 为空，Feature 映射错误；仓储/输入错误才返回 `Err`）；`source_key` 统一为 `BookSource.source_url`，固定 `page=1`；`load_book_detail` 消费适配器自持的不透明 `detail_key`（JSON 数组 `[source_id, book_url]`）；`fetch_chapters(source_key, book_url, toc_url, ctx)` 按来源取目录并保留章节 options（`url,{json}`）；`resolve_book_url` 优先匹配 `book_url_pattern`，非法正则记 `Rule`/`stage=resolve`/`field=bookUrlPattern` 并跳过该源 |
| `ExploreRepository` | Explore | 发现入口（仅 `is_enabled && is_explore_enabled`）、分类与分页书单；`load_categories/force_refresh`、`load_books` 校验源与分类，未知返回 `InvalidInput`，未配置发现入口/未接入适配器返回 `ContentUnavailable`；缓存失败保留旧条目（VS-16） |
| `SubscriptionRepository` / `FeedFetchPort` / `ArticleContentPort` | Subscription | 订阅源/条目/已读/进度；抓取解析；正文/媒体加载 |
| `ReadingSessionRepository` | Statistics | 会话写入、统计汇总重建、首页读模型；VS-20 新增 `load_daily_totals(device_id, stat_date) -> DailyReadingTotals { stat_date, read_ms, read_words, book_count }`（无记录全 0，`book_count=COUNT(DISTINCT book_key)`）与 `list_existing_book_totals(device_id, limit)`（先过滤已删/不存在书再截断） |
| `SettingsRepository` | Settings | 非敏感设置读写（`app_settings`）；VS-19 落地 `load_appearance()/save_appearance(&AppearanceSettings)`，写 `"appearance.settings"`（与 `"reader.settings"` 隔离；缺省返回默认、损坏/非法返回错误不覆盖；`updated_at` 由 Data 注入 `Clock` 写入）；VS-20 扩展 `load_reading_goal()/save_reading_goal(Option<&ReadingGoal>)`（`"reading.goal"`，两项 `None` 清除写 `"null"`，范围校验在 Core）与 `load_stats_local_date_offset_min()/save_stats_local_date_offset_min(i32)`（`"stats.local_date_offset_min"`；缺失、损坏或越界 `-720..=840` 返回 `None` 按缺失触发重算，存储错误返回 `Err`）；不另造 `AppearanceSettingsRepository`/`ReadingGoalRepository` |
| `LocalDateProvider` | Shared/Platform | VS-20 新增：`local_date(at_ms) -> "YYYY-MM-DD"` 与 `current_offset_minutes() -> i32`；Platform `DefaultLocalDateProvider` 用 `chrono::Local` 实现（运行中不监听时区/午夜事件），测试用 `FixedOffsetLocalDateProvider { offset_minutes }`；由 Host/Store 注入，用于日汇总重建、今日查询与偏移标记比较；不在 SQL 使用 `unixepoch`/`localtime` 归日 |
| `DictionaryRepository` | Dictionary | VS-21 新增：`lookup(query) -> Result<DictionaryLookupResult, ReadingError>`；Data `DefaultDictionaryRepository` 读取 `RuleKind::Dict` 且 `is_enabled` 的规则，按 `sort_order ASC, name ASC`（Rust 字符串字节序）执行，禁用跳过、首条命中短路；无启用规则返回 `attempted_rules=0` 正常结果；全部执行且无命中时 `attempted_rules=启用数` 正常返回；无命中且有失败收集为 `ReadingError::RuleFailed { failures: Vec<DictionaryRuleFailure> }`；内部窄端口 `DictionaryRuleExecutor` 当前实现 `FixtureDictionaryExecutor`（仅 `url_rule == "fixture://dict"` 的「星阅」「剑」「剑意」，其他词 `Ok(None)`，其他规则 `Err("词典规则执行器尚未接入网络/规则引擎")`，不联网/不伪造释义） |
| `SystemThemeSource` | Settings/Platform | `current_theme() -> SystemTheme { Light, Dark, Unknown }`；`Unknown` 按浅色不猜测；`DesktopSystemThemeSource` Windows 读取 `AppsUseLightTheme` 注册表值，非 Windows/读取失败返回 `Unknown`（VS-19 落地） |
| `BackupPort` | Backup | 备份导出、最新备份读取、恢复 |
| `DiagnosticsPort` | Diagnostics | 只读计数快照与诊断报告写入 |
| `Clock` | Shared | 注入毫秒时间源 |

**Core 用例（按域）**

| 域 | 用例 |
|---|---|
| Library | `AddBookToShelf`、`DeleteShelfBook`、`LoadBookshelf`、`ListBookGroups`、`LoadBookGroupBooks`、`SetBookPinned`、`UpdateCatalog`、`FindBookSourceCandidates`、`SwitchBookSource`、`ImportLocalTxtBook`、`ToggleBookmark`、`ListBookmarks`、`FindBookmarkAt`、`RemoveBookmark`；`ListBookGroupSummaries`、`CreateBookGroup`、`RenameBookGroup`、`ReorderBookGroups`、`DeleteBookGroup`、`MoveBooksToGroup`、`BatchDeleteBooks`、`ReorderShelfBooks`、`LoadShelfBookInfo`（VS-17） |
| Reader | `ResumeReading`、`LoadChapter`、`SaveReadingProgress`、`LoadReaderSettings`、`SaveReaderSettings`、`RecordReadingSession`、`LoadReadingHome`、`ClearChapterCache`（兼容入口，委托 `CacheRepository::clear(Some(Chapter))`）、`CreateBackup`、`LatestBackup`、`RestoreBackup`、`ExportDiagnosticReport` |
| Dictionary | `LookupDictionary`（VS-21；先 `DictionaryQuery::parse` 仅 trim 并拒绝空串返回 `InvalidInput("请选择要查询的文字")`，再委托 `DictionaryRepository::lookup`；模型 `DictionaryQuery`/`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult` 与 `ReadingError::RuleFailed`；Feature `DictionaryFeature::{lookup,retry,clear}`、`DictionaryState { query, result, error, status }`、`DictionaryStatus { Idle, Loading, Ready }`） |
| Cache | `LoadCacheOverview`、`ClearCache`（VS-18；模型 `CacheKind`/`CacheKindSummary`/`CacheOverview`/`CacheClearResult`） |
| Settings | `LoadAppearanceSettings`、`SaveAppearanceSettings`（VS-19；模型 `AppearanceSettings`/`ThemeMode`/`FontScale`/`ShelfDensity` 与 `resolve_dark_mode`）；`LoadReadingGoal`、`SaveReadingGoal`（VS-20；模型 `ReadingGoal`/`GoalProgress`，`ReadingGoal::progress(&DailyReadingTotals)` 按已设项 floor+clamp 0..=100） |
| Search / Explore | `SearchBooks`、`LoadBookDetail`、`LoadBookDetailForBook`、`AddBookByUrl`；`LoadExploreEntries`、`LoadExploreCategories`、`LoadExploreBooks`、`SetExploreSourcePinned`、`UpdateExploreSource`（VS-16） |
| Source | `ImportBookSources`、`ListBookSources`、`UpdateBookSource`、`ListRules`、`SaveRule`、`SetRuleEnabled`、`DeleteRule` |
| Subscription | `AddSubscriptionSource`、`ListSubscriptionSources`、`ListSubscriptionArticles`、`RefreshSubscription`、`LoadSubscriptionArticle`、`SaveArticleProgress` |

**分层与调用约束**

- 应用层 `xy-reader-app` 承载原 Core 用例/模型 re-export、Feature 状态机与 Host 应用门面/路由（默认只依赖 `xy-reader-model`，不依赖 SQLite/Slint/文件系统具体实现）；Data 实现仓储并依赖 Platform 的 Store/文件适配；具体存储/平台/新引擎实现由壳层组合根 `apps/reader-slice/src/composition/` 经 `ReaderAppParts` 注入应用层（应用层只接收端口与 Clock 等注入）；
- Data 内部窄端口 `CacheStore` 新增 `list_all_cache_entries` 供 `DefaultCacheRepository` 聚合概览/全量清理（Platform `SqliteReaderStore` 实现，无迁移）；清理先删 Blob 再删行，失败即停并保留当前行（VS-18）；
- Data 内部窄端口 `ReaderSettingsStore` 同时供 `DefaultReaderSettingsRepository`（`"reader.settings"`）与 `DefaultSettingsRepository`（`"appearance.settings"`、`"reading.goal"`、`"stats.local_date_offset_min"`）使用；外观/目标模型 JSON 校验在 Core，Core 使用纯可移植 `serde_json = "1"`；`app_settings` 整表随备份恢复，恢复后 Host 重载外观与目标并重算校验（VS-19/VS-20）；
- VS-20 起 `SqliteReaderStore` 构造持有 `Arc<dyn LocalDateProvider>`，`insert_session`、`rebuild_device_summaries_tx`、`rebuild_all_summaries_tx` 与 `backup_store::restore_snapshot` 共用该 provider 在 Rust 按 `start_at` 本地日期聚合；`ReadingHomeView` 增 `today/goal/goal_progress` 与 `HOME_RECENT_LIMIT=3`；`BookSearchResult.source_key` 带 `#[serde(default)]` 供推荐源稳定筛选；`HomeSourceOption { source_key, source_name }` 为 Feature 只读模型（VS-20）；
- 引擎切片错误与失败契约（`XY-PLAN-014` E1、冲4，2026-12-25；`XY-ARCH-010 v1.1 §5.1/§5.2`）：
  - `SourceErrorKind` 由 8 类扩为 10 类：`Network, Timeout, Parse, Rule, Script, Cancelled, Unsupported, Platform, Challenge, RateLimited`（后两类 1.0 新增，旧 8 类语义不变）；
  - `SourceFailure` 增 `user_message: String`：由 `SourceErrorKind::user_message()` 生成，是 UI 展示文案唯一来源；`message`/`response_snippet`/`rule`/`request` 只作诊断，不得直接展示；
  - `ChallengeKind = HttpStatus(403 | 429 | 503) | HtmlMarker | TlsHandshakeReset`；`Challenge`（403/429/503、HTML 挑战标记、TLS 握手重置）**不自动重试**、不计源健康失败；`RateLimited` 可退避重试并计源健康；传输层连接重置归 `Network`（可重试）；
  - `RetryDecision` 只区分 `retryable`（`Challenge` 恒不可重试，`RateLimited`/`Network`/`Timeout` 可重试且受退避上限约束）；
  - 所有对 `SourceErrorKind`/`ChallengeKind` 的 `match` 必须穷尽（禁止 `_ =>` 兜底）；UI 不新增硬编码源错误文案，统一引用 `user_message`。
- 真实源接入准备（XY-PLAN-008 P1/P2，2026-12-25）：Core 新增 `SourceCancel`（`new/cancel/is_cancelled/on_cancel/child`，父取消向子传播、子不反传）、`SourceRequestContext { cancel, timeout_ms }`、`SourceErrorKind { Network, Timeout, Parse, Rule, Script, Cancelled, Unsupported, Platform }`、`SourceFailure { kind, stage, field, rule, source_key, source_name, request, message, retryable, timed_out, response_snippet }`（snippet 按字符截断 ≤2048）、`SearchBooksResult` 与 `ReadingError::SourceFailed { failure }`；Data 新增 `DataError::SourceFailure(SourceFailure)` 并保留 `Source(String)`，`into_reading_error`/`ChapterContentService` 保留 `SourceFailed`（`Storage` 仍映射 `Storage`，`Source(String)`/`Blob(String)` 仍为 `ContentUnavailable`）；Platform `source_bridge/` 以 `LegacySourceDiscovery` 实现 `BookDiscoveryPort`、以 `LegacyChapterSource` 实现 `ChapterSourceAdapter`（P2 首期无 JS；P2b 起生产路径注入 `QuickJsEvaluator`，3s/64MB、每任务隔离 Runtime，`@js:` 搜索 URL/字段/正文可执行，JS 异常统一映射 `Script`，取消可中断规则钩子内脚本；`fixture://` 与非文本书源不接管；`DataError::SourceFailure` 失败不写缓存；`stage` 新增 `resolve`）；依赖收紧：`apps/reader-slice` 不再直接依赖 `xy-reader-data`，改用 `xy-reader-host::{ChapterSourceAdapter, DataError}` 重导出；Host 双轨路由与 UI 部分失败提示留 P3；
- VS-21 词典查词：Data 内部窄端口 `DictionaryRuleExecutor::execute(&DictRule, &str) -> Result<Option<DictionaryMatch>, String>` 由 `DefaultDictionaryRepository` 注入（Host 用 `FixtureDictionaryExecutor`），不触碰规则仓储 CRUD；`DictionaryFeature` 将 `RuleFailed` 格式化为「没有规则命中，且至少一条启用规则执行失败。\n· {rule_name}：{message}」，不暴露内部调试结构；复用 `dict_rules`、无新表/迁移；查词不改阅读进度/书签/缓存（Host `t_vs21_dictionary` 2 项与 Data 9 项、Core 4 项、Feature 4 项锁定）；
- Feature 之间禁止横向依赖；UI 只调用 `xy-reader-app` 暴露的状态与命令（`ReaderSliceHost`/Feature 门面），不直接访问 Repository、SQLite 或网络；
- 一个业务命令对应一个原子操作：换源/本地导入/加书架等“书+目录+进度+书签+映射”组合写入须在同一事务完成；
- 新增端口或用例时须同步本表、`XY-ARCH-005` §4.2、`XY-SPEC-007` §6，并在 `XY-IMPL-*` 记录测试证据。

### 2.13 新基线 UI 契约（`xy-reader-app` ↔ 平台 UI 壳；原 `xy-reader-feature`/`xy-reader-host`）

> 本节规定新基线共享层与平台 UI 壳之间的 **UI 无关契约**，不是 Slint/Compose/SwiftUI 控件接口。`XY-ARCH-008 v1.0` 是架构依据；`XY-ARCH-007 v1.2` 是目录依据；`XY-DESIGN-003 v0.4` / `XY-DESIGN-005 v1.0` 是页面与自适应设计依据。**M5-2 名称映射（2026-12-26，`XY-IMPL-038`）**：`xy-reader-feature`/`xy-reader-host` 已合并入 `xy-reader-app`（应用层公开快照/命令/错误），下文契约归属中的 Feature/Host 称呼均对应 `xy-reader-app` 内相应模块；不改变 UI 契约语义、页面、路由与交互。已有 Feature 状态/命令以现有实现为准；本节中 `RouteDescriptor` 为按需落地的规划契约，切片需要跨页面导航时再引入。

#### 2.13.1 共享层允许暴露

| 契约 | 归属 | 规则 |
|---|---|---|
| 页面业务快照 `XxxState` / 读模型 | `xy-reader-app`（原 `xy-reader-feature`） | 只读；包含业务数据、状态枚举、业务错误信息；不得含 Slint/窗口/控件/颜色/尺寸类型 |
| 命令/查询方法 | `xy-reader-app`（原 `xy-reader-feature` / `xy-reader-host`） | 返回 `Result`、业务结果或快照；UI 只通过 `ReaderSliceHost`/Feature 门面调用，禁止访问裸 store/Repository |
| 结构化业务错误 | `xy-reader-app`（原 `xy-reader-feature` / `xy-reader-core` 错误类型） | 共享层只给错误事实；Toast/Snackbar/弹窗文案由平台 Binder 映射 |
| 语义路由描述 `RouteDescriptor` | 共享应用层 `xy-reader-app`（按需） | 只表达“去哪个业务目标”，不含路由栈、页面实例、窗口或控件类型；由平台 Shell 消费 |

#### 2.13.2 规划接口：`RouteDescriptor`

```rust
/// 跨 Feature 的语义导航目标；平台 Shell 负责把它解析成平台 Route 并维护返回栈。
/// 未使用路由描述符的页面仍由平台 Shell 直接驱动路由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteTarget {
    Shelf,
    Discover,
    Search { origin: RouteOrigin },
    BookDetail { detail_key: String, origin: RouteOrigin },
    Reader { book_id: String, anchor: Option<ReadingAnchor> },
    SubscriptionArticles { source_id: String },
    SubscriptionReader { article_id: String },
    Bookmarks,
    Rules { kind: RuleKind },
    RuleEditor { kind: RuleKind, rule_id: Option<String> },
    BookSwitch { book_id: String },
    Maintenance,
    Sources,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteOrigin {
    Shelf,
    Discover,
    Search,
    Subscription,
    Home,
    Mine,
}
```

约束：

- `RouteTarget` 只作为 Feature/Host 的返回值或事件描述；**平台 `Route` 枚举、返回栈、浮层栈仍归 App Shell**，不在共享层定义；
- `Rules { kind }` 映射 `XY-DESIGN-003` 的 S11/S12/S13/S18；`RuleEditor` 映射 S22；平台可拆成独立页面或按 kind 切换，但返回目标必须遵循 `XY-DESIGN-003 §2.4`；
- 未落地页面（如 P2 发现，VS-16）可以出现在规划枚举中，但平台不得暴露无实现死入口；
- `RouteTarget` 不含页面标题、文案、图标、像素尺寸、动画或平台栈 ID；
- 如果后续需要名称/参数调整，必须同步本节、`XY-ARCH-008`、`XY-DESIGN-003` 对应页面映射，并记录变更；未引入前不要求现有代码改签名。

#### 2.13.3 平台壳专属（禁止进入共享层）

- `LayoutClass` / `WindowSizeClass`：Compact / Medium / Expanded / Large / Extra-large，由平台 Shell 按窗口宽度计算；
- Slint `ComponentHandle`、属性/callback、`.slint` 组件、Compose/SwiftUI/Window/Widget 类型；
- 主题 token、颜色、字体渲染、布局容器、动画、焦点、滚动、剪贴板/文件选择器等平台服务；
- `Overlay` / `Snackbar` / `Dialog` / `Toast` / 关闭浮层 / 滚动定位等平台表现层 Effect；
- 平台 `Route`、路由栈、Deep Link 解析结果、窗口生命周期对象。

平台 Binder 可以把共享快照映射为 `PageUiState` / Slint Model，但该模型归平台 UI，**不得反向放回 Core/Feature**。

#### 2.13.4 状态与调用流

```text
平台 UI 事件（Slint callback / 平台控件事件）
  → 平台 Binder / StateHolder
  → Host / Feature 命令或查询
  → 新的业务快照 / Result / 可选 RouteDescriptor
  → 平台 Binder 映射 PageUiState / Slint Model
  → 平台 View 渲染；一次性 Effect 由平台 Shell 执行
```

- 页面不得复制“加载中/空/失败/业务列表”等业务状态机；业务状态只存在共享 Feature；
- 简单页面可按 `XY-ARCH-004 §9.2` 走轻量档，但仍不得直接访问数据库/网络/文件；
- 耗时操作（抓取、解析、导入、备份、排版等）不得阻塞 UI 事件循环；完成后再切回 UI 线程更新模型或执行平台 Effect；
- 共享层不得返回“弹 Toast / 开 Snackbar / 关闭 Dialog”等平台 UI 指令；只能返回业务结果、业务错误、快照或语义路由。

**平台 Route 与窗口状态补充（VS-16/VS-17）**：`Route::BookGroups`（code 15，`page_id=S10`，归属 `Shelf` 目的地）由平台 Shell 管理，返回栈 `[Shelf, BookGroups]`；`SavedNavigation`/`window-state.conf` 增 `shelf_group_code`，`restore.rs` 支持路由 15 恢复及书架分组筛选恢复（缺失保持「全部」，失效回退「全部」并提示）。书架换源由 Host 提供 `shelf_book_switch_candidates(book_id)` / `shelf_book_switch_to(book_id, detail_key, now_ms)` 组合既有 `FindBookSourceCandidates` + `SwitchBookSource`，不改换源算法，不新增共享层平台类型。

**平台浮层与页面模型补充（VS-21）**：词典查词不新增 `Route`/页面 ID/global，归平台 `Overlay::ReaderDictionary`，`dismiss_priority=7`（在 `ReaderSettings`=6 与 `ReaderMoreMenu`=8 之间）；`ReaderUi` 由 43 属性/33 回调扩为 **62 属性/40 回调**（新增 `reader-cells` 字符模型、选区 `active/start/end/text/rect-x/y/w/h`、`reader-dictionary-open`、查询词/状态 `idle|loading|hit|nomatch|no-rules|failed`/标题/释义/规则名/来源/错误/已尝试文案与 `reader-long-press(length,length)`、`reader-select-extend(length,length)`、`reader-clear-selection`、`reader-copy-done`、`reader-lookup-selection`、`reader-dictionary-close`、`reader-dictionary-retry`）；`ReaderTextLayout`（Rust 纯布局）负责字符命中/选区包围盒/文本切片，`ReaderText.slint` 只负责手势/高亮/操作条（复制写系统剪贴板），`ReaderDictionarySheet.slint` 负责六态展示；`copy-done` 提示「已复制选中文字」；词典关闭后保留选区与操作条，再次 Esc/点击选区外取消选区；离开阅读页清空选区与词典状态。

**订阅完整流程平台 Route 与投影补充（VS-22 / XY-PLAN-016 Phase 4）**：新增平台 `Route::SubscriptionResource`（code 16，页面 ID `S7a`，资源详情）与 `Route::SubscriptionStage`（code 17，页面 ID `S7b`，内容舞台），两者均归属顶部 `Subscriptions` 目的地且不进入共享层。资源列表（路由 5 宽屏右栏/路由 6 窄屏独立页）选中资源后 `push` 资源详情；资源详情主按钮 `push` 内容舞台；舞台返回回资源详情，详情返回回资源列表并保留源筛选/分类/视图/limit；全流程状态仅由平台 App Shell 返回栈维护，`window-state.conf` 复用 `sub_source_id`/`sub_article_id` 支持恢复（源/资源失效回订阅源列表）。`SubscriptionUi` 继续作为平台唯一订阅页面模型 global：`SubscriptionSourceItem` 扩为含真实状态徽标/选中态，`SubscriptionResourceItem` 投影 `id/title/summary/category/kind_label/kind_key/cover_index/cover_text/meta/time_text/is_read`，`SubscriptionCategoryItem` 由当前源已加载文章真实 `group_name` 去重生成且始终含「全部」；新增 `sub-resources`、`sub-categories`、`sub-source-filter`/计数、`sub-resources-status/message`、`sub-grid-view`、`sub-has-more`、详情字段（`sub-detail-title/category/kind/meta/summary/action-label/cover-index/cover-text`）与舞台字段（复用 `sub-reader-*` 并增 `sub-stage-kind/kind-label/progress/progress-label/meta`）；回调新增 `select_sub_source_filter`、`select_sub_category`、`toggle_sub_view`、`load_more_sub_resources`、`open_subscription_resource`、`close_subscription_resource`、`open_subscription_stage`、`close_subscription_stage`、`retry_subscription_resources`、`sub_more_hint`（共 10 个）。数据仍全部来自现有 `SubscriptionFeature`/`SubscriptionArticle` 模型字段，不新增 Core/Data/Feature 接口或 schema；跨源未读总数取不到时仅展示已加载当前源真实未读数或「—」，不伪造计数。

**书源管理平台投影补充（VS-23 / XY-PLAN-016 Phase 5）**：不新增平台 `Route`/页面 ID/global，仍为 `Route::Source`（code 4，`S5 + S6`），页面装配由 `ui/routes/SourceRoute.slint` 承担，组件拆至 `ui/components/SourcePanels.slint`（`SourceItem` 定义迁至该文件，并在 `app.slint` 继续导出）。`SearchUi` 新增 10 个书源投影属性：`source-query`、`source-filter`（0 全部/1 已启用/2 已停用）、`source-all-count`、`source-enabled-count`、`source-disabled-count`、`source-selected`（`SourceItem`）、`source-message`（toast 文案）、`source-import-open`，连同既有 `source-summary`/`source-error`/`show-source-editor`/`edit-*`；`SourceItem` 字段为 `index/title/subtitle/state/enabled/group/url/comment/search-tone/detail-tone/toc-tone/content-tone/explore-tone`。新增回调 9 个：`set-source-query(string)`、`set-source-filter(int)`、`toggle-source-enabled(int)`、`open-source-import()`、`close-source-import()`、`recheck-source()`、`reset-source-form()`、`source-more-hint()`、`dismiss-source-message()`；旧 `toggle-edit-enabled` 回调保留但不被新页面使用。`SourcePage` 以 `layout-class >= 2`（Expanded 及以上 ≥840）走双栏，`< 2`（Medium/Compact）走单列列表 + 详情模态；五项规则校验 `*-tone`（0 中性 `—`/1 通过 ✓/2 部分）仅按已保存配置推导、不发起网络请求：停用或对应规则为空 → 0；搜索=`search_url` 或 `rule_search_json` 非空；详情=`rule_book_info_json` 非空；目录=`rule_toc_json` 非空；正文=`rule_content_json` 非空；发现关闭 → 0、开启且 `explore_url` 或 `rule_explore_json` 非空 → 1、开启但缺入口 → 2。左栏搜索/状态筛选为平台本地过滤；行内启停经 `SourceNavAction::ToggleEnabled(usize)` 调用既有 `update_source`，成功后按当前保存字段重算校验；导入沿用 `import_json`（Legado 单对象/数组/`bookSources`），失败文案直接取 `ReadingError::InvalidInput(detail)` 内容，其余加「导入失败：」前缀；`SourcesFeature::clear_error()` 供关闭导入弹窗/重新打开导入/切换书源/重新校验时清除陈旧错误。无 Core/Data/Feature 新接口与 schema 变更；演示书源仅在 `XINGYUE_SLICE_SEED_SOURCES_DEMO=1` 且库无书源时由 `composition/bootstrap.rs` 注入，生产默认不注入。

**书源管理 VS-03 GAP-005/006/007 修复后口径补充（2026-12-27，XY-IMPL-059）**：书源保存/再导入/行内启停写后按稳定 `source_id` 重定位编辑项并重算校验（新增 `source_selection.rs` 70 行，`source_index_by_id`/`source_id_at`；Binder 从 `source.rs` 拆出既有展示投影到 `source_projection.rs` 128 行，`source.rs` 677 行）；toast 使用写前捕获的 `edit.name.trim()` 名称，失败保持输入与索引不重选。错误文案以本条为准：Store 将 `SQLITE_CONSTRAINT_UNIQUE` 映射为「书源地址已存在，请更换后重试」、更新 0 行映射为「书源不存在或已被删除，请刷新后重试」；导入适配器非法 JSON 固定「JSON 解析失败，请检查书源 JSON 格式」且原始 serde 错误仅写 stderr；Feature 按加载/保存/导入返回动作级安全中文（`InvalidInput(detail)` 保留 detail，其余不暴露技术细节），Binder 统一通过 `clear_source_error`/`SourcesFeature::clear_error()` 在重置/搜索/筛选/选择/开闭关导入/重新校验/关闭取消编辑时清错；不改全局 `ReadingError::user_message()`。`SourcePage.slint` 在详情打开时按模态/右栏操作行避让 toast（窄屏 720×520 约 y=410–443，底部 56px 操作行上方 8px），移除 toast `TouchArea` 点击拦截（对齐整合原型 `.toast{pointer-events:none}`），保留 4s Timer；`dismiss-source-message()` 回调保留绑定但不再由 toast 点击触发。`app.slint=741`、`SourcePage.slint=276`、schema v11/依赖/迁移未变；证据 `docs/test/evidence/vs03-gap-fix-20261227/`（主机 B 25 张截图）；OBS-003/OBS-004②/GAP-004 经用户确认暂停。

**阅读设置子页与排版控件平台投影补充（XY-PLAN-016 Phase 6A）**：不新增平台 `Route`/页面 ID/global，仍为 `Route::Reader`（code 1，`S4`）内的 `Overlay::ReaderSettings`。抽屉拆为 `ui/components/ReaderSettingsSheet.slint`（首页 + 子页框架；`page` 枚举 0 首页 / 1 阅读主题 / 2 字体 / 3 排版 / 4 简繁设置 / 5 翻页模式）+ `ReaderLayoutSettings.slint`（字号、字距/行距/段距三滑杆、缩进、对齐 4 段、页边距三 tab 四格）；`ReaderFontSettings.slint` 抽出可复用 `ReaderFontPage`（底部字体弹层兼容保留），`ReaderScriptSettings.slint` 增 `show-title`；`ReaderPage.slint` 仅挂载抽屉并转发既有设置回调，行数 1686→**1389 行**，`app.slint` 705 行（≤760）。`ReaderUi` 新增 `reader-settings-page`（in-out）与 `set-reader-settings-page(int)` 回调；`AppState.reader_settings_page` 为会话内状态，打开设置/关闭抽屉归 0，`shell/overlay.rs::top_dismiss_target()` 只读判断用于 `Esc` 在子页先归 0 回首页、再关闭抽屉，不改既有 `OverlayStack` 优先级。已接线参数：主题（新增 `ReadingTheme::Bean`，serde snake_case=`bean`，`RenderTheme::bean()` 背景 `#F0E2DC`/墨色 `#5B403A`/分隔 `#9A8076`）、字体、字号 13–28、字距 0.0–0.5em（内部 0–50，`em=step/100`，步进 0.01em，UI 两位小数）、行距 1.0–3.0（内部 0–40，`1.0+step*0.05`）、段距 0.0–3.0em（内部 0–30，`em=step*0.1`）、首行缩进 0/2em、简繁模式与转换、覆盖/左右滑动翻页模式、重置设置，均走既有 `ReaderSettingsStore`/`ReaderSettings` 持久化并真实重排。未接线参数：对齐方式、正文/页眉/页脚四边距（0–120px，默认正文 28/28/24/24、页眉 12/6/24/24、页脚 6/12/24/24）、自动翻页仅 UI 本地预览且界面底部明确说明；上下滚动点击仅 toast「上下滚动将在后续阶段提供」（`XY-PLAN-015` Phase 7）。无 Core/Data/Feature 新接口与 schema 变更。

**滚动模式平台投影补充（XY-PLAN-015 Phase 7，2026-12-27）**：不新增平台 `Route`/页面 ID/global，仍为 `Route::Reader`（code 1，`S4`）。`ReaderUi` 新增 4 个滚动投影属性：`reader-progress-ratio`（本章字符进度 0..1）、`reader-scroll-ratio`（滚动位置 0..1）、`reader-scroll-thumb-ratio`（滚动条滑块占轨道比例）、`reader-scrollable`（当前章是否可滚动）；新增 4 个滚动回调：`scroll-reader-by(length)`（相对滚动，负向上/正向下）、`scroll-reader-to(float)`（滚动条跳转）、`scroll-reader-line(int)`（±1 行滚动）、`scroll-reader-end()`（拖动结束立即保存）。`ReaderText.slint` 增 `scroll-mode`/`scroll-by`/`scroll-drag-end`/`last-scroll-y`；无后端滚动时以 `reader-scroll-active=false` 回退到分页行为。进度与书签仍按章节字符偏移保存（400ms 节流，结束/翻屏/切章/退出立即保存）；底栏在滚动模式显示「本章 x% · 字符 a / b」，不显示页码；章末/章首继续滚触发相邻章；整章连续布局/瓦片缓存/视口合成与坐标口径归 `xy-text`/`xy-render`/`xy-reader-store` 内部实现，详见 `XY-SPEC-002 v0.3 §11`、`XY-IMPL-053`。不新增 Core/Data/Feature 共享接口与 schema 变更（仅 `ReaderSettings` 既有 `PageTurnMode::Scroll` 生效）。

**阅读搜索/离线缓存/阅读日志浮层平台投影补充（XY-PLAN-016 Phase 6B）**：不新增平台 `Route`/页面 ID/global，仍为 `Route::Reader`（code 1，`S4`）；平台 `OverlayStack` 新增 `Overlay::ReaderSearch`（`dismiss_priority=1`，与既有 `ReaderCache`/`ReaderLog` 同层，按 `Confirm(0) → ReaderSearch/ReaderCache/ReaderLog(1) → …` 顺序关闭），原有 `ReaderCache`/`ReaderLog` 由占位/未挂载升级为独立浮层组件。新增组件 `ui/components/ReaderSearchSheet.slint`（底部搜索浮层，标题按整合原型「搜索本书」）、`ReaderCacheSheet.slint`（居中离线缓存）、`ReaderLogSheet.slint`（居中阅读日志）；`ReaderPage.slint` 挂载三浮层并转发回调，`app.slint` 仅增装配接线且保持 ≤760 行。`ReaderUi` 新增/沿用投影：搜索 `reader-search-open`、`reader-search-query`（in-out）、`reader-search-results`（`ReaderSearchItem { index, chapter_title, page_label, snippet }`）、`reader-search-count-text`；缓存 `reader-cache-open`（既有）、`reader-cache-subtitle`/`reader-cache-pill`/`reader-cache-current-title`/`reader-cache-current-state`/`reader-cache-current-cached`/`reader-cache-total-line`/`reader-cache-error`/`reader-cache-can-clear`；日志 `reader-log-open`、`reader-log-items`（`ReaderLogItem { index, time, tag, message }`）、`reader-log-meta-text`。新增/沿用回调：`open-reader-search`、`reader-search-requested(string)`、`reader-search-jump(int)`、`open-reader-cache`、`open-reader-log`、`clear-reader-log`、`reader-dismiss-overlay`（统一关闭最上层浮层）；缓存清理沿用 `MaintenanceUi.clear-chapter-cache` → `PendingConfirm::ClearCache{kind: Some(CacheKind::Chapter)}` 二次确认。`AppState` 增会话级 `reader_search_query`、`reader_search_results`、`reader_log_entries`（不落库）；搜索首版仅对 `ReaderFeature::content().text` 当前章正文做真实本地匹配，结果页码取 `ChapterLayout::page_for_offset`，UI 明示「当前仅检索当前章」，点击结果走 `ReaderOpenTarget::Anchor` 跳转并写日志；缓存统计取 `MaintenanceFeature::snapshot().cache_overview` 的 `CacheKind::Chapter` 汇总与 `ChapterContent.cached`，无逐章明细/全章缓存能力时以说明呈现，不伪造；日志记录本次会话真实加载/刷新/书签/缓存清理/换源/搜索跳转事件，不持久化、不伪造演示条目；无 Core/Data/Feature 新共享接口与 schema 变更（仅 `ReaderFeature` 既有只读查询与 `MaintenanceFeature` 既有缓存清理/概览复用）。

**缓存设置子页/数据与存储子页/批量离线缓存投影补充（XY-PLAN-025 v1.1，2026-12-29，Phase 6 已实施，见 `XY-IMPL-072`）**：不新增平台 `Route`/页面 ID/global；`ReaderSettings` 仍归 `Route::Reader`（code 1，`S4`）内 `Overlay::ReaderSettings`，`page` 枚举增 `6=缓存`；数据与存储为既有 Maintenance/设置分类内的子页；离线缓存沿用 `Overlay::ReaderCache`。`ReaderUi` 增缓存子页投影：`reader-cache-auto-enabled`、`reader-cache-prefetch-next`（0–5）、`reader-cache-prefetch-prev`（0–5）、`reader-cache-threshold`（50–95）、`reader-cache-wifi-only`、`reader-cache-quota-mib`（256–4096）、`reader-cache-used-bytes`、`reader-cache-settings-error`，回调 `set-reader-cache-auto(bool)`、`set-reader-cache-prefetch-next(int)`、`set-reader-cache-prefetch-prev(int)`、`set-reader-cache-threshold(int)`、`set-reader-cache-wifi-only(bool)`、`set-reader-cache-quota(int)`、`clear-chapter-cache()`。离线缓存浮层增投影：`reader-cache-total-chapters`、`reader-cache-cached-chapters`、`reader-cache-progress-ratio`、`reader-cache-range-mode`（0 当前章之后/1 从当前章起/2 全书）、`reader-cache-start-index`、`reader-cache-end-index`、`reader-cache-missing-count`、`reader-cache-waiting-count`、`reader-cache-downloading-count`、`reader-cache-paused-count`、`reader-cache-failed-count`、`reader-cache-task-state`（idle/running/pausing/paused/cancelling）、`reader-cache-can-start`、`reader-cache-can-pause`、`reader-cache-can-retry`，补充投影 `reader-cache-selected-count`（当前范围选中章数，来自 Host 只读预览或任务快照）；回调 `set-reader-cache-range(int)`、`set-reader-cache-start-index(int)`、`set-reader-cache-end-index(int)`、`start-reader-cache-task()`、`cancel-reader-cache-task()`、`pause-reader-cache-task()`、`resume-reader-cache-task()`、`retry-reader-cache-failed()`。`MaintenanceUi` 增数据与存储页投影：`storage-location-label`、`storage-location-editable`、`storage-lock-reason`、`storage-quota-mib`、`storage-used-bytes`、`storage-cache-breakdown`、`storage-error`、`storage-message`（补充投影，提示已设置/已恢复默认待重启生效），`MaintenanceUi` 另增 `maintenance-category` 与 `set-maintenance-category(int)` 用于设置分类切换；回调 `change-storage-location()`、`reset-storage-location()`、`set-storage-quota(int)`、`refresh-storage-usage()`、`clear-chapter-cache()`；Windows 打开新空目录选择器，Android 不提供更改位置入口，环境变量 `XINGYUE_DATA_DIR` 存在时 `storage-location-editable=false`。所有字段由 App/Feature 只读投影，Slint 不保存业务状态、不估算计数；新组件拆分后 `app.slint` 保持 ≤760 行；任务调度/配额/LRU/SAF/后台细节不由 UI 层实现；无新 schema/迁移/共享路由。

#### 2.13.5 审核门禁

新增或修改 UI 契约时检查：

1. 是否把平台布局、控件、颜色、路由栈类型带入 Core/Data/Platform/Feature；
2. 是否在平台 Binder 复制业务状态或绕过 Host 访问仓储/store；
3. 跨 Feature 跳转是否走 `RouteDescriptor` 或 App Shell Coordinator，而非直接引用其他 Feature/页面；
4. 是否同步更新 `XY-ARCH-008`、必要时 `XY-DESIGN-003/005` 和 `XY-IMPL-*` 记录；
5. `RouteTarget` 页面映射是否保持 `XY-DESIGN-003` 的返回栈与页面 ID 语义。

## 3. 错误模型（xy-domain）

```rust
pub enum XyError {
    Network { status: Option<u16>, url: String, message: String, retryable: bool },
    Rule { stage: SourcePhase, field: String, rule: String, message: String, response_snippet: String },
    Script {
        phase: SourcePhase,
        message: String,
        stack: String,
        rule: String,                 // 1a-2：触发脚本错误/URL 模板 JS 的原文
        response_snippet: String,     // 1a-2：响应前 2048 字符（无响应时为空）
    },
    Parse { message: String },
    Storage { message: String },
    Platform { message: String },
    Quota { message: String },
    Cancelled,
}
```

- `Rule/Script` 位于书源阶段失败时必须填 `stage/field/rule/response_snippet(≤2048 字符)`（沿用 S2 诊断口径）；`Script` 的 `rule` 存脚本原文，`response_snippet` 存触发时响应正文（新建 `XyError::script(...)` 自动按 2048 字符截断）。`Network` 保留 `status/url/message/retryable`，由上层附带阶段与字段上下文。
- `XyError` 可序列化；UI 只展示用户文案 + 「复制诊断」按钮，技术细节进调试日志。

## 4. 命令与事件协议（UI ↔ 核心）

- 采用消息枚举（`Command` / `Event`）+ 有界 channel；UI 发 `Command`，核心回 `Event`（请求 ID 关联），ViewModel 纯数据可单测。
- 关键命令（Phase 1a 最小集）：

| 命令 | 输入 | 成功事件 | 失败事件 |
|---|---|---|---|
| `ImportSources` | 文件路径/JSON 文本 | `SourcesImported{added,updated,failed}` | `Error{id,XyError}` |
| `Search` | `{source_keys?, keyword, page}` | `SearchProgress`、`SearchDone{items}` | `Error{id,XyError}` |
| `LoadDetail` | `{source_key, book_url}` | `DetailLoaded` | `Error` |
| `LoadToc` | `{source_key, book_url}` | `TocLoaded` | `Error` |
| `LoadContent` | `{source_key, book_url, chapter_idx}` | `ContentLoaded{text, cached}` | `Error` |
| `OpenLocalBook` | `{path}` | `LocalBookOpened{book_id, chapters}` | `Error` |
| `SaveProgress` | `{book_id, anchor}` | `ProgressSaved` | `Error` |
| `Cancel` | `{request_id}` | `Cancelled{id}` | — |

- 事件必须可序列化、带 `request_id`；进度事件做 500ms 合并；`Cancel` 命中 `CancelToken`，所有等待点返回 `XyError::Cancelled`。

## 5. 线程、取消与背压

| 工作 | 所在线程/池 | 规则 |
|---|---|---|
| UI 事件循环 | 主线程 | 禁止阻塞网络/JS；T19 最小壳的示例书排版/光栅与轻量 SQLite 读写同步执行（后续迁移排版/渲染线程池）；搜索 HTTP/JS 已放后台线程 |
| 书源编排 | 受控工作线程（当前阻塞 HTTP/JS 实现；T14） | 在途源上限可配（默认 4）；单源独立超时与子取消令牌；后续可替换为 tokio 实现而不改对外契约 |
| JS 评估 | JS 工作池（默认 3 线程） | 每任务独立 QuickJS；超时 3s、取消、内存 64MB、递归/栈上限 |
| SQLite | 单写连接 + 读连接池 | 写经 mpsc 命令串行；WAL；busy_timeout 5s |
| 排版/光栅 | 排版线程池 + 渲染线程 | `generation` 版本号，过期结果丢弃；预取窗口当前+下一章 |
| 本地书索引/读取 | 工作线程（T15 契约） | 打开 TXT、100MB 流式扫描与章节区间读取可阻塞，禁止在 UI 线程直接调用；EPUB 占位直接返回 `Unsupported` |

- `CancelToken`：`Arc<AtomicBool>`（可带父令牌）+ 子令牌单向继承；打开新书/切章/退出时触发；取消后所有阶段停止发起新请求。
- 背压：搜索/目录任务队列有界（默认 64）；章节预取最多 1；进度写合并队列上限 1（只保留最新）。

## 6. FFI / 平台边界

- **Android（Phase 1a 主目标）**：Slint Android 活动内直接承载 Rust 核心（NativeActivity + `cargo-apk2`/NDK r30 流水线）。T19 当前实现：核心与 Slint 同处 `xingyue-android` `cdylib`，UI 状态在 `UiContext`，搜索 HTTP/JS 走后台线程 + `mpsc`；JNI 目前仅用于 IME 兜底（`InputMethodManager.showSoftInput`）。原设想的 `nativeInit/nativeCommand/nativePollEvent` 命令桥与 Kotlin helper（`PlatformBridge` 的 SAF、剪贴板、文件选择）尚未实现，待需要时再补；复杂对象跨 FFI 仍只传可序列化 DTO/JSON。无 WebView 时依赖 C3 的源返回可解释错误。
- Linux 主机（仅开发/测试/CLI 冒烟）：Rust 单进程，用文件系统实现 `PlatformBridge`；不交付桌面安装包。
- Windows 桌面壳：**延后至 Phase 1b/后续 backlog**（用户 2026-12-22 决定 Android 优先）；届时实现 `PlatformBridge` 桌面版，暂不引入 WebView2。
- 所有 FFI 函数 `catch_unwind`，panic 转为 `XyError::Platform`，不允许跨 FFI  unwind。

## 7. 冻结范围与待定

- **冻结（1a-1，Android 优先）**：`XyError`、`JsEvaluator`、`PlatformBridge`（不含 WebView）、`ReaderSurface`、`Command/Event` 最小集、线程与取消规则；核心 crate 以 `aarch64-linux-android` 为第一构建目标（Linux 主机仅测试/CLI）。
- **待定**：`xy-rule` 内部结构（实施时点由 `XY-ADR-0012` 修订为 `XY-PLAN-013/014`：1.0 内 E2 新写 `xy-reader-rule`，G0-A 后由 `E6-M5` 收口（M5-5 删除旧 `xy-rule`/`source_bridge`；`XY-ADR-0015`），G0-A 前旧 `crates/xy-rule` 仅保留为 `EngineBackend::Legacy` 回退）；EPUB 解析实现（T15 已冻结 `LocalParser`/`LocalDocument` 接口，占位返回 `Unsupported`，实现排期后续任务）；`TtsEngine` 字段细节（Phase 2 前评审）；GPU `ReaderSurface` 纹理句柄（Phase 3）；`xy-render` 真实图片解码与裁剪、字形/图集缓存上限（T17 复用 vello `Resources`，尚未做独立 8–16MB LRU）与多字体回退（随 `xy-text` 字体回退链推进）；`xy-reader` 在线章节源适配器（`ChapterSource` 已留口，后续接 `xy-source::ContentCache`）、跨章预取与跨端同步（Phase 3）；T19 Android 壳的 SAF 文件选择器、在线书详情/目录/正文落库、应用图标定稿、字体子集化、排版/渲染线程池、T20 构建脚本/NOTICE/`XY-RUNBOOK-001`。

## 8. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-22 | v0.5 | Phase 1a 1a-1 冻结草案（Android 优先修订） |
| 2026-12-22 | v0.6 | 1a-2 实现同步：`XyError::Script` 补 `rule`/`response_snippet` 字段（与代码一致）；记录 `xy-rule` JS 钩子与 `JsEvaluator` 实现关系；明确 `Rule/Script` 诊断字段与 `Network` 上下文分工 |
| 2026-12-22 | v0.7 | T13 实现同步：新增 `ContentCache` trait、`MemoryContentCache`、`content_cache_key` 与 `ContentOutcome`；记录 `SourceEngine::content` 的正文分页/清洗/50 字阈值/缓存命中语义 |
| 2026-12-23 | v0.8 | T14 实现同步：新增 `CancelToken::child`、`HttpFetcher`/`with_fetcher`、`with_replace_rules`、`search_keys`/`search_batch` 与多源编排 DTO；新增 replace 模块与正文净化顺序；记录 `xy-cli` 调试入口与离线回放 manifest；补充缓存尽力而为/重定向 URL 去重说明 |
| 2026-12-23 | v0.9 | T15 实现同步：新增 §2.8 `xy-local`（`LocalFormat`/`LocalOpenOptions`/`TxtBook`/`TxtIndex`/`TxtChapter`/`LocalBookIndex`/`LocalDocument`/`LocalParser`/`TxtParser`/`EpubParser` 占位、`LocalError` 与 TXT 工具函数）；记录编码检测、分章规则、2MiB 流式阈值、有界分块扫描/偏移语义/读章与区间上限；§5 补本地书工作线程口径；§7 记录 EPUB 接口冻结但实现待定。另 T14 复查修正 `search_batch` 超时源迟到结果覆盖超时报告的问题，并补回归测试 |
| 2026-12-23 | v1.0 | T17 实现同步：新增 §2.9 `xy-render`（`PageRenderer`/`render_single_page`/`RenderTheme`/`RenderError`、`PageCacheKey`/`cache_key`/`scene_fingerprint`/`theme_fingerprint`、`PageCache` LRU 与 `CachedFrame`、`CpuReaderSurface`）；§2.3 补 `CpuReaderSurface` 实现语义与 RGBA8 口径；§1 明确 `xy-render → xy-text + xy-domain` 单向依赖（无 Slint/无 spike）；§7 记录图片解码/字形缓存上限/多字体回退待定；记录 T17 像素与布局指纹、Linux P90 3.79ms 与 Android check 结果 |
| 2026-12-23 | v1.1 | T18 实现同步：新增 §2.10 `xy-reader`（`ChapterSource`/`LocalBookSource`/`MemoryBook`、`chapter_doc_from_text`、`ProgressStore`/`MemoryProgressStore`/`ProgressManager`、`ReaderConfig`/`ReadingService`、`ChapterOpened`/`PageRendered`/`ReaderEvent`/`ReaderViewModel` fixture）；明确 500ms trailing debounce 与切章/退出/Drop flush、Unix 毫秒 `updated_at`、本地书入库约定与 0 章兜底；§2.7 新增 `xy-cli read`；§1 补 `xy-reader`/`xy-cli` 依赖方向；§7 记录在线章节源适配器/跨章预取/跨端同步待定；记录 T18 12+1 测试、20 万字缓存有界与真实双进程进度恢复 |
| 2026-12-23 | v1.2 | T19 实现同步：新增 §2.11 `apps/android` Android 最小壳（独立 workspace、5 页签、`app_core` 纯逻辑/`UiContext`/Slint 绑定/Android IME JNI、`NavState` 返回手势、示例书/书架/阅读/搜索后台线程/书源导入/主题、验证与限制）；修正 §6 Android FFI 说明（当前同进程 `cdylib` + 仅 IME JNI，命令桥/Kotlin helper 未实现）；§5 更新 UI 线程口径；§7 补 T19/T20 待定；§1 补 `apps/android` 依赖方向；记录 T18 复查发现（SPEC-001 的 `local://<id>` 与实现 `local://local` 文案不一致，非阻断，待 SPEC-001 下版统一） |
| 2026-12-24 | v1.3 | 新基线契约同步：新增 §2.12，登记 `xy-reader-*` Core 端口、用例清单、分层与原子操作约束；关联 `XY-ARCH-005 v1.2`、`XY-SPEC-007 v2.1`、`XY-PLAN-006 v1.0` |
| 2026-12-24 | v1.4 | 新增 §2.13 新基线 UI 契约：快照/命令/结构化错误/规划 `RouteDescriptor` 与平台专属类型边界；关联 `XY-ARCH-008 v1.0`、`XY-ARCH-007 v1.2`、`XY-DESIGN-005 v1.0`；v1.3 移入归档区 |
| 2026-12-25 | v1.4（补充） | VS-16 契约同步：§2.12 登记 `ExploreRepository`、5 个 Explore 用例与 `BookSourceRepository` 置顶方法；§2.13 补充平台 Route 说明：`Discover`(13,P2)/`ExploreBooks`(14,S2)、顶层发现目的地与 `DetailOrigin::Discover`，返回栈 `[Shelf, Discover, ExploreBooks, BookDetail]` |
| 2026-12-25 | v1.4（补充） | VS-17 契约同步：§2.12 补 `BookRepository` 置顶阈值/批量重排/批量删除与 `BookGroupRepository` 分组 CRUD/虚拟汇总及 9 个新用例；§2.13 补 `Route::BookGroups`(15,S10)、`Shelf` 返回栈、`window-state.conf` 的 `shelf_group_code` 恢复与 Host 书架换源组合接口 |
| 2026-12-25 | v1.4（补充） | VS-18 契约同步：§2.12 登记 `CacheRepository::overview/clear`、`LoadCacheOverview`/`ClearCache` 与 `ClearChapterCache` 兼容委托、`CacheKind/CacheKindSummary/CacheOverview/CacheClearResult` 及 `CacheStore::list_all_cache_entries` 对应的清理失败语义 |
| 2026-12-25 | v1.4（补充） | VS-19 契约同步：§2.12 登记 `SettingsRepository::load_appearance/save_appearance`（`"appearance.settings"` 与 `"reader.settings"` 隔离）、`SystemThemeSource`/`SystemTheme`/`resolve_dark_mode`、`LoadAppearanceSettings`/`SaveAppearanceSettings` 与外观模型、`ReaderSettingsStore` 双用与 Core `serde_json` 校验口径 |
| 2026-12-25 | v1.4（补充） | VS-20 契约同步：§2.12 登记 `LocalDateProvider`、`ReadingGoal`/`GoalProgress`/`DailyReadingTotals`、`SettingsRepository` 目标与偏移标记方法（损坏/越界返回 `None` 触发重算）、`ReadingSessionRepository::load_daily_totals/list_existing_book_totals`、`LoadReadingGoal`/`SaveReadingGoal`、`HOME_RECENT_LIMIT=3`、`BookSearchResult.source_key` 与 `HomeSourceOption`；`SqliteReaderStore` 构造持有 provider 并在 Rust 按 `start_at` 本地日期聚合 |
| 2026-12-25 | v1.4（补充） | VS-21 契约同步：§2.12 登记 `DictionaryRepository`、`DictionaryRuleExecutor`（`FixtureDictionaryExecutor` 边界）、`LookupDictionary`、`DictionaryQuery`/`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult`、`ReadingError::RuleFailed` 与 `DictionaryFeature` 状态机/错误文案；§2.13 补 `Overlay::ReaderDictionary` priority 7、`ReaderUi` 62 属性/40 回调与 `ReaderText`/`ReaderDictionarySheet` 职责、复制/关闭/离开阅读语义；无新表/新 Route |
| 2026-12-25 | v1.4（补充） | 真实源接入准备 P1/P2 契约同步：§2.12 更新 `BookDiscoveryPort` 带 `SourceRequestContext`/`SearchBooksResult`/`source_key`/`toc_url`/options 契约，登记 `SourceCancel`/`SourceFailure`/`SourceErrorKind`/`ReadingError::SourceFailed`/`DataError::SourceFailure`、Platform `LegacySourceDiscovery`/`LegacyChapterSource` 与 `apps/reader-slice` 依赖收紧；P2b/P3 未开始 |
| 2026-12-25 | v1.4（补充） | 真实源接入准备 P2b 契约同步：§2.12 更新 Platform `source_bridge` 生产路径注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime、`@js:` 全阶段执行、异常→`Script`、取消中断规则钩子内 JS、外层超时/取消优先）；依赖 allowlist 增加 `xy-js`；Host/UI 接线仍留 P3 |
| 2026-12-25 | v1.5（引擎切片 E1） | 冲4：§2.12 增“引擎切片错误与失败契约”——`SourceErrorKind` 10 类（新增 `Challenge`/`RateLimited`）、`SourceFailure.user_message`（UI 文案单一来源）、`ChallengeKind`、重试口径（`Challenge` 不重试不计源失败、`RateLimited` 可退避计失败、传输层连接重置仍 `Network`）、穷尽 `match` 与 UI 不硬编码文案；冲7：§7 待定项指向 `XY-ADR-0012` 实施时点；关联文档升版；v1.4 移入归档区 |
| 2026-12-26 | v1.5（补充） | M5-2 应用层合并契约同步（`XY-IMPL-038`）：§2.12 标题与载体注记更新为 `crates/xy-reader-app`（原 `xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` 合并，默认依赖仅 `xy-reader-model`；`data/platform` 依赖 model 端口；组合根归壳层 `apps/reader-slice/src/composition/` 经 `ReaderAppParts` 注入）；同步“分层与调用约束”中的 Core/Data/Host 职责与 UI 调用边界；§2.13 标题、映射注记与归属表改为 `xy-reader-app`；端口/用例/UI 契约语义不变，不改 UI 原则/页面/路由 |
| 2026-12-26 | v1.5（补充） | M5-3 存储/平台与执行器载体注记（`XY-IMPL-039`，`618605f`）：§2.12 增 M5-3 注记——`xy-reader-store` 承接原 data+platform DB/备份/诊断、schema v11 无新迁移；platform 去 `source_bridge/` + `lifecycle.rs`/`browser/` 占位、仅系统能力；`DictionaryRuleExecutor` 上移 model、`RealDictionaryExecutor` 迁 `xy-reader-rule`、`RealFeedFetch`/RSS/OPML 迁 `xy-reader-net::feed`；Legacy 仅 app `test-support` 回退对照；端口/错误/UI 契约不变 |
| 2026-12-26 | v1.5（补充） | XY-PLAN-016 Phase 4 订阅完整流程契约同步（VS-22）：§2.13 登记平台 `Route::SubscriptionResource`(16,S7a)/`Route::SubscriptionStage`(17,S7b)、push/back 栈与恢复口径；`SubscriptionUi` 新增资源/分类模型、源筛选/列表状态、资源详情与内容舞台投影字段及 10 个回调（含 `sub_more_hint`）；全部复用现有 `SubscriptionFeature`/模型字段，无新接口/表/迁移，跨源未读数不作假 |
| 2026-12-26 | v1.5（补充） | XY-PLAN-016 Phase 5 书源管理契约同步（VS-23）：§2.13.4 记录 `SearchUi` 新增 10 个书源投影属性与 9 个回调、`SourceItem` 13 字段迁至 `SourcePanels.slint`、`SourceRoute.slint` 装配、`layout-class>=2` 双栏/Medium 及以下单列+模态、五项校验仅按已保存字段推导不发网络、`SourceNavAction::ToggleEnabled` 与 `SourcesFeature::clear_error()`；无新 Route/接口/schema；演示 seed 仅环境变量启用 |
| 2026-12-26 | v1.5（补充） | XY-PLAN-016 Phase 6A 阅读设置子页契约同步：§2.13.4 记录 `Reader` 页内抽屉拆为 `ReaderSettingsSheet.slint`（首页+五子页 `page=0..5`）+ `ReaderLayoutSettings.slint`、`ReaderFontPage` 复用与 `show-title`、`ReaderPage` 1686→1389 行/`app.slint=705`、`ReaderUi` 新增 `reader-settings-page`/`set-reader-settings-page`、`reader_settings_page` 会话状态与 Esc 子页先回首页；`ReadingTheme::Bean`/`RenderTheme::bean()` 与字距 0–50/行距 0–40/段距 0–30 口径；对齐/页边距/自动翻页仅本地预览，上下滚动仅 toast；无新 Route/Overlay/接口/schema |
| 2026-12-26 | v1.5（补充） | XY-PLAN-016 Phase 6B 阅读搜索/离线缓存/阅读日志浮层契约同步：§2.13.4 登记 `Overlay::ReaderSearch`（新增 priority 1，与既有 `ReaderCache`/`ReaderLog` 同层）及三浮层组件 `ReaderSearchSheet`/`ReaderCacheSheet`/`ReaderLogSheet`；`ReaderUi` 新增搜索/缓存/日志只读投影与回调，`ReaderSearchItem`/`ReaderLogItem` 模型；搜索仅真实匹配当前章并标注范围、点击结果走 Anchor 跳转；缓存复用 `CacheOverview` 与 `PendingConfirm::ClearCache(Chapter)`；日志仅会话内记录真实操作、不持久化；无新 Route/global/共享接口/schema |
| 2026-12-27 | v1.5（补充） | XY-PLAN-015 Phase 7 滚动模式契约同步：§2.13.4 登记 `ReaderUi` 4 个滚动投影（`reader-progress-ratio`/`reader-scroll-ratio`/`reader-scroll-thumb-ratio`/`reader-scrollable`）与 4 个回调（`scroll-reader-by/to/line/end`）、`ReaderText` 滚动输入属性；底栏字符进度、章节偏移保存、章末/章首切章与失败回退口径；无新 Route/Overlay/共享接口/schema |
| 2026-12-27 | v1.5（补充） | VS-03 书源就绪 GAP-005/006/007 修复后契约同步（`XY-IMPL-059`）：§2.13.4 补书源稳定 `source_id` 重定位与 toast 捕获名、Store/Feature 动作级安全中文错误映射与统一清错、`SourcePage.slint` toast 避让与移除点击拦截（`dismiss-source-message` 回调保留但不由 toast 点击触发）、`source_selection.rs`/`source_projection.rs` 拆分与文件行数；`app.slint=741`/`SourcePage.slint=276`/schema v11/依赖未变；OBS-003/OBS-004②/GAP-004 暂停 |
| 2026-12-29 | v1.5（补充） | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 缓存契约补充：§2.5 定义 v3 章节缓存键 `chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`（首版逻辑键为章节序号），旧键仅过渡/清理；明确 `ChapterContentService` 唯一持久化、源引擎仅内存缓存、同 `book_id` 换源只读回退旧源缓存及手动刷新覆盖/禁跨书错章；§2.9 `PageCache` 目标默认 32 MiB（当前 40 MiB）；§2.13.4 新增缓存设置子页、批量离线缓存与数据与存储投影/回调（`page=6`、无新 Route/Overlay/global，`app.slint ≤760`）；未实施前不宣称达标 |
| 2026-12-28 | v1.5（补充） | UI 后端缺口第三批（GAP-033 等）契约同步：`FilteredChapterText` 增 `warning: Option<String>`（规则读取失败/无效规则跳过时返回降级原因，正文仍可读且不改 raw cache）；`LoadChapterResult` 增 `filter_warning: Option<String>`，`ReaderState`/`ReaderUi` 透传到 `ReaderPage` 顶部警告条；`ReaderUi` 增 `filter-warning`，根壳增 `app-toast`，无新 Route/schema/依赖 |
| 2026-12-28 | v1.5（补充） | UI 后端缺口第四批（GAP-068 等）契约同步：`CacheRepository` 增只读 `chapter_cached(book_id, chapter_id) -> Result<bool, ReadingError>`（按章节缓存键真实存在性，不修改缓存）；Store 新增 `chapter_cache_key_for`，App 新增 `ChapterCacheExists` 用例与 `ReaderSliceHost::chapter_cached`；阅读搜索增 `reader-search-empty-kind`/`empty-kind`（idle/results/empty/no-content），书架增 `active-group-code`；无新 Route/schema/依赖 |

## 变更记录补充（2026-12-28，UI 后端缺口第五批 P4，`XY-PLAN-021 §10`）

- `DictionaryRepository` 增默认方法 `lookup_with_cancel(query, &SourceCancel)`，默认委托 `lookup(query)`；`DictionaryRuleExecutor` 增默认方法 `execute_with_cancel(rule, query, cancel)`，默认委托 `execute`；`DefaultDictionaryRepository`/`RealDictionaryExecutor`/`CompositeDictionaryExecutor` 覆盖并将取消令牌传入逐规则检查与 `HttpFetcher::fetch`。
- `LookupDictionary` 增 `execute_with_cancel`；`DictionaryLookupTask` 携带取消令牌；`DictionaryFeature` prepare 前取消旧请求、clear 取消在途查词。
- `AsyncTasks::spawn` 语义：返回 false 表示线程池断开且 overflow 线程创建失败（或无可消费 worker 且 overflow 失败）；生产调用方必须处理 false 并回退错误态/清 loading；工作线程对任务 panic 使用 `catch_unwind` 隔离。
- 桌面侧新增 `RequestGenerations.reader_search/cache/cache_clear/diagnostics/import/cover` 代次槽；导入/维护/缓存清理/诊断导出/阅读搜索均在 `AsyncTasks` 后台执行，结果回 UI 线程按代次与当前路由投影；schema v11、无新 Route/schema/依赖。

## 变更记录补充（2026-12-28，P5-A 订阅/首页/书签切片批，`XY-PLAN-021 §11`）

- `SaveSubscriptionArticleProgress` 语义：对已读文章（DB 中 `is_read=1`）保存较低 `read_progress` 时按 `MAX(read_progress, 新值)` 保留最高进度，`is_read` 不被清零；未读文章允许正常向前/向后保存。Feature 提供 `mark_article_read_now(now_ms) -> bool` 显式写 `is_read=true` 并保留当前 offset，失败不改内存状态。
- `ReadingHomeView/HomeState` 新增 `record_book_ids: Vec<Option<String>>`（按书籍是否存在生成，已删书为 None）；`ReadingHomeView` 新增 `goal_error: Option<ReadingError>`，目标损坏不阻断本地统计聚合；`HomeRefreshContext.had_local` 用于区分首次失败与已有旧数据 stale。
- `Record`/`Home` 导航：页面「查看书架」显式 `clear_to(Shelf)`，系统返回保留来源栈；书签页按钮同上，`back_bookmarks_view` 仅供 Esc/窗口返回。桌面新增 `bindings/subscription_add.rs`、`bindings/home_actions.rs`，不改 Route/schema/依赖。

## 变更记录补充（2026-12-28，P5-B1，`XY-PLAN-021 §12`）

- `ChapterTextFilterPort` 增默认方法 `enabled_rule_count(&self) -> usize`（默认 0；`ReplaceRuleTextFilter` 返回已启用替换规则数）；`LoadChapter::enabled_replace_rule_count` 与 `ReaderFeature::replace_rule_count` 暴露真实计数。
- `ReaderFeature::begin_reapply_replace_filter` 基于目录原始章节重新过滤排版并保留当前偏移；`begin_retry_current` 同样改用目录原始章节，展示标题仍由净化结果投影；新增 `features/reader/reapply.rs` 承载相关方法。
- `RuleStore::list_rules(Replace)` 执行顺序改为 `sort_order ASC, created_at ASC, id ASC`（不再使用可变 `updated_at`）；`ReplaceRuleTextFilter` 运行期跳过空 `pattern` 并计入 invalid 告警。
- 桌面新增 `ReaderUi` 回调 `purify-replace-rules()` 与属性 `replace-rule-count`，由 `bindings/reader_purify.rs` 接管后台重净/代次/日志/toast，`app.slint` 保持 759 行。

## 变更记录补充（2026-12-28，P5-C，`XY-PLAN-021 §13`）

- `CacheRepository` 新增必需方法 `clear_book(book_id) -> Result<u64, ReadingError>`：删除该书的章节缓存文件与索引行；删书/批量删书在删除书籍前调用，换源成功后调用清理旧目录失效缓存。
- 换源用例新增 `execute_with_options(book_id, detail_key, options, now_ms)` 与 `SUPPORTED_SWITCH_OPTIONS = bit0|bit1|bit5|bit7`（默认 163）；关闭阅读进度位时进度落到新目录首个正文章偏移 0；新增 `VerifyBookSourceCandidate` 真实校验目标详情/目录可读章并返回 `VerifiedSourceCandidate { chapter_count }`。
- `DiagnosticSnapshot` 增 11 个表计数字段（`book_series/read_progress/content_cache_entries/app_settings/book_source_groups/book_source_group_members/book_groups/book_group_members/reading_book_totals/reading_daily_stats/cache_entries`）与 `recent_errors: Vec<String>`；诊断报告输出 22 表、平台能力矩阵基线摘要与最近错误摘要。
- 发现缓存键改为带源版本指纹 `explore:categories:{id}:{updated_at}:{explore_url_len}` 与对应书单键 `...:books:{category_key}:{page}:{page_size}`，源更新/导入后自动切键失效。
- 导入本地 TXT 用例增加分组依赖，首次创建按现有「文学」分组归组；路径 canonicalize 后查重并兼容旧原始路径记录；重导/URL 重导替换目录前重定位进度与书签；卷条不计入可读章数。schema v11、无依赖变化。

## 文档口径补充（2026-12-28，OBS-047）

- §2.12 主端口表早期“当前实现 `FixtureDictionaryExecutor`、不联网”为 VS-21 初版边界；M5-3 起生产接线为 `RealDictionaryExecutor`（`xy-reader-rule` 规则引擎 + `xy-reader-net` HTTP），`FixtureDictionaryExecutor` 仅测试/示例夹具。词典后台取消令牌已由 GAP-078 贯通至执行器与 HTTP fetch。

---

## 3. CHAIN-05 实现接口（2026-12-29，已实现；差异见 `XY-IMPL-066`）

> 依据 `XY-PLAN-024`/`XY-IMPL-066`；模型/端口/桌面实现已落代码。

- `ChapterContent` 已增加 `resources: Vec<ChapterImageRef>`（`anchor_char`、规范化 URL、宽高比、`alt`、`referer`/`headers`、`decode_kind`）与 `resource_diagnostics`，文本 `text` 与字符偏移语义不变；旧缓存/旧 JSON 缺字段按空读取（`XYSRC1`/`XYCH1` 信封）。
- 已新增 `ImageAssetPort`/`ImageAssetRequest`/`DecodedImage`/`ImageAssetError`；桌面 `ImageAssetService` 用现有 `NetHttpFetcher` + 共享 `ProxyHandle` + 内存 `CookieJar` + 挑战求解器实现，限额下载/PNG 解码校验/内存 LRU + `CacheKind::Image` 磁盘缓存；排版/渲染层不直接访问网络。
- 排版输入组装由 `xy-reader-text::build_doc_with_images` 完成，`LoadChapter` 经 `layout_chapter_with_images` 调用并把源锚点映射到显示文本；不改变 `xy-reader-text`/`xy-reader-render` 的依赖方向。
- 实施口径：`xy-reader-render` 直接依赖已锁定 `png 0.18`（无新包，`XY-ADR-0018`）；首期仅 PNG 解码，JPEG/WebP 返回中文占位提示；`resourceRule` 首期仅诊断。
| 2026-12-29 | v1.5（Phase 5 补充） | `XY-IMPL-071`（含继续推进批次：`Arc<Vec<u8>>` 共享/视口缓冲复用/TXT 缓存接线）：§2.9 `DEFAULT_PAGE_CACHE_BYTES` 40→32 MiB、默认页缓存口径更新；补充 `PagedBitmapCache`/`GeometryCache`/`TxtIndexCache`/`CoverMemoryCache` 接口与模式互斥、预算、不落盘约束；桌面多章几何接线、缩略图占位与双缓冲仍未完成，阶段未关闭；补记 `TxtIndexCache` 已接 `read_txt_book_range` 流式区间读取与 BOM 偏移处理；补记 `CoverMemoryCache` 版本化元数据键；补记分页缩略占位帧与 `upgrade_page` 异步升级接线；补记 `TextChapterLayout` 当前章几何窗口接线与 Linux headless 基准证据 |
| 2026-12-29 | v1.5（Phase 5 第七批） | `XY-IMPL-071` 第七批：`GeometryCache` 保存 `ChapterLayout`+输入签名；`TextChapterLayout` 相邻章预排与切章签名命中复用；`ChapterLayoutPort::prelayout_chapter_with_images` 默认兼容；`LoadChapter::prelayout_neighbor` 仅预排已缓存网络章/本地 TXT；`ReaderFeature::begin_neighbor_prelayout`/`ReaderPrelayoutTask`（下一章>上一章）；桌面调度去重与退出/清缓存重置；524 项测试通过，Phase 5 仍待 Windows/Android 实测未关闭 |
| 2026-12-29 | v1.5（补充） | XY-PLAN-025 Phase 6 实施同步（`XY-IMPL-072`）：§2.13.4 记录 `CacheSettingsFeature` 与 `preview_chapter_cache_range`、`ReaderCacheSettings.slint`/`ReaderCacheSheet.slint`/`StorageSettingsPanel.slint`、`MaintenanceUi.maintenance-category`/`set-maintenance-category`、补充投影 `storage-message`/`reader-cache-selected-count`；数据位置仅 Windows 且未解锁时可选新空目录并重启生效；`app.slint=757≤760`，无新 Route/Overlay/global；多断点真机实测未完成，Phase 6 未关闭 |
| 2026-12-30 | v1.5（补充） | XY-PLAN-026 实施同步（`XY-IMPL-073`）：§2.13.4 将“方案目标态·未实施”改为实施中·未关闭，按实际代码修正 `ReaderUi` 属性/回调命名（`set-view-mode`/`set-hide-page-seam`/`set-hide-page-border`、`reader-view-double`/`reader-view-narrow`/`reader-selection-side`、右页选区回调；无 `reader-spread-gap`）；登记装饰开关仍触发完整重排（P-01）、跨屏 DPI 缩放未做、双页书签/搜索/目录未专项验证、Android 生产代码未同步；`app.slint=759`，无新 Route/Overlay/global/schema |
| 2026-12-30 | v1.5（补充） | `XY-IMPL-074`：§2.13.4 双页装饰回调改为轻量路径，`set-hide-page-seam`/`set-hide-page-border` 仅持久化并更新两个 Slint 布尔属性，不再触发 `apply_settings` 重排/页图重建；`set-view-mode` 仍走完整设置提交；`app.slint=759`，桌面 `cargo check --tests`、`ui_gate`/`engine_gate`、`xy-reader-app --lib` 41 项通过，桌面运行态/Windows 真机待验 |

---

## 2.13.4 补充：视图模式与双页装饰平台投影（2026-12-29，`XY-PLAN-026 v1.0`；2026-12-30 按 `XY-IMPL-073` 同步为实施中·未关闭）

> 术语：`视图模式`（`ReaderViewMode { Single, Double }`），不称“页面模式”；`PageTurnMode`（覆盖/左右滑动/上下滚动）保持不变。不新增 `Route`/页面 ID/global/Overlay/schema。
> 状态：以下接口已按工作区代码核对并同步；验证边界与已知偏差（尤其装饰开关仍触发完整 `apply_settings` 重排、Android 生产代码未同步、桌面测试/真机未验收）以 `XY-IMPL-073` 为准，不宣称全部达标。

- **共享模型**（`crates/xy-reader-model/src/reader/reader_settings.rs`）：`ReaderSettings` 新增 `view_mode: ReaderViewMode`（serde `single|double`，默认 `single`）、`hide_page_seam: bool`（默认 `false`）、`hide_page_border: bool`（默认 `false`）；`#[serde(default)]` 兼容旧 `reader.settings` JSON，未知枚举值回退 `single`。`ReaderSettings::sanitized()` 保持合法；`reset_defaults()` 恢复三项默认。
- **应用设置能力**（`xy-reader-app::ReaderSettingsFeature`）：新增 `set_view_mode(ReaderViewMode) -> Result<ReaderSettings, ReadingError>`、`set_hide_page_seam(bool)`、`set_hide_page_border(bool)`；沿用 `SaveReaderSettings`/`ReaderSettingsRepository` 写入 `reader.settings`，保存失败保留旧值并返回既有安全错误；不新增端口/仓储/schema。
- **排版与渲染**：`xy-reader-text` 继续单页分页；双页每页排版视口由桌面 Shell 通过既有 `update_reader_viewport(page_w, page_h)` 传入；不新增排版接口。桌面 Binder 负责按 `2k/2k+1` 获取左右页图/几何并映射到 Slint。**目标约束**为 `hide_page_*` 仅改 Slint 装饰、不触发重排/重渲染；**实际当前**已按 `XY-IMPL-074` 修复：`set-hide-page-seam`/`set-hide-page-border` 走 `run_decoration_action`，只调用 `ReaderSettingsFeature` 持久化并更新 `reader-hide-page-seam`/`reader-hide-page-border`，不调用 `commit_settings`/`sync_reader_settings`/`rebuild_reader_page`；保存失败回写旧值并提示错误。桌面运行态与 Windows 真机复验待补。
- **`ReaderUi` 实际投影**（`page_ui.slint`/`ReaderPage.slint`）：
  - `reader-view-double: bool`（用户保存的视图偏好，是否双页）；
  - `reader-view-spread: bool`（当前有效是否双页显示；含 `<840` 窄宽回退）；
  - `reader-view-narrow: bool`（双页偏好因窄宽临时回退单页的提示态）；
  - `reader-page-image-right: image`（左页/单页继续用既有 `reader-page-image`）；
  - `reader-cells-right: [ReaderCharCell]`（左页/单页继续用既有 `reader-cells`）；
  - `reader-hide-page-seam: bool`、`reader-hide-page-border: bool`；**不实现** `reader-spread-gap` 属性，页缝/边界由 `ReaderPage.slint` 双页容器按布尔投影与固定 28px 视觉常量绘制；
  - `reader-page-label: string`（如 `第 1–2 / 12 页`，末页单页 `第 12 / 12 页`）；既有进度比例/章节位置属性继续由 Binder 投影，单/双页切换按字符偏移重算；
  - `reader-selection-side: int`（0=左页/单页，1=右页；首版同页选区隔离）。
- **`ReaderUi` 实际回调**：
  - `set-view-mode(int)`（0 单页 / 1 双页）→ `ReaderSettingsFeature::set_view_mode`；
  - `set-hide-page-seam(bool)`、`set-hide-page-border(bool)` → 对应设置更新（当前走完整设置应用，见 P-01）；
  - 右页选区/查词回调：`reader-long-press-right(length, length)`、`reader-select-extend-right(length, length)`；左页/单页继续用既有回调；
  - 既有视图/翻页/重置/选区/词典/书签/搜索回调语义不变；`重置阅读设置` 同步重置三项。
- **UI 组件与禁用态**：`ReaderLayoutSettings.slint` 在「排版」顶部新增「视图模式」分段按钮（单页/双页）与两个独立开关按钮（隐藏页缝/隐藏纸张边界），文案/禁用态/窄宽提示按 `XY-DESIGN-006 补充 9`。`page_turn_mode=Scroll` 时按钮禁用但保存值不变；单页时两个装饰按钮禁用；窗口宽 `<840` 且 `view_mode=double` 时有效显示回退单页，保存值不变。Slint 不保存业务状态；`app.slint=759 ≤760`。
- **选择/查词/书签/搜索边界**：每页独立 `ReaderCharCell` 模型与页容器原点命中；首版仅同页选择/查词，右页使用独立 cells 与 `reader-selection-side` 隔离；跨出起始页边界的拖选钳制**未专项验证**。书签/目录/搜索实际沿用章节字符偏移锚点，页面配对在渲染层以 `page - page%2` 与 `floor(page/2)` 隐式体现；未做 `page_index -> floor(page_index/2)` 的显式映射测试或双页书签/搜索/目录专项验证（`XY-IMPL-073` P-04）。
- **缓存/代次**：双页 `left/right` 页图纳入 `PagedBitmapCache` 当前原图集合（`pair_window_keeps_two_current_originals_and_adjacent_thumbnails` 测试通过），缩略占位升级（`reader_page_upgrade`）以书/章/视图/页码/代次校验，切视图/切章清几何窗口与分页位图，不允许旧页升级覆盖新跨页。
- **背景真源**：`xy-reader-render::RenderTheme.background` 继续为唯一阅读底色真源；桌面 `theme.slint.reader-bg` 与其逐项一致（`XY-DESIGN-006 补充 9`），不在 `ReaderUi`/Binder 增加背景色字段。Windows 未做像素采样；Android 生产代码未同步（`XY-IMPL-073` P-05）。


---

## 2.13.4 补充：发现书单与书架按行虚拟化模型（2027-01-01，`XY-PLAN-035` P2 / `XY-PLAN-036`，契约升版 v2.3）

> 变更性质：**破坏性 UI 契约替换**（用户 2027-01-01 决定“直接替换”，不保留旧 `books` 字段）。旧 `XY-SPEC-003 v2.2（补充 1）` 原文件归档保留、不回溯修改；本节为当前生效口径。

### 发现书单（`ui/explore_ui.slint`）

- **新增结构**：`ExploreBookRow { row-index: int, items: [ExploreBookItem] }`。`items` 为当前行按列序排列的书籍条目（最多 `books-columns` 个，末行可不足）；`ExploreBookItem` 字段与当前实现一致（`detail-key/cover-url/cover-image/name/author/source-name/book-type-label/latest-chapter/intro`），不新增/不改名字段。
- **替换属性**：`ExploreUi.books: [ExploreBookItem]` **移除**；新增 `book-rows: [ExploreBookRow]`、`books-count: int`（当前书单总本数，替代 `books.length`）、`books-columns: int`（当前视图每行列数，≥1）、`grid-view: bool`（视图模式由 Binder 持有，替代 `DiscoverPage.grid-view` 局部状态）。
- **回调**：新增 `toggle-books-view()`（替代 `DiscoverDetailPane.toggle-view` 内部翻转），由 Binder 翻转 `grid-view` 后按新列数重投影行模型；`select-source(string)` 继续把 `grid-view` 复位为 `false`（保持既有切源回列表行为）。`open-book(string)` 等其他回调不变。
- **列数归属**：Binder 按窗口逻辑宽度与 `XY-DESIGN-005 §12.4` 断点计算 `books-columns`（唯一来源为 `apps/reader-desktop/src/bindings/row_grid.rs`；书架列表/卡片断点见 §10.3，发现网格/列表断点见 §12.4）；Slint 不再计算列数，只用 `books-columns` 与可用宽均分卡片/行宽并渲染当前行。窗口跨断点或切换网格/列表时 Binder 重算列数；列数变化才重建行模型。

### 书架（`ui/page_ui.slint` / `ui/pages/BookshelfPage.slint`）

- **新增结构**：`ShelfBookRow { row-index: int, items: [ShelfBookItem] }`；`ShelfBookItem` 字段不变（`index/title/author/subtitle/current-chapter/latest-chapter/update-count/cover-url/cover-image/pinned/selected`），`index` 仍为书单全量扁平下标，全部回调（`open-book(int)`、`toggle-select(int)`、`pin-book(int)`、`delete-shelf-book(int)`、`shelf-drag-reorder(int,int)` 等）签名不变。
- **替换属性**：`ShelfUi.books: [ShelfBookItem]` **移除**；新增 `shelf-book-rows: [ShelfBookRow]`、`shelf-book-count: int`（总本数，替代 `books.length`）、`shelf-book-columns: int`（当前卡片/列表视图每行列数，≥1）。视图模式仍由既有 `shelf-show-covers` 决定（`true` 网格卡片、`false` 多列列表），Binder 按 `XY-DESIGN-005 §10.3` 断点与 `shelf-show-covers` 计算列数。
- **列数归属**：同发现书单，Binder 是唯一列数来源；Slint 只按 `shelf-book-columns` 渲染行。窗口跨断点、`shelf-show-covers` 切换由 Binder 重算列数并按需重建/更新行模型。

### 公共约束（性能与投影）

1. **行模型由 Binder 全量拥有**：`ExploreUi.book-rows`/`ShelfUi.shelf-book-rows` 是唯一列表数据源，不再同时维护平铺 `books`（避免双写与重复字符串/Image 克隆）。
2. **增量更新**：行按稳定行键（首项 `detail-key`/`book.id` 或 `row-index` + 行内键列表）与行签名比较；内容/封面变化仅对变化行 `VecModel::set_row_data`，追加页仅对新增行 `push`；只有列数变化、筛选/分组/删除导致行结构变化时才重建行模型。
3. **行项高度**：Slint `ListView` 无 `spacing` 属性，行距通过行项内部留白（行项高度 = 行高 + 行距，卡片/行内容按视觉尺寸绘制在行项顶部/内边距内）实现，视觉与 `XY-DESIGN-005 §10.3/§12.4` 一致。
4. **封面到达**：`ExploreBookItem.cover-image`/`ShelfBookItem.cover-image` 仍在行内元素；封面完成只更新包含该书的行（`set_row_data`），不整表重设；行未变化时不触碰模型。
5. **空态/状态/分页标签**：`books-count == 0` 判空；`books-status/message/has-more/loading-more/page-label` 等标量属性保持原语义，仅写属性不重建模型。
6. **不改项**：不新增/改名 Route、Overlay、页面 ID、global、业务回调签名；不改 `xy-reader-app` 业务状态、数据库 schema、缓存目录与依赖；不新增 Slint 全局。

## 2.14 搜索/换源/书源校验会话契约（2026-12-31，`XY-ADR-0020`、`XY-PLAN-030` Phase 0/1/2/3/4 已实现）

> 状态：Phase 0 契约已落 `xy-reader-model`/`xy-reader-source`（`XY-IMPL-087`）；Phase 1 引擎会话调度、软截止/取消状态机、有界结果队列与超时诊断已落 `xy-reader-source`（`XY-IMPL-090`）；Phase 2 App `SearchSession`/Native 会话/桌面搜索 lane 与投影已落 `xy-reader-app`/`reader-desktop`（`XY-IMPL-091`）。Phase 5 线程池/共享 runtime/DB 只读池/JS 池/日志/下载/sidecar 基线已落（`XY-IMPL-094`）；Phase 6（观测、测试矩阵、压测冻结）仍待实施；目标参数与未验项不表示已经运行达标。无新 `Route`/Overlay/页面 ID/global/schema/依赖。

### 2.14.1 共享只读契约（`xy-reader-model::search`）

- **`SearchSessionPhase`**（serde `snake_case`）：`Running | Draining | Paused | Stopped | Completed`，默认 `Running`；合法迁移遵循 `XY-ADR-0020 §3.4`，`Stopped`/`Completed` 为终态，`Paused` 仅允许继续为 `Running` 或停止为 `Stopped`。
- **`SearchRound`**（serde `snake_case`）：`First | Second`，默认 `First`；换源首轮全量源、第二轮仅 deferred 源。
- **`SearchTimeoutStage`**（serde `snake_case`）：`Connect | Read | Call | SourceBudget | Js | Webview`，`as_str()` 返回稳定小写诊断值；`phase` 诊断复用既有 `SourceFailure.stage`（`search/explore/detail/toc/content/...`），不新增重复字段。
- **`SearchProgressSnapshot`**：字段 `phase/scanned/active/pending/success/failed/timeout/cancelled/deferred/round2_scanned/round2_total/total_sources`，均为 `usize`（`phase` 除外），全部 `#[serde(default)]`；由引擎独立原子计数生成，不依赖结果队列是否满。Phase 1 保证计数口径：`scanned` 含成功/失败/超时（不含用户取消），暂停与用户取消独立计数。
- **`SearchResumeState`**：`remaining_source_keys: Vec<String>`、`deferred_source_keys: Vec<String>`、`round: SearchRound`、`query: String`；由 App 会话持有并回传端口，不向 UI 暴露 `BookSource`。
- **`SearchEvent`**（serde 内部标签 `type`，`snake_case`）：`result { item }`、`source_finished { source_key, succeeded, result_count, failure? }`、`progress { snapshot }`、`phase_changed { phase, resume? }`、`final { result, snapshot, resume? }`。结果事件按条立即上报，不等待 120ms 固定合批窗口；队列满时可合并/丢弃结果数据但不得丢失进度计数（Phase 1 落地）。
- **`SearchSessionOutcome`**：一次会话调用返回 `result: SearchBooksResult`、`snapshot: SearchProgressSnapshot`、`resume: Option<SearchResumeState>`；`Completed` 时 `resume=None`。默认 `completed(result, total_sources)` 供端口兼容实现复用。

### 2.14.2 `BookDiscoveryPort` 会话方法

```rust
fn search_books_session(
    &self,
    query: &str,
    ctx: &SourceRequestContext,
    resume: Option<&SearchResumeState>,
    on_event: &(dyn Fn(SearchEvent) + Send + Sync),
) -> Result<SearchSessionOutcome, ReadingError>;
```

- 新增方法带默认实现：调用旧 `search_books_streaming`，把批次结果转换为 `SearchEvent::Result` 与 `SearchEvent::Progress`，结束时上报 `PhaseChanged(Completed)` 与 `Final`，返回 `Completed` outcome；默认实现忽略 `resume`（旧实现无暂停/继续能力，按完整搜索执行）。
- 旧 `search_books`/`search_books_streaming` 签名不变；既有端口实现与测试夹具无需改动。Phase 1 先落引擎侧 `SourceEngine::search_session` 与 `SyncSource::search_session`（见 §2.14.7）；Phase 2 已由 `NativeBookDiscovery`（桌面组合根与 test-support 两份）覆盖为真会话实现，`CompositeBookDiscovery` 按真实源/夹具路由转发 `search_books_session`，不再经默认实现回落到旧同步 `search_books`。

### 2.14.3 `SourceFailure` 诊断扩展（向后兼容）

- 新增字段（均 `#[serde(default)]`）：`timeout_stage: Option<SearchTimeoutStage>`、`elapsed_ms: Option<u64>`、`rule_fragment: Option<String>`（最多 512 字符，`MAX_RULE_FRAGMENT_CHARS`）。
- 新增 builder：`with_timeout_stage`、`with_elapsed_ms`、`with_rule_fragment`；旧构造函数默认三字段为 `None`，旧 JSON 缺字段可正常反序列化。
- 用户取消使用 `kind=Cancelled`、`retryable=false`、`timed_out=false`，不记超时；软截止暂停不计失败；单源预算耗尽才记 `Timeout` 并标注 `timeout_stage=SourceBudget`（Phase 1 接线）。
- 诊断字段不得包含 Cookie、Token、正文全文；`rule_fragment` 仅规则片段。

### 2.14.4 源引擎策略与超时预算边界（`xy-reader-source::{policy,deadline}`，Phase 0 纯函数）

- `policy`：`desktop_concurrency(N)` = N(1～4) / 8(5～16) / 12(17～64) / 16(65～200) / 24(201+)；`low_memory_concurrency(N)` = N(1～4) / 6(5～16) / 8(17～64) / 12(65+)；`effective_search_concurrency` 取 `min(档位, N, 可用搜索网络配额, 设备上限)`（N=0、配额=0 或设备上限=0 时返回 0）。
- 冻结常量：搜索 `SEARCH_CONCURRENCY_MAX=24`、`SEARCH_HOST_GATE=5`；校验 `CHECK_DESKTOP_CONCURRENCY=8`、`CHECK_LOW_MEMORY_CONCURRENCY=4`、`CHECK_CONCURRENCY_MAX=16`、`CHECK_HOST_GATE=2`；下载 `DOWNLOAD_CONCURRENCY_MAX=4`、`DOWNLOAD_HOST_GATE=1`、`DOWNLOAD_TOKEN_BUCKET_MS=(300,500)`；全局网络 64、交互保底 16、搜索网络 24；HTTP 15/15/60/60s、WebView 10s、JS 默认 3s 且 `clamp_js_timeout_ms` 钳制 3～8s；普通搜索 60s、换源首轮 15s/第二轮 25s、校验 180s。
- Phase 1 接线（`xy-reader-source::scheduler`）：新增 `RequestClass::{Search, Check, Download, Interactive}`；`SchedulerConfig::search_host_gate()` 取 `min(max_requests_per_host, 5)`（桌面配置 32 实际映射 5，测试显式 1 仍为 1）；每 host 门按类别为 Search 5 / Check 2 / Download 1 / Interactive 原值；`ScheduledFetcher` 非交互全局门为 `64−16=48`，交互全局门 64。`EngineConfig` 新增 `low_memory: bool`（默认 `false`，`low_memory()` 置 `true`）。
- 待压测冻结候选值（保持待冻结，不写达标）：搜索软截止 120s、换源 60s/30s、校验 600s、候选补齐并发 8/单源 30s、结果队列默认候选 256（上限候选 512）、源数提示阈值 1000。
- `TimeoutBudget { source_budget_ms, elapsed_ms }`：`remaining_ms` 饱和减；`effective_ms(inner)` = 源剩余预算耗尽→0，内层 `inner==0`（无内层覆盖）→源剩余，否则 `min(源剩余, inner)`；`exhaustion_stage(inner)` 仅在源预算耗尽时归 `SourceBudget`，否则保留内层阶段；`has_remaining_after_stage` 判定阶段超时后预算是否仍有余量。纯计算不读时钟，供 Phase 1 接线。

### 2.14.5 UI 契约边界（未改 `XY-ARCH-008` 页面结构）

- Phase 0 不新增/修改 Slint 属性、回调、页面或 Overlay；`XY-ARCH-008` 页面结构不变。
- Phase 2 搜索页契约（不新增 Route/Overlay/global）：`SearchState` 新增 `Draining { items, snapshot } / Paused { items, snapshot } / Stopped { items, snapshot }`，仍在 `xy-reader-app` 持有权威会话；桌面 `SearchUi` 新增 `continue-search()`、`stop-search()` 两个回调，`SearchPage` 在状态条显示继续/停止按钮，`search-state` 新增 `draining/paused/stopped`，`app.slint=752 ≤760`。状态文案显示已扫描/总源/在途/待搜索/deferred/结果数；运行超过 15s 仅追加进度提示（不改超时，不自动停止）；停止回调立即投影 `stopped` 并取消会话令牌。Binder 只读快照与格式化，不复制状态机、不推进轮次。
- Phase 3 换源页契约（不新增 Route/Overlay/global）：`ReaderUi` 新增 `switch-session-running`、`switch-session-paused` 属性与 `continue-switch-search()`、`stop-switch-search()` 回调；`ReaderPage` 在换源状态条显示“继续/停止”按钮，运行中按钮禁用继续、暂停时显示继续；状态条按轮次格式化“首轮已扫描 X/N，在途 Z，待搜索 Y，deferred D”与“第二轮已重试 W/D”；候选行未补齐时标注“详情待补齐”。业务状态机、轮次、deferred、补齐去重与取消令牌全部归 `xy-reader-app::BookSwitchSession`；桌面仅投影只读 `BookSwitchProgress` 与合并行模型；`app.slint=756 ≤760`。
- Phase 4 需要新增书源管理投影与回调时，先按本节契约更新 `XY-SPEC-003 §2.13/§2.14` 与 `XY-IMPL-*`，再改桌面 Binder。

### 2.14.6 验收与证据边界

- Phase 0 验证：`xy-reader-model --lib` 单元测试（含旧 JSON 兼容、快照默认值、serde 命名）与 `xy-reader-source --lib` 的 `policy`/`deadline` 单测；命令与数量见 `XY-IMPL-087`；完整工作区/桌面/门禁由 GitHub Actions `ci.yml` 负责，不把本地轻量测试写成全量通过。
- Phase 1 验证：`xy-reader-model --lib` 41 passed、`xy-reader-source --lib` 17 passed、集成测试 `tests/search_session_phase1.rs` 7 passed（首结果即时性与输入序、软截止 Draining/Paused/继续、用户停止快速返回且不记健康失败、超时诊断与队列容量为 1 时计数守恒、旧 shim 硬超时部分结果、JS 超时映射、Search 5/Check 2/Download 1 host gate）；命令、GitHub Actions 结果与未验项见 `XY-IMPL-090` 与 `docs/test/evidence/adr0020/phase1_verification.md`。
- Phase 2 验证：`xy-reader-app --lib` 47 passed（含新增会话测试 5 项：暂停继续单次防连点、停止终态拒绝继续与取消令牌、新搜索替换取消旧会话、Draining 投影、令牌可用性）；`xy-reader-source` 全量 40 passed 回归；本地 `cargo check -p xy-reader-app --lib` 0 warning、桌面 `cargo check` 通过（仅保留既有 `cover_memory` 死代码 warning）、`engine_gate` 0/0、`ui_gate` 752/0/0；桌面 GUI 真机/Xvfb 验证尚未执行；GitHub Actions run `52915562478`（`ci.yml` #104，commit `d7e7d84`）：success（8m 2s，`fmt-test-gates` 7m 57s）。详见 `XY-IMPL-091` 与 `docs/test/evidence/adr0020/phase2_verification.md`。
- Phase 3 验证：`xy-reader-app --lib` 53 passed（新增换源 Phase 3 测试 6 项：即时候选/deferred 不混入首轮计数、暂停继续防连点与停止后不可继续、首轮超时自动第二轮且顺序为 deferred、补齐成功按 `detail_key` 合并并剔除当前书、补齐失败不重试保留待补齐、无正文章节与取消中止）；`xy-reader-source` 全量回归通过；桌面 `cargo check` 通过；`engine_gate` 0/0、`ui_gate` `app.slint=756` 0/0；新增 `apps/reader-desktop/src/switch_enrich.rs` 固定 8 线程共用许可池（补齐与校验共用，队列 32/结果 256）、`bindings/book_switch/session.rs` 与 `bindings/switch_lane.rs` 拆分。GitHub Actions 结果、Xvfb/Windows 真机 GUI 未验项见 `XY-IMPL-092` 与 `docs/test/evidence/adr0020/phase3_verification.md`。

### 2.14.7 Phase 1 引擎会话入口与状态机（`xy-reader-source`，2026-12-31 实现）

- **会话选项 `SearchSessionOptions`**：`page/fallback_keys/explore_fallback/timeout_ms/soft_deadline_ms/max_concurrency/result_queue_capacity/round/deferred_source_keys/round2_scanned/round2_total`；默认 `soft_deadline_ms=Some(120_000)`（待压测冻结候选，不是达标值）、`timeout_ms=None`（使用 60s 单源策略值）、并发生效值按策略计算；旧 `search_batch` shim 显式 `soft_deadline_ms=None`、`timeout_ms=Some(旧选项)` 以保持旧 API 语义。
- **引擎入口 `SourceEngine::search_session`**：`async fn search_session(self: &Arc<Self>, sources: &[BookSource], query: &str, options: &SearchSessionOptions, resume: Option<&SearchResumeState>, cancel: &SourceCancel, on_event: &(dyn Fn(SearchEvent) + Send + Sync)) -> SearchSessionOutcome`；由固定 `C_eff` 个异步 worker 从共享队列取源，`worker_count = effective_search_concurrency(N, 24, max_concurrency_or_24, config.low_memory).max(1)`（N>0 时）。`SyncSource::search_session(..., ctx, resume, on_event)` 为同步兼容入口，内部由该实例 runtime `block_on` 调用；共享 runtime 改造仍归 Phase 5。
- **状态机与恢复语义**：
  - `Running → Draining`：软截止到点调用 `queue.stop_dispatch()`，停止派发新源、在途继续、不补位；发 `PhaseChanged(Draining, resume=None)`；在途归零后进入 `Paused`，`snapshot.active=0`，算出 `SearchResumeState { remaining_source_keys, deferred_source_keys, round, query }`，`resume=Some(...)`。
  - `Paused`：本次 `search_session` 已返回、`block_on` 结束、搜索 lane/线程可释放；调用方继续时把 `resume` 传回 `search_session`，按 `remaining_source_keys` 顺序筛选源（若 `round=Second` 且 remaining 为空则取 deferred keys）。Phase 1 不自动跨轮；换源两轮/deferred 自动切换归 Phase 3，`round2_*` 仅初始化与上报。
  - 用户取消（`cancel` 或根 `AppScope` 取消）：立即取消会话子令牌，`block_on`/worker 与 `wait_cancelled` 竞争，不等阻塞 HTTP；取消令牌、join worker、`cancel_pending()` 把 pending 计入 `cancelled`，进入 `Stopped` 终态且 `resume=None`，返回 `Ok(SearchSessionOutcome{phase:Stopped})`（不是 `Err`）；`Stopped` 不可继续，重搜需新会话。
  - 正常完成：`Completed` 终态，`resume=None`。
  - 所有结束路径均上报最终 `PhaseChanged`，必要时补 `Progress`，并上报一次 `Final`（`Paused` 时 `Final.resume=Some`，其余 `None`）。
- **事件与计数**：worker 每源成功后先上报每条 `SearchEvent::Result`，再上报 `SourceFinished`；协调器同步 drain 事件到回调，快照变化才发 `Progress`。`SearchEventQueue` 有界容量只计 `Result`，满时先按 `detail_key` 或 `source_key` 合并同源，否则淘汰最旧 Result 并累计 `merged_count/evicted_count`；控制事件不占容量且保留。`SessionCounters` 为独立原子变量：`scanned` 含成功/失败/超时、不含用户取消；`pending` 在停止时转入 `cancelled`，保持总数守恒；`FailureRing` 保存失败明细环形缓冲（256）。
- **取消监听可注销 API（`xy-reader-model::scope` 等）**：`SourceCancel::on_cancel_handle` 返回 `CancelListenerHandle`，Drop 时注销监听；`SourceCancel::child_handle` 创建子令牌并返回可见句柄；`ScopedCancel::new(&scope, cancel)` 在根 `AppScope` 取消或用户取消任一触发时取消本会话令牌，Drop 自动注销两个监听器。旧 `on_cancel` 保持兼容，监听器随令牌存活到 cancel/Drop。
- **结果聚合**：按 `input_index` 排序、按 `dedupe_key` 去重；`Completed`/`Paused` 保留所有失败（含传输层返回的源级 `Cancelled` 失败以兼容旧行为），`ParentCancel`/`HardTimeout` 排除 `Cancelled` 失败；`SourceFinished` 事件仍携带取消 failure。源过滤沿用旧语义：disabled 跳过、非文本立即 Unsupported failure、`fixture://` 跳过；fresh 按 `priority_order(JobKind::Search)` 排队，resume 按 key 顺序。
- **超时诊断映射**：`map_http_failure` 的 Timeout 若 message 含 `connect_timeout`/`connect timeout` 归 `timeout_stage=Connect`，否则 `Call`；`map_rule_error` 的 `RuleErrorCause::Timeout` 在含 webview/browser/浏览器 时归 `Webview`，否则 `Js`，并填 `rule_fragment`；`fetch_spec` 外层超时归 `Call`；runner 在单源预算耗尽时归 `SourceBudget`，并补齐 `elapsed_ms`。用户取消/暂停不计源健康失败（`HealthInput::exempt`）。
- **旧 `search_batch` 兼容 shim**：保留 `SearchBatchOptions`/`SourceRunResult`/`SearchBatchUpdate`/`SearchBatchOutcome` 字段与 `search_batch_with_updates` 入口；`overall_timeout_ms` 映射内部硬超时，硬超时返回 `Ok` 部分结果并过滤被取消的 run；父取消映射 `Err(cancelled_failure(...))`；旧 120ms 固定定时器移除，按 `batch_max_items`/`SourceFinished` 合批并保证一次 `final_batch=true`。

### 2.14.8 Phase 2 应用层搜索会话与桌面搜索 lane（`XY-IMPL-091`，2026-12-31 实现）

- **App 会话 `SearchSession` / `SearchSessionTask`（`xy-reader-app::features::search::session`）**：持有 `query/phase/snapshot/items/failures/resume/cancel/discard_events`；`SearchSessionPhase` 迁移与引擎事件按 `apply_event` 更新；结果按 `detail_key` 去重；`begin_continue` 仅在 `Paused` 且存在 `resume` 时返回任务并立即切 `Running`，重复调用返回 `None`（防连点）；`stop()` 立即取消 `SourceCancel`、清空 `resume`、把 `pending` 计入 `cancelled` 并置 `Stopped`（`discard_events=true` 丢弃后续事件）；`cancel_for_replace()` 用于新搜索/关闭/清空时取消旧令牌。任务携带 `SearchBooks`、查询、可选 `SearchResumeState` 与取消令牌，经 `BookDiscoveryPort::search_books_session` 运行。
- **`BookSearchFeature` 会话方法**：`prepare_search_session` 取消并替换旧会话后返回任务；`continue_search`、`apply_search_event`、`apply_search_error`、`stop_search`、`cancel_search_session`、`session()`；`SearchState` 投影新增 `Draining/Paused/Stopped`，`Completed` 复用既有 `Ready/Partial/Empty/Error` 判定；旧 `prepare_search*/apply_search_progress/apply_search_result/search` 保留兼容。
- **Native 真会话**：桌面 `composition/native_source/discovery.rs` 与 `test_support/native_source/discovery.rs` 覆盖 `search_books_session`，向 `SyncSource::search_session` 传全部启用文本书源与默认 `SearchSessionOptions`（软截止 120s 候选、单源 60s 策略值），会话事件/最终结果按源补齐 `source_name`；`search_books` 旧入口同步改为单源 60s、无 15s 总硬超时（不再 `.min(8_000)`/`Some(15_000)`）。`SyncSource::search_session` 仅在 `ctx.timeout_ms > 0` 时覆盖选项超时，`ctx.timeout_ms == 0` 保留策略默认 60s。`CompositeBookDiscovery` 转发会话方法。
- **桌面搜索 lane（`apps/reader-desktop/src/search_lane.rs`）**：1 个专用线程 `xy-search-lane`；任务队列容量 2、事件队列容量 256（满时阻塞 lane 等待 UI 16ms drain，不建临时线程、不丢控制事件）；lane 串行执行 `SearchSessionTask::run`，Paused 时调用返回、线程回到待命，继续由 UI 重新提交；适配器 `Err` 以 `SearchLaneEvent::Failed` 上报。`AppState` 持有 `search_lane/search_events/search_started_at`，移除旧 `search_cancel` 字段。
- **桌面投影/回调**：`execute_search` 通过 `prepare_search_session` + lane 提交；`continue_search`/`stop_search` 回调绑定 `SearchUi`；`apply_search_lane_events` 在 16ms 轮询中 drain 当前代次事件，先全部应用再单次 `refresh_search_projection`；旧代次事件丢弃；停止立即刷新为 `stopped`。`SearchPage` 状态条按 `Draining/Paused/Stopped` 显示计数与继续/停止按钮，运行 ≥15s 追加进度提示。
- **未实施边界**：换源两轮/deferred 自动切换与候选补齐（Phase 3）；书源批量校验（Phase 4）；共享 engine runtime/线程池/DB/JS/日志基线（Phase 5）；压测冻结与 GUI 真机/Xvfb 验收（Phase 6）。`SyncSource::search_session` 仍由实例 runtime `block_on`；桌面搜索 lane 尚未有 Xvfb/Windows 真机结果，不写成已通过。


### 2.14.9 Phase 3 换源两轮、候选择优补齐与共用许可池（`XY-IMPL-092`，2026-12-31 实现）

- **模型层**：`SearchSessionLimits` 增加 `round`、`deferred_source_keys`、`round2_scanned`、`round2_total`（均 `serde(default)`）；`BookDiscoveryPort` 增加 `search_books_session_with_limits(query, ctx, resume, limits, on_event)` 默认退化为旧 `search_books_session`；`SourceSwitchCandidate` 增加 `detail_pending: bool`（旧同步路径填 `false`）。
- **App 换源会话**：`BookSwitchRunLimits` 默认首轮 15s/60s 软截止、第二轮 25s/30s、补齐 30s；`BookSwitchSearchTask` 首轮完成后从 `result.failures` 收集超时源生成 deferred，发出 `RoundChanged{Second,deferred_source_keys}` 后自动以 `SearchResumeState{remaining_source_keys: [], deferred_source_keys, round: Second}` 跑第二轮，最多重试一次；Paused/Stopped/Completed 直接结束当前任务。`BookSwitchSession` 持有轮次、阶段、恢复态、取消令牌、候选（按 `detail_key` 去重即时加入并标 `detail_pending=true`）、已派发/失败补齐集合与分轮快照；`begin_continue` 仅 Paused 且存在 resume 生效并立即切 Running（防连点）；`stop` 取消令牌进入 Stopped 且丢弃后续事件，之后不可继续；`peek_enrichment_task` 按候选顺序选取前部/可见候选，失败不重试、成功按 `detail_key` 合并并剔除当前书源+URL；`progress()` 输出分轮快照、deferred、待补齐/失败数与 `resume_available`。
- **App 补齐任务**：`BookSwitchEnrichTask` 在 30s 总预算内调 `load_book_detail`，目录为空时 `fetch_chapters`，统计非卷章节；0 章返回 `InvalidInput("目标书源没有可阅读章节，暂不可用")`；任务前后检查取消令牌，取消返回 `SourceFailed(Cancelled)`。
- **桌面共用许可池**：`apps/reader-desktop/src/switch_enrich.rs` 固定 8 个 OS 线程（`xy-switch-enrich-0..7`），任务队列 32、结果队列 256，`SwitchJob::{Enrich,Verify}` 共用；队列满 `try_send` 拒绝，由下一帧重试不丢任务；补齐与 `verify_runner` 均经该池，不占搜索 lane。
- **桌面搜索/换源共用 lane**：`search_lane.rs` 的 `SearchLaneKind::{Search,Switch}` 与 `SearchLaneEvent::{Event,SwitchEvent,Failed}` 共用单专用线程和容量（任务 2/事件 256）；`bindings/switch_lane.rs` 负责按 kind 路由事件、按代次过滤并刷新投影；`bindings/book_switch/session.rs` 负责继续/停止、补齐提交与结果合并；补齐结果与状态变化在候选键顺序不变时复用 `AppState.switch_candidate_model` 并用 `VecModel::set_row_data` 按行合并，仅在过滤/顺序变化时重建模型。
- **约束与兼容**：旧同步 `load_candidates`/`FindBookSourceCandidates`/`verify_runner` 兼容入口保留；无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；新增源码文件均 ≤400 行；`app.slint=756 ≤760`；换源 60/30s、补齐 8/30s、队列 256/512 仍为待压测冻结候选，不写成达标。


---

### 2.14.10 Phase 4 书源批量校验（`XY-IMPL-093`，2026-12-31 实现）

- **模型层（`xy-reader-model::search::source_check`）**：
  - `SourceCheckStage`（serde `snake_case`）：`Static | Search | Explore | Detail | Toc | Content`；`as_str()` 返回稳定小写值。
  - `SourceCheckStatus`：`Passed | Failed | Cancelled`；`SourceCheckStageResult { stage, passed, skipped, elapsed_ms, timeout_stage?, message? }`。
  - `SourceCheckResult { source_key, source_id, name, status, failed_stage?, timeout_stage?, elapsed_ms, message?, rule_fragment?, chapters_checked, stages[] }`；仅 `Passed` 表示静态、搜索/发现入口与详情→目录→首章正文均探测通过；`message`/`rule_fragment` 截断且不保存正文、Cookie、Token。
  - `SourceCheckProgressSnapshot { phase, scanned, passed, failed, cancelled, active, pending, total }`（全部 `serde(default)`）；由引擎独立原子计数生成，不依赖结果队列。`phase` 复用 `SearchSessionPhase`。
  - `SourceCheckResumeState { remaining_source_keys, scanned, passed, failed, cancelled, total }`：软截止暂停后由 App 持有并回传，不向 UI 暴露 `BookSource`；`SourceCheckSessionLimits { timeout_ms?, soft_deadline_ms?, max_concurrency? }`；`SourceCheckOutcome { results, snapshot, resume? }`。
  - `SourceCheckEvent`：`Progress { snapshot }`、`Result { result }`、`PhaseChanged { phase, resume? }`、`Final { outcome }`；每完成一源立即上报，`Final` 携带最终结果/快照/恢复态。
- **端口（`search/ports/source_check_port.rs`）**：`BookSourceCheckPort::check_sources_session(&self, sources, ctx, resume, limits, on_event) -> Result<SourceCheckOutcome, ReadingError>`；同步桥会话入口，不要求实现方新建 runtime/线程池。
- **引擎调度（`xy-reader-source::{check_batch,check_source}`）**：
  - `SourceEngine::check_sources_session` 在既有 runtime 上以 `JoinSet` 按 `policy::effective_check_concurrency(N, CHECK_DESKTOP_CONCURRENCY=8, low_memory)` 派发（`CHECK_LOW_MEMORY_CONCURRENCY=4`、`CHECK_CONCURRENCY_MAX=16`，取 `min(档位, N)`），不建池。
  - 单源 180s 共享预算覆盖静态→搜索→发现（若启用）→详情（含目录）→首章正文；搜索使用探针词 `"我"`，从 `detail_key` 解码书 URL；详情/正文使用既有管线与缓存。静态预检失败不触网；阶段失败映射 `failed_stage`/`timeout_stage` 与截断消息/规则片段。
  - 状态机复用 `SearchSessionPhase`：软截止到点 `Running→Draining`（不派发新源、在途继续、不补位），在途完成后 `Paused` 仅返回未开始源 `remaining_source_keys`；父/用户取消 `Stopped` 且不可继续，未派发计入 `cancelled`；正常完成 `Completed` 保留全部结果（含失败）。
  - 网络隔离：`SourceEngine` 新增 `check_http`（`scheduled_fetcher_for(RequestClass::Check, raw_http)`，每 host gate 2），`pipeline/fetch.rs` 以 `tokio::task_local! FETCH_CLASS` + `with_check_fetch_class` 在 `fetch_spec` 选择 `http_for(class)`；直连阶段探测走 Check 门，JS 内 `java.ajax` 仍走既有共享 JS/http 池（该边界留待 Phase 5 统一，不写成已隔离）。
- **App 层**：`library/usecases/check_book_sources.rs` 新增 `CheckBookSources`；`features/source/check.rs` 新增 `SourceCheckLimits`（默认 `180_000`/`600_000` 待压测冻结候选）、`SourceCheckTask::run`、`SourceCheckFeature`（`start/continue_check/retry_failed/stop/apply_event/apply_error/task_rejected/snapshot/result_for`）；单会话状态机仅 `Paused` 可继续且继续立即切 `Running` 防连点，`Stopped` 不可继续，重新开始取消/替换旧会话；`retry_failed` 仅重试 `Failed` 项、保留通过/取消项、运行中返回 `None`，沿用原会话 `limits`；`result_for(source_key)` 供只读投影。`verify_book_source_candidate.rs` 新增 `verify_source_with_check(port, source, limits)`，失败仅暴露阶段中文名，不泄漏 URL/规则。
- **桌面 Binder/UI（不新增 Route/Overlay/页面 ID/global）**：新增专用 1 OS 线程 `source_check_lane.rs`（`xy-source-check-lane`，job 队列 2、事件队列 256，提交 `SourceCheckTask`）；`bindings/source_check.rs` 注册并实现 `check-all-sources()`、`continue-source-check()`、`stop-source-check()`、`retry-failed-sources()`，`recheck-source()` 覆盖为真实单源校验；`SearchUi` 属性 `source-check-summary/source-check-can-continue/source-check-can-stop/source-check-can-retry`，`SourcePage` 页头新增“校验全部”按钮与状态条（按状态显示继续/停止/重试失败项）。`source_projection.rs` 的 `source_state_text(enabled, check)` 投影“已启用 · 校验通过/校验失败（阶段）/已取消校验”；`bindings/source.rs` 读取 `host.source_check().result_for(...)`，行键顺序不变时用 `VecModel::set_row_data` 按行合并，顺序变化才重建模型。`app.slint` 不变（756 ≤760）。
- **兼容与约束**：无新依赖/`Cargo.lock`/schema/迁移；旧 `verify_book_source_candidate` 入口保留；`SourceCheckLimits` 180s/600s、并发 8/4/16、Check host gate 2 均为待压测冻结候选，不写成已达标；校验默认在 Phase 5 前仍由桌面专用 lane 线程承载，共享 runtime 化归 Phase 5。

### 2.14.11 Phase 4 验收边界

- 本地验证：`xy-reader-model --lib` 41 passed；`xy-reader-source` 全量通过（新增 `tests/source_check_batch.rs` 6 项：回环源按序通过全阶段、失败隔离并记录失败阶段、软截止暂停与继续只跑剩余源、取消停止保留部分进度、独立 host gate 2 峰值 ≤2、无网络入口静态预检失败）；`xy-reader-app --lib` 59 passed（含校验会话状态机/只重试失败/防连点/停止终态/`verify_source_with_check`）；桌面 `cargo check` 通过；`engine_gate` 0/0、`ui_gate` 756/0/0；`git diff --check` 通过。
- 未执行：桌面 Xvfb/Windows 真机 GUI 交互、真实外网大批量校验/600s 软截止压测、JS 内 HTTP 走 Check 门；详见 `XY-IMPL-093` 与 `docs/test/evidence/adr0020/phase4_verification.md`。

---

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 0，`XY-IMPL-087`）

- 升版 v1.6：新增 §2.14 搜索/换源/书源校验会话契约；`SourceFailure` 增加 `timeout_stage`/`elapsed_ms`/`rule_fragment`（serde 默认值兼容）；`BookDiscoveryPort::search_books_session` 默认退化为旧流式接口；登记 `policy`/`deadline` 纯函数边界与待压测冻结项。
- 无新 Route/Overlay/页面/global/schema/依赖；Phase 1～6 尚未实施，目标态参数保持待冻结标注。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 1，`XY-IMPL-090`）

- 升版 v1.7：新增 §2.14.7，记录 `SearchSessionOptions`、`SourceEngine::search_session`、`SyncSource::search_session`、Draining/Paused/Stopped 状态机、立即事件与有界结果队列/原子计数、`CancelListenerHandle`/`ScopedCancel`、超时诊断映射与旧 `search_batch` 兼容 shim；修正 §2.14.2 中 Phase 1 接线归属（`NativeBookDiscovery` 归 Phase 2）。
- §2.14.4 补充请求类别 host gate 与全局门；v1.6 移入 `docs/archive/spec/` 并登记。无新 Route/Overlay/页面/global/schema/依赖；待压测项保持候选，Phase 2～6 仍未实施。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 2，`XY-IMPL-091`）

- 升版 v1.8：新增 §2.14.8 Phase 2 App `SearchSession`/`NativeBookDiscovery` 真会话/桌面搜索 lane 与搜索页投影；§2.14.2 更新 Native/Composite 真会话接线；§2.14.5 增补 `SearchUi` 两个回调与 `SearchState` 三种投影态；§2.14.6 增补 Phase 2 本地验证与未验项。
- v1.7 移入 `docs/archive/spec/` 并登记；无新 Route/Overlay/页面 ID/global/schema/依赖；Phase 3～6 仍未实施，待压测项保持候选。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 3，`XY-IMPL-092`）

- 升版 v1.9：新增 §2.14.9，记录换源两轮/deferred/补齐任务/桌面共用 8 线程许可池/换源会话投影与按行合并；§2.14.5 增补 `ReaderUi` 会话属性与继续/停止回调、`ReaderPage` 按钮与“详情待补齐”标注；§2.14.6 增补 Phase 3 验证；v1.8 移入 `docs/archive/spec/` 并登记。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；Phase 4～6 仍未实施，待压测项保持候选。



### 2.15 Phase 5 线程池、共享 runtime、DB 与协调基线（`XY-IMPL-094`，2026-12-31 实现）

- **UI 任务池（`apps/reader-desktop/src/async_tasks.rs`）**：桌面 4 / 低配 2 worker（`XINGYUE_LOW_MEMORY=1/true` 降档）；总队列 128 = 交互 32 + 后台 96；worker 优先消费交互队列，`spawn` 默认后台、`spawn_interactive` 用于首屏/详情/阅读内搜索等交互优先任务；池满或池关闭返回 `false`，移除 `xy-ui-task-overflow` 临时线程；结果队列 256 与 16ms `drain` 不变。
- **共享引擎 runtime（`xy-reader-source::runtime`）**：`EngineRuntime` 单实例按 `EngineConfig.low_memory` 创建（桌面 2 / 低配 1，硬上限 4，线程名 `xy-engine-rt`），`SourceEngine::shared_runtime()` 首次按需创建并缓存；`SyncSource::new` 复用之，不再为每个同步桥自建 runtime；drop 时 `shutdown_timeout(500ms)`。桌面装配用 `XINGYUE_LOW_MEMORY` 同步设置 `EngineConfig.low_memory`/`cpu_workers`（4/2）。
- **SQLite 读写分离（`xy-reader-store::database`）**：`SqliteReaderStore` 保留单写 `Mutex<Connection>`，文件库另开只读连接池（桌面 2 / 低配 1；`PRAGMA query_only=ON` + WAL 读快照，内存库回退写连接），`lock_read()` 轮询只读连接；书/章节/进度/设置/规则/源/订阅/缓存/统计/备份导出等只读查询改走 `lock_read()`，写事务仍串行走 `lock()`；无 schema/迁移变更。
- **JS/词典池（`xy-reader-js::pool`、桌面 `dictionary_router.rs`）**：通用 `JsPoolConfig::for_low_memory` 桌面 4 / 低配 2；词典 JS 独立池桌面 2 / 低配 1，`timeout_ms=250`（`DICTIONARY_JS_WAIT_MS`，落在 200～300ms 窗口）；`CompositeDictionaryExecutor` 保留最近 64 条成功结果，真实执行超时/失败时回退缓存命中，无缓存仍返回错误。
- **日志线程（`xy-reader-platform::logging`）**：进程级唯一 `BoundedLog`，线程 `xy-log`、队列 1024、级别 Trace..Error；队列满先丢最低优先级 trace→debug→info，仍满则丢弃本条，调用方只做非阻塞入队；桌面 `main` 在数据根下 `logs/xingyue.log` 启动全局 logger，原有 `eprintln!` 技术日志迁移为 `log_warn!`（经 `composition/logging` 壳层转出，shell 不直接依赖平台）。
- **下载/更新协调（`xy-reader-platform::download`）**：`DownloadCoordinator` 专用线程桌面 2 / 低配 1、队列 64、`submit` 非阻塞满返回 `false`；`DownloadGate` 全局最多 4 个在途、同 host 同时 1 个且两次开始间隔 ≥400ms（per-host 令牌桶 300～500ms），等待响应 `SourceCancel`。字体下载与导入任务从 `bindings/fonts.rs` 拆到 `bindings/font_tasks.rs`，经协调线程提交，不再创建每请求 `xy-font-download`/`xy-font-import` 线程；队列满回显“下载队列已满/后台任务繁忙”并记录失败状态。
- **WebView sidecar（`xy-reader-platform::browser::assist_control`）**：`BrowserAssistControl` 增加共享 `AssistGate`，桌面默认并发 2 / 低配 1（`new_with_limit`），`solve` 获取许可时可取消（25ms 轮询），超限排队不并发启动多余 sidecar。
- **兼容与约束**：无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；`app.slint` 保持 756 ≤760；`engine_gate`/`ui_gate` 0/0；新源码文件 ≤400 行。低配档位统一由 `XINGYUE_LOW_MEMORY=1/true` 控制（UI 池、引擎 runtime、词典/通用 JS 池、DB 只读池、下载协调、sidecar）。

### 2.16 Phase 5 验收边界与未迁项

- 本地验证：`xy-reader-model --lib` 41 passed；`xy-reader-store --lib` 36 passed（新增文件库只读连接池用例）；`xy-reader-js --lib` 1 passed（4/2 worker 档位）；`xy-reader-platform --lib` 32 passed（新增日志 3、下载 4、sidecar gate 1）；`xy-reader-app --lib` 59 passed；`xy-reader-source` 全量通过（lib 21，新增共享 runtime 2 项）；桌面 `cargo check` 通过；`engine_gate` 0/0、`ui_gate` 756/0/0；fmt/`git diff --check` 通过。
- 已知未迁/待验（不写成达标）：搜索 lane 1、书源校验 lane 1、换源补齐池 8 仍为同步桥固定 OS 线程，其内部 `block_on` 共用共享 engine runtime；应用层 DB 调用仍为同步端口调用（由 UI 任务池/桥线程承载，未全面改为 `spawn_blocking`）；章节缓存启动维护仍保留 1 个一次性的启动对账线程；字体导入/下载已走下载协调，其他未来下载/更新入口需沿用同一协调器；低配真实设备/Windows 真机、真实外网压测与队列满载行为未验；180s/600s/8·4·16 等待压测冻结项保持候选。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 4，`XY-IMPL-093`）

- 升版 v2.0：新增 §2.14.10 Phase 4 书源批量校验契约（阶段/结果/进度/恢复/事件模型、`BookSourceCheckPort`、引擎 `check_sources_session` 与单源 180s 共享预算、软截止 600s、并发档位 8/4/16、独立 Check host gate 2、App `SourceCheckFeature`/用例、桌面校验 lane 与只读投影）；新增 §2.14.11 验收边界；§2.14 状态行更新为 Phase 0～4 已实现、Phase 5～6 待实施；v1.9 移入 `docs/archive/spec/` 并登记。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；待压测项保持候选；JS `java.ajax` 的 Check 门隔离边界如实标注，归 Phase 5。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 5，`XY-IMPL-094`）

- 升版 v2.1：新增 §2.15 Phase 5 线程池/共享 runtime/DB 读写分离/JS 池/日志/下载协调/sidecar 并发基线，新增 §2.16 验收边界与未迁项；§2.14 状态行更新为 Phase 0～5 已落、Phase 6 待实施；v2.0 移入 `docs/archive/spec/` 并登记。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；低配统一由 `XINGYUE_LOW_MEMORY` 控制；目标参数与未验项保持候选/未验标注。

### 2.17 Phase 6 异步 HTTP 端口、校验 JS 门与手动暂停契约（`XY-IMPL-096`，2026-12-31 实现）

- **异步 HTTP 端口（P6-01）**：`xy_reader_model::ports::HttpFetcher` 新增 object-safe 方法 `fetch_async<'a>(&'a self, request: &'a JsHttpRequest, cancel: &'a SourceCancel) -> BoxFuture<'a, Result<JsHttpResponse, HttpFailure>>`。默认实现直接委托同步 `fetch`（仅适合内存/测试实现）；`NetHttpFetcher` 覆盖为在自身 runtime 上 spawn 网络任务并用 `tokio::sync::oneshot` 等待，不再占用 OS 阻塞线程；`ScheduledFetcher` 覆盖为按 `RequestClass` 异步申请全局许可与 host gate 后调用内层 `fetch_async`；`pipeline::fetch` 直接 `tokio::time::timeout` await 该端口。同步 `fetch` 保留给 JS `java.ajax`/词典等同步调用；原 `xy-reader-source::blocking` HTTP 阻塞池移除。
- **异步请求门（P6-01）**：`RequestGate` 保留同步 Condvar 路径并新增 `tokio::sync::Notify` 与 `enter_async(&self, cancel: Option<&SourceCancel>) -> Result<Permit, Cancelled>`（取消时 5ms 轮询兜底）；许可 `Drop` 同时唤醒同步/异步等待者。
- **JS 校验请求类别与独立 host gate（P6-05）**：`xy_reader_model::ports::JsRequestClass { Search, Check }`（默认 `Search`，serde snake_case）；`JsEvalRequest` 新增 `#[serde(default)] pub request_class: JsRequestClass`。规则执行 `RuleContext.request_class` 与 `pipeline` 的 `current_js_request_class()` 把当前 `FETCH_CLASS` 透传到 JS 请求；`EnginePorts`/JS worker `Ports` 新增 `check_http: Option<Arc<dyn HttpFetcher>>`，`runtime_eval` 按 `request_class` 选择端口（Check 未注入时回退 `http`，生产桌面必须注入 `ScheduledFetcher(RequestClass::Check)` 实现每 host gate 2）。
- **手动暂停（§4）**：`SourceRequestContext` 与 `SearchSessionOptions` 新增 `pub pause: Option<SourceCancel>`（默认 `None`）。引擎会话循环监听 `pause`：触发后在 `Running` 切 `Draining`、停止派发新源、等待在途收尾后进入 `Paused` 并保留继续所需状态；`SyncSource` 透传 `ctx.pause`；App `SearchSession` 持有 `pause` 令牌与 `paused_by_user` 标记，新增 `pause()`（仅 Running/Draining 可触发一次）与 `BookSearchFeature::pause_search/paused_by_user/continue_search/stop_search` 语义：仅 `Paused` 可继续、重复点击返回 `None`，`Stopped` 为终态不可继续。
- **桌面只读投影与组件拆分**：`SearchUi` 新增 `pause-search` 回调；`SearchPage` 增加随状态变化的 `PaperButton` 主按钮（开始/暂停/暂停中…/继续/重新搜索）并拆出 `ui/components/SearchSessionBar.slint` 承载状态行与独立停止/继续/暂停按钮；`bindings/search` 经 `progress_text(snapshot)` 投影“已扫描 X/N · 在途 Z · 待搜索 Y”及非零成功/失败/超时/取消/deferred/第二轮，`pause_search` 触发后立即刷新只读投影；不新增 Route/Overlay/页面 ID/global。
- **未迁项（不写成达标）**：书源校验 lane 1、换源补齐 8 仍为同步桥固定 OS 线程；应用层 DB 同步端口未全面 `spawn_blocking`；章节缓存启动维护 1 个一次性线程保留；真实外网/低配/长窗口压测与 Xvfb/Windows 真机 GUI 未验。

## 变更记录（2026-12-31，`XY-PLAN-030` Phase 6 收口与 `XY-PLAN-032` §4 实施，`XY-IMPL-096`）

- 升版 v2.2：新增 §2.17 Phase 6 异步 HTTP 端口/异步请求门、JS `JsRequestClass` 与 Check 端口、手动暂停令牌与会话投影、桌面搜索主按钮/状态行只读投影；v2.1 移入 `docs/archive/spec/` 并登记。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；未验项保持未验。

### 2.18 WebView 页面执行端口契约（`XY-ADR-0021`/`XY-PLAN-033 Part B`，2027-01-01）

- **端口位置**：`xy_reader_model::ports::{WebPageFetcher, WebPageRequest, WebPageResponse, WebPageError}`；同步 object-safe trait（由 `xy-reader-source` 在阻塞任务/`spawn_blocking` 中调用，避免阻塞 tokio worker；JS 侧在既有 JS worker 线程调用），`xy-reader-net` 不引用该端口。
- **请求/响应**：
  - `WebPageRequest { url: String, html: String, wait_ms: u64, script: String }`：`url` 与 `html` 至少一个非空；`url` 仅 `http://`/`https://`；`wait_ms` 由调用方钳制到 ≤10s（源剩余预算再取 min）；`script` 为空表示不执行页面脚本；取消由调用方传入 `&SourceCancel`（不放进请求结构克隆）。
  - `WebPageResponse { final_url: String, body: String, script_result: Option<String>, cookies: Vec<(String,String)>, user_agent: String }`：`body` 为渲染后 HTML（≤1,200,000 字节 UTF-8 边界）；`script_result` 为脚本字符串结果；Cookie 仅内存、不落盘/日志。
- **错误**：`WebPageError::{Unsupported(String), Unavailable(String), Cancelled, Timeout, TooLarge, Protocol(String), Failed(String)}`；映射到既有 `SourceFailure`：`Unsupported`/`Unavailable`→`SourceErrorKind::Unsupported`，`Timeout`→`Timeout`+`timeout_stage=webview`，`Cancelled`→`Cancelled`，`TooLarge`/`Protocol`/`Failed`→`Network`/`Parse` 失败摘要（不伪造成功）。
- **sidecar 协议 v2（`XY-ARCH-013 §6`）**：输入新增可选 `html`/`mode`/`script`，输出新增可选 `script_result`；旧 `{url,wait_ms}` 仍按挑战模式工作。平台 `BrowserAssistControl` 同时实现 `ChallengePageSolver` 与 `WebPageFetcher`，共享开关与 2/1 并发门禁，方法/缓存分离。
- **源引擎接入**：`SourceEngine` 新增可选 `web_page: Option<Arc<dyn WebPageFetcher>>`（新构造入口保留旧构造兼容）；`RequestSpec` 新增 `web_view: bool`、`web_js: Option<String>`；`fetch_spec` 在 `web_view` 或 `web_js` 存在时走页面端口，页面 HTML 或脚本结果作为响应文本交给既有规则管线；`webJs` 存在而端口缺失时显式 `Unsupported`（不静默 HTTP）。
- **JS 宿主**：`EnginePorts` 新增 `web_page: Option<Arc<dyn WebPageFetcher>>`；`java.webView(html,url,js)`、`webViewGetSource`、`webViewGetOverrideUrl`、`startBrowser`/`startBrowserAwait` 经该端口执行，`getWebViewUA` 在有端口时返回端口值或默认 UA；`getVerificationCode` 与 `sourceRegex` 保持显式 `Unsupported`/未执行；`webview_calls` 仍记录调用名但不再一律报 unavailable。
- **测试边界（不写成达标）**：Linux mock sidecar 覆盖成功/超时/取消/超大/缺组件/非法协议/脚本结果；Windows 真机验证真实 WebView2 页面加载、`webJs` 与 `java.webView*`、取消回收与组件关闭；真机未验前列为待验收。

## 变更记录（2027-01-01，`XY-ADR-0021`/`XY-PLAN-033 Part B` P0，`XY-IMPL-098`）

- 升版 v2.2（补充 1）：新增 §2.18 WebView 页面执行端口与 sidecar 协议 v2、引擎/JS 接入与错误映射；旧 v2.1 归档不变（未重建 v2.3 文件，沿用补充版号）。


## 变更记录（2027-01-01，`XY-PLAN-035` P2 / `XY-PLAN-036` 文档修订，契约升版 v2.3）

- 升版 v2.3：新增 §2.13.4 补充“发现书单与书架按行虚拟化模型”；`ExploreUi.books`/`ShelfUi.books` 平铺模型直接替换为 `book-rows`/`shelf-book-rows` 行模型（`ExploreBookRow`/`ShelfBookRow`），新增 `books-count`/`books-columns`/`grid-view`/`toggle-books-view()` 与 `shelf-book-count`/`shelf-book-columns`；列数与分行归 Binder，Slint 仅用 `ListView` 渲染可见行；旧 v2.2（补充 1）文件归档保留、不回溯修改。
- 无新 Route/Overlay/页面 ID/global/schema/依赖变更；本契约修订先于代码实施，实施完成后由 `XY-IMPL-101` 记录实际字段计数、门禁与验证结果。