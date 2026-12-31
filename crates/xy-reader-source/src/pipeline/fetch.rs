//! 单次 HTTP 抓取（异步端口直接 await + 取消/状态码/空正文归一化）与原始 JS 规则求值。

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use xy_reader_model::failure::RuleStage;
use xy_reader_model::ports::{HttpFailure, HttpFailureKind, JsHttpResponse};
use xy_reader_model::{SearchTimeoutStage, SourceCancel, SourceErrorKind, SourceFailure};

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::scheduler::RequestClass;

tokio::task_local! {
    /// 当前任务使用的请求类别；未设置时按搜索/换源 host gate 5。
    static FETCH_CLASS: RequestClass;
}

/// 在独立校验请求门（host gate 2）作用域内运行单源校验任务。
pub(crate) async fn with_check_fetch_class<F: std::future::Future>(fut: F) -> F::Output {
    FETCH_CLASS.scope(RequestClass::Check, fut).await
}

/// 把当前异步任务的请求类别带入 CPU 池/JS 池（P6-05）：task-local 不跨线程，需在派发前捕获。
pub(crate) fn current_js_request_class() -> xy_reader_model::JsRequestClass {
    match FETCH_CLASS
        .try_with(|class| *class)
        .unwrap_or(RequestClass::Search)
    {
        RequestClass::Check => xy_reader_model::JsRequestClass::Check,
        _ => xy_reader_model::JsRequestClass::Search,
    }
}
use crate::failure::{
    map_http_failure, map_rule_error, network_status_failure, sanitize_request_url,
};
use crate::pipeline::eval::StageEnv;
use crate::pipeline::request::{to_http_request, RequestSpec};
use crate::source_map::to_legado_json;

impl SourceEngine {
    /// 单次 HTTP：请求门由 `ScheduledFetcher` 在单次 fetch 期间持有；此函数不持有任何 job 许可。
    pub(crate) async fn fetch_spec(
        &self,
        entry: &Arc<CompiledSourceEntry>,
        stage: &str,
        spec: RequestSpec,
        timeout_ms: u64,
        cancel: &SourceCancel,
    ) -> Result<JsHttpResponse, SourceFailure> {
        if cancel.is_cancelled() {
            return Err(crate::failure::cancelled_failure(
                stage,
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        if spec.web_view || spec.web_js.is_some() {
            return self
                .fetch_web_page(entry, stage, spec, timeout_ms, cancel)
                .await;
        }
        let class = FETCH_CLASS
            .try_with(|class| *class)
            .unwrap_or(RequestClass::Search);
        let http = self.http_for(class);
        let request = to_http_request(&entry.source, &spec, timeout_ms);
        let request_url = spec.url.clone();
        let cancel_inner = cancel.clone();
        // P6-01 方案 B：直接 await 异步端口；超时由外层 timeout 取消 future，不占用固定阻塞线程。
        let joined = tokio::time::timeout(
            Duration::from_millis(timeout_ms.max(1)),
            http.fetch_async(&request, &cancel_inner),
        )
        .await;
        let response = match joined {
            Ok(Ok(resp)) => resp,
            Ok(Err(error)) => {
                return Err(map_http_failure(
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    &request_url,
                    &error,
                ))
            }
            Err(_) => {
                return Err(crate::failure::timeout_failure(
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    timeout_ms,
                )
                .with_timeout_stage(Some(SearchTimeoutStage::Call)))
            }
        };
        if cancel.is_cancelled() {
            return Err(crate::failure::cancelled_failure(
                stage,
                &entry.source.source_url,
                &entry.source.name,
            ));
        }
        if response.status >= 400 {
            let forced = if matches!(response.status, 403 | 503) {
                HttpFailure {
                    kind: HttpFailureKind::Challenge,
                    message: format!("http_challenge: status {}", response.status),
                    status: Some(response.status),
                }
            } else if response.status == 429 {
                HttpFailure {
                    kind: HttpFailureKind::RateLimited,
                    message: "http_rate_limited: status 429".into(),
                    status: Some(429),
                }
            } else {
                return Err(network_status_failure(
                    stage,
                    &entry.source.source_url,
                    &entry.source.name,
                    &request_url,
                    response.status,
                ));
            };
            return Err(map_http_failure(
                stage,
                &entry.source.source_url,
                &entry.source.name,
                &request_url,
                &forced,
            ));
        }
        if response.text.trim().is_empty() && response.status == 200 {
            return Err(SourceFailure::new(
                SourceErrorKind::Parse,
                stage,
                &entry.source.source_url,
                &entry.source.name,
                "响应正文为空",
            )
            .with_request(sanitize_request_url(&request_url)));
        }
        Ok(response)
    }

    /// 直接执行一段 JS（用于 `exploreUrl` 的 `@js:`/`<js>` 写法）；无 JS 端口报 Script。
    pub(crate) async fn eval_raw_js(
        &self,
        entry: &Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        script: String,
        env: &StageEnv,
        cancel: &SourceCancel,
    ) -> Result<Value, SourceFailure> {
        let Some(js) = self.js.clone() else {
            return Err(SourceFailure::new(
                SourceErrorKind::Script,
                stage.as_str(),
                &entry.source.source_url,
                &entry.source.name,
                "no JsEvaluator port configured",
            )
            .with_field(Some(field.to_string())));
        };
        let legado = to_legado_json(&entry.source);
        let vars: serde_json::Map<String, Value> = env
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        let bindings = serde_json::json!({
            "source": legado,
            "base_url": env.base_url,
            "search_key": env.search_key,
            "key": env.search_key,
            "page": env.page,
            "content": "",
            "js_lib": if entry.source.js_lib_enabled { entry.source.js_lib.clone() } else { String::new() },
            "result": Value::Null,
            "variables": Value::Object(vars),
        });
        let mut req = xy_reader_model::JsEvalRequest::new(script, stage, bindings);
        req.field = field.to_string();
        req.timeout_ms = env.timeout_ms.max(1);
        req.request_class = current_js_request_class();
        req.cancel = Some(cancel.clone());
        match js.eval(req).await {
            Ok(resp) => Ok(resp.value),
            Err(error) => Err(map_rule_error(
                stage.as_str(),
                &entry.source.source_url,
                &entry.source.name,
                &error,
            )),
        }
    }
}
