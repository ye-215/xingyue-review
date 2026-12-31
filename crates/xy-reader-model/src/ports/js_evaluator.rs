//! JS 求值端口（XY-PLAN-013 §4.3 / XY-SPEC-005 §5）：规则引擎经此调用 JS，不直接依赖 rquickjs/xy-js。

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::failure::{RuleError, RuleStage};
use crate::search::SourceCancel;

/// 对象安全的 boxed future（XY-PLAN-013 §4.1 第 2 条：端口方法用 BoxFuture，不引 async_trait）。
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// JS 内 `java.ajax` 等 HTTP 调用所属请求类别（`XY-PLAN-032` P6-05）：
/// 搜索/换源走 Search host gate 5，书源校验走 Check host gate 2；JS 池据此类选择对应端口。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsRequestClass {
    #[default]
    Search,
    Check,
}

/// 单次 JS 求值请求：脚本 + 阶段 + 绑定（`content` / `result` / `variables` / `base_url` 等）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsEvalRequest {
    pub script: String,
    pub stage: RuleStage,
    pub field: String,
    pub bindings: Value,
    pub timeout_ms: u64,
    pub memory_limit_bytes: u64,
    /// 本次 JS 内 HTTP 桥使用的请求类别；缺省 Search，兼容旧快照。
    #[serde(default)]
    pub request_class: JsRequestClass,
    /// 取消句柄（不参与序列化；调用方可在 eval 期间触发）。
    #[serde(skip)]
    pub cancel: Option<SourceCancel>,
}

impl JsEvalRequest {
    pub fn new(script: impl Into<String>, stage: RuleStage, bindings: Value) -> Self {
        Self {
            script: script.into(),
            stage,
            field: String::new(),
            bindings,
            timeout_ms: 3000,
            memory_limit_bytes: 64 * 1024 * 1024,
            request_class: JsRequestClass::Search,
            cancel: None,
        }
    }
}

/// JS 求值结果：`value` 对应 JS 返回值（`result` 绑定），`logs` 为 `console.log` 收集。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsEvalResponse {
    pub value: Value,
    pub logs: Vec<String>,
}

/// JS 求值端口实现方：`xy-reader-js`（E3）；E2 差分时由 Host 过渡适配旧 `xy-js`。
pub trait JsEvaluator: Send + Sync {
    fn eval<'a>(
        &'a self,
        request: JsEvalRequest,
    ) -> BoxFuture<'a, Result<JsEvalResponse, RuleError>>;
}
