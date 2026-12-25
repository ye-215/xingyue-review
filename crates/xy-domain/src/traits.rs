use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::XyError;
use crate::model::SourcePhase;

/// 取消令牌：所有异步阶段共享；置位后各等待点返回 `XyError::Cancelled`。
/// `child()` 生成单向继承的子令牌：取消父令牌会同时取消子令牌，取消子令牌不影响父令牌
/// （编排器用于单源超时隔离）。
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
    parent_flag: Option<Arc<AtomicBool>>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
            || self
                .parent_flag
                .as_ref()
                .map(|p| p.load(Ordering::SeqCst))
                .unwrap_or(false)
    }
    /// 生成子令牌：父令牌取消时自动生效；子令牌取消不会反向影响父令牌。
    pub fn child(&self) -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
            parent_flag: Some(self.flag.clone()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsRequest {
    pub script: String,
    pub phase: SourcePhase,
    pub bindings: Value,
    pub timeout_ms: u64,
    pub memory_limit_bytes: u64,
    #[serde(skip)]
    pub cancel: CancelToken,
}

impl JsRequest {
    pub fn new(script: impl Into<String>, phase: SourcePhase, bindings: Value) -> Self {
        Self {
            script: script.into(),
            phase,
            bindings,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
            cancel: CancelToken::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsResponse {
    pub value: Value,
    pub logs: Vec<String>,
    pub elapsed_ms: u64,
}

/// JS 宿主抽象（由 xy-js 实现；xy-rule/xy-source 只依赖本 trait）。
pub trait JsEvaluator: Send + Sync {
    fn eval(&self, req: JsRequest) -> Result<JsResponse, XyError>;
    /// 允许 `java.ajax` 同步阻塞桥的实现入口（仍运行在 JS 工作线程内）。
    fn eval_sync_bridge(&self, req: JsRequest) -> Result<JsResponse, XyError> {
        self.eval(req)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Android,
    Windows,
    Linux,
    MacOS,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppDirs {
    pub data_dir: String,
    pub cache_dir: String,
    pub log_dir: String,
    pub backups_dir: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppDirKind {
    Books,
    Covers,
    Fonts,
    Backups,
    HttpCache,
    Chapters,
    Images,
    Logs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickedFile {
    pub uri: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkStatus {
    pub online: bool,
    pub metered: bool,
}

/// 平台桥（Android 为 Phase 1a 主实现；Linux 仅开发/测试；WebView 另见 `WebViewBridge`）。
pub trait PlatformBridge: Send + Sync {
    fn platform(&self) -> Platform;
    fn app_dirs(&self) -> AppDirs;
    fn read_file(&self, uri: &str, max_bytes: u64) -> Result<Vec<u8>, XyError>;
    fn write_file(&self, dir: AppDirKind, name: &str, bytes: &[u8]) -> Result<String, XyError>;
    fn delete_file(&self, uri: &str) -> Result<(), XyError>;
    fn pick_file(&self) -> Result<Option<PickedFile>, XyError>;
    fn show_toast(&self, msg: &str);
    fn copy_text(&self, text: &str) -> Result<(), XyError>;
    fn open_url(&self, url: &str) -> Result<(), XyError>;
    fn log(&self, level: LogLevel, target: &str, msg: &str);
    fn network_status(&self) -> NetworkStatus;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebViewRequest {
    pub url: String,
    pub script: Option<String>,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebViewResult {
    pub final_url: String,
    pub html: String,
    pub cookies: String,
}

/// 可选 WebView 桥（C3，Phase 1b 起按需；未注入时依赖源返回可解释错误）。
pub trait WebViewBridge: Send + Sync {
    fn open(&self, req: WebViewRequest) -> Result<WebViewResult, XyError>;
}

/// 一页渲染结果（RGBA/BGRA 缓冲；GPU 句柄留待 Phase 3）。
#[derive(Debug, Clone)]
pub struct PageFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 阅读画面输出抽象（xy-render 实现，Slint 只负责显示）。
pub trait ReaderSurface {
    fn resize(&mut self, width_px: u32, height_px: u32, scale: f32);
    fn present(&mut self, frame: &PageFrame);
    fn clear(&mut self);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsRequest {
    pub text: String,
    pub rate: f32,
    pub pitch: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtsHandle(pub String);

/// TTS 抽象（Phase 2 实现，先冻结形状）。
pub trait TtsEngine: Send + Sync {
    fn speak(&self, req: TtsRequest) -> Result<TtsHandle, XyError>;
    fn stop(&self, handle: &TtsHandle) -> Result<(), XyError>;
    fn pause(&self, handle: &TtsHandle) -> Result<(), XyError>;
    fn resume(&self, handle: &TtsHandle) -> Result<(), XyError>;
}

/// 默认超时常量，供实现复用。
pub const DEFAULT_JS_TIMEOUT: Duration = Duration::from_millis(3000);
