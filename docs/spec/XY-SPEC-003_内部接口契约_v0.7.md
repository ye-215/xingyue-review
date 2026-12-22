# XY-SPEC-003：内部接口契约（trait、命令与线程模型）v0.7

| 项目 | 内容 |
|---|---|
| 编号 | XY-SPEC-003 |
| 版本 | v0.7（Phase 1a 1a-2 实现同步修订：T13 正文缓存接口） |
| 状态 | 评审中 |
| 关联 | XY-DESIGN-001 §3.2/§3.3/§3.5/§4；XY-COMPAT-001 v0.4；XY-SPEC-001；XY-PLAN-004 v1.1（Android 优先） |

## 1. 边界与依赖方向

```
xy-app ──► xy-ui ──► ViewModel ──► xy-source / xy-library / xy-local / xy-text / xy-render
             │                         │
             └── PlatformBridge ◄──────┤（trait 定义放 xy-domain，由 xy-platform 实现）
xy-rule ──► JsEvaluator (trait, xy-domain) ◄── xy-js
xy-text / xy-render 仅依赖 xy-domain；xy-net 不懂书源语义
```

- `xy-domain` 不依赖 UI、网络、存储实现；所有 trait 对象安全（`Send + Sync`，除 `ReaderSurface` 绑定 UI 线程的约束另注）。
- 跨 FFI/跨进程只传可序列化 DTO（`serde`），不传 trait 对象与 `anyhow`。
- `xy-rule` 的 XY-IR 方案实施待定（ADR-0008 v1.1）；本契约只冻结 `JsEvaluator` 抽象与规则阶段输入/输出，不绑定内部规则实现。
- 1a-2 实现说明：为支持规则内嵌 JS（`@js:` / `<js>` / `getString` 递归）并避免 `xy-rule` ↔ `xy-js` 循环依赖，`xy-rule` 暴露进程级 `install_js_hook` 钩子，由 `xy-js::install_js_hook()` 安装；对外统一通过 `xy-domain::JsEvaluator`（默认实现 `xy-js::QuickJsEvaluator`）调用。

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
    fn present(&mut self, frame: &PageFrame);   // CPU 后端：RGBA/BGRA 缓冲；GPU 后端可走纹理句柄
    fn clear(&mut self);
}
```

- `xy-render` 只输出页图/场景，不依赖 Slint；Slint 通过 `slint::Image` 显示。页面 LRU 见设计 §4.4。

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
pub fn content_cache_key(book_url: &str, chapter_url: &str) -> String;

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

- 缓存键为 `book_url + "\n" + chapter_url`（规范化后的章节 URL）；只缓存成功清洗并通过 50 字阈值的正文。命中时 `from_cache=true`、`pages=0`，不发起网络请求。
- `MemoryContentCache` 为进程内实现（测试/CLI 冒烟）；持久化由上层在 `xy-storage` 按 `chapter_cache(book_id, idx, content)` 适配，`xy-source` 不反向依赖存储。
- `SourceEngine::content(source, book_url, chapter_url, chapter_title, chapter_options, cancel)` 支持 `ruleContent.title/content/nextContentUrl`、章节 `,{options}`（headers/charset 等）透传、多页正文拼接（上限 `CONTENT_MAX_PAGES = 10`）、去脚本/样式/注释/标签与块级换行、实体解码、有效正文 ≥50 字校验；错误统一带 `stage=content`、`field`、`rule` 与 2KB `response_snippet`。
- 正文下一页沿用前页请求头与非显式覆盖时的 charset；循环 URL 去重；`chapter_options` 中的 headers 优先于书源默认 header。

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
| UI 事件循环 | 主线程 | 禁止阻塞、禁止同步 I/O/HTTP/JS |
| 书源编排 | tokio 多线程 | 每源并发上限可配（默认 4）；单请求不持锁跨 await |
| JS 评估 | JS 工作池（默认 3 线程） | 每任务独立 QuickJS；超时 3s、取消、内存 64MB、递归/栈上限 |
| SQLite | 单写连接 + 读连接池 | 写经 mpsc 命令串行；WAL；busy_timeout 5s |
| 排版/光栅 | 排版线程池 + 渲染线程 | `generation` 版本号，过期结果丢弃；预取窗口当前+下一章 |

- `CancelToken`：`Arc<AtomicBool>` + 通知；打开新书/切章/退出时触发；取消后所有阶段停止发起新请求。
- 背压：搜索/目录任务队列有界（默认 64）；章节预取最多 1；进度写合并队列上限 1（只保留最新）。

## 6. FFI / 平台边界

- **Android（Phase 1a 主目标）**：Slint Android 活动内直接承载 Rust 核心（沿用 Phase 0 `spikes/s1-slint-android` 的 NativeActivity + `cargo-apk2`/NDK r30 流水线）；Rust `cdylib` 经 JNI 暴露最小 `nativeInit/nativeCommand/nativePollEvent`，复杂对象用 JSON 字符串传递；`PlatformBridge` 的 SAF、剪贴板、文件选择由 Kotlin helper 实现回传；无 WebView 时依赖 C3 的源返回可解释错误。
- Linux 主机（仅开发/测试/CLI 冒烟）：Rust 单进程，用文件系统实现 `PlatformBridge`；不交付桌面安装包。
- Windows 桌面壳：**延后至 Phase 1b/后续 backlog**（用户 2026-12-22 决定 Android 优先）；届时实现 `PlatformBridge` 桌面版，暂不引入 WebView2。
- 所有 FFI 函数 `catch_unwind`，panic 转为 `XyError::Platform`，不允许跨 FFI  unwind。

## 7. 冻结范围与待定

- **冻结（1a-1，Android 优先）**：`XyError`、`JsEvaluator`、`PlatformBridge`（不含 WebView）、`ReaderSurface`、`Command/Event` 最小集、线程与取消规则；核心 crate 以 `aarch64-linux-android` 为第一构建目标（Linux 主机仅测试/CLI）。
- **待定**：`xy-rule` 内部结构（XY-IR 实施时点待定，先用现有规则子集迁入 `crates/xy-rule`）；`TtsEngine` 字段细节（Phase 2 前评审）；GPU `ReaderSurface` 纹理句柄（Phase 3）。

## 8. 修订记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-22 | v0.5 | Phase 1a 1a-1 冻结草案（Android 优先修订） |
| 2026-12-22 | v0.6 | 1a-2 实现同步：`XyError::Script` 补 `rule`/`response_snippet` 字段（与代码一致）；记录 `xy-rule` JS 钩子与 `JsEvaluator` 实现关系；明确 `Rule/Script` 诊断字段与 `Network` 上下文分工 |
| 2026-12-22 | v0.7 | T13 实现同步：新增 `ContentCache` trait、`MemoryContentCache`、`content_cache_key` 与 `ContentOutcome`；记录 `SourceEngine::content` 的正文分页/清洗/50 字阈值/缓存命中语义 |
