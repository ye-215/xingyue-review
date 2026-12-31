//! `xy-reader-source`：新引擎源引擎（XY-PLAN-014 E5）。
//!
//! 边界：仅依赖 `xy-reader-model` / `xy-reader-rule` / `xy-reader-js`(经端口) / `xy-reader-net`(经端口)，
//! 不依赖平台层、不做平台判断、不依赖任何旧 `xy-*` crate。
//!
//! 组成：
//! - 编译缓存：`CompiledSourceCache`（`(IR_FORMAT_VERSION, COMPILER_VERSION, source_hash)`）；
//! - 五段管线：search / explore / detail / toc / content（`pipeline`）；
//! - 调度：`SourceScheduler`（优先级 `manual_order`/`weight`/`respond_time_ms`；在途源/每源作业/每 host 请求分离；
//!   请求许可只包单次 HTTP，不跨等待 JS/子任务；`java.ajax` 走同一 `ScheduledFetcher`）；
//! - 有界 CPU 池：`CpuPool`（`EngineConfig::low_memory` 为 Android 降档配置）；
//! - `AppScope`：应用级取消/离线/后台（健康度豁免）；
//! - 健康度 `HealthTracker` 与失败归一化 `failure`；
//! - 搜索会话 `search_session`（固定 worker + 有界事件队列 + 原子计数 + 软截止）与旧 `search_batch` 兼容 shim；
//! - 缓存走 `SourceCache` 端口（不建新 store、不改 schema）。

pub mod blocking;
pub mod cache;
pub mod check_batch;
mod check_source;
pub mod clean;
pub mod config;
pub mod cpu;
pub mod deadline;
pub mod engine;
pub mod event_queue;
pub mod failure;
pub mod health;
pub mod pipeline;
pub mod policy;
mod runtime;
pub mod scheduler;
pub mod scope;
pub mod search_batch;
mod search_batch_runner;
pub mod search_session;
pub mod source_map;
pub mod sync;

pub use cache::{CompiledCacheStats, CompiledSourceCache, CompiledSourceEntry};
pub use config::EngineConfig;
pub use cpu::CpuPool;
pub use deadline::{effective_timeout_ms, TimeoutBudget};
pub use engine::SourceEngine;
pub use failure::{
    cancelled_failure, map_http_failure, map_rule_error, network_status_failure,
    sanitize_request_url, timeout_failure,
};
pub use health::{HealthInput, HealthTracker, SourceHealth};
pub use pipeline::content::ContentOutcome;
pub use pipeline::detail::chapter_url_with_options;
pub use pipeline::list::{decode_detail_key, detail_key_for};
pub use pipeline::search::{parse_categories, ExploreCategory, SearchOutcome};
pub use runtime::*;
pub use scheduler::{
    host_of, priority_order, JobKind, RequestClass, RequestGate, SchedulerConfig, SourceScheduler,
};
pub use scope::{derive_cancel, AppScope};
pub use search_batch::{
    SearchBatchOptions, SearchBatchOutcome, SearchBatchUpdate, SourceRunResult,
};
pub use search_session::SearchSessionOptions;
pub use source_map::{content_replace_regex, ensure_text_source, source_headers, to_legado_json};
pub use sync::SyncSource;
