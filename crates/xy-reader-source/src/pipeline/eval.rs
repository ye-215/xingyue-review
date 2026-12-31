//! 规则求值（CPU 池）+ 单次抓取（阻塞端口放在 tokio blocking 线程；请求门在 `ScheduledFetcher` 内）。
//! async 上下文不直接调用阻塞 HTTP，也不在这里持有任何并发许可等待 JS。

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;
use xy_reader_model::failure::RuleStage;
use xy_reader_model::ports::JsRequestClass;
use xy_reader_model::{SourceErrorKind, SourceFailure};
use xy_reader_rule::{Item, RuleContext, RuleExecutor};

use crate::cache::CompiledSourceEntry;
use crate::engine::SourceEngine;
use crate::failure::map_rule_error;
use crate::pipeline::fetch::current_js_request_class;
use crate::source_map::{source_headers, to_legado_json};

#[derive(Debug, Clone)]
pub struct StageEnv {
    pub search_key: String,
    pub page: u32,
    pub book: Value,
    pub chapter: Value,
    pub base_url: String,
    pub vars: HashMap<String, String>,
    pub timeout_ms: u64,
}

impl StageEnv {
    pub fn new(base_url: impl Into<String>, timeout_ms: u64) -> Self {
        let mut vars = HashMap::new();
        vars.insert("page".to_string(), "1".to_string());
        Self {
            search_key: String::new(),
            page: 1,
            book: Value::Null,
            chapter: Value::Null,
            base_url: base_url.into(),
            vars,
            timeout_ms,
        }
    }
    pub fn search(mut self, key: &str, page: i64) -> Self {
        self.search_key = key.to_string();
        self.vars.insert("key".into(), key.to_string());
        self.vars.insert("searchKey".into(), key.to_string());
        self.page(page)
    }
    pub fn page(mut self, page: i64) -> Self {
        self.page = page.max(1) as u32;
        self.vars.insert("page".into(), self.page.to_string());
        self
    }
}

fn build_context(
    entry: &CompiledSourceEntry,
    stage: RuleStage,
    field: &str,
    env: &StageEnv,
    js: Option<Arc<dyn xy_reader_model::JsEvaluator>>,
    request_class: JsRequestClass,
) -> RuleContext {
    let legado = to_legado_json(&entry.source);
    let mut ctx = RuleContext::new(stage, field);
    ctx.base_url = env.base_url.clone();
    ctx.vars = env.vars.clone();
    ctx.js = js;
    ctx.search_key = env.search_key.clone();
    ctx.page = env.page.max(1);
    ctx.source = legado;
    ctx.source_url = entry.source.source_url.clone();
    ctx.source_name = entry.source.name.clone();
    ctx.headers = source_headers(&entry.source);
    ctx.book = env.book.clone();
    ctx.chapter = env.chapter.clone();
    ctx.js_lib = if entry.source.js_lib_enabled {
        entry.source.js_lib.clone()
    } else {
        String::new()
    };
    ctx.timeout_ms = env.timeout_ms.max(1);
    ctx.request_class = request_class;
    ctx
}

impl SourceEngine {
    pub(crate) fn group_rule(
        &self,
        entry: &CompiledSourceEntry,
        stage: RuleStage,
        field: &str,
    ) -> Option<xy_reader_rule::CompiledRule> {
        entry
            .compiled
            .groups
            .iter()
            .find(|g| g.stage == stage)
            .and_then(|g| g.fields.get(field))
            .cloned()
    }

    /// 执行字符串规则（CPU 池）；缺字段由调用方决定默认值。
    pub(crate) async fn eval_string(
        &self,
        entry: Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        rule: xy_reader_rule::CompiledRule,
        content: String,
        env: StageEnv,
    ) -> Result<String, SourceFailure> {
        let source = entry.source.clone();
        let field_name = field.to_string();
        let js = self.js.clone();
        let kind = xy_reader_rule::exec::template::detect_kind(&content);
        let request_class = current_js_request_class();
        let run = self
            .cpu
            .run(move || {
                let ctx = build_context(&entry, stage, &field_name, &env, js, request_class);
                let mut exec = RuleExecutor::new(ctx);
                exec.eval_string(&rule, &content, kind)
            })
            .await;
        match run {
            Some(Ok(value)) => Ok(value),
            Some(Err(error)) => Err(map_rule_error(
                stage.as_str(),
                &source.source_url,
                &source.name,
                &error,
            )),
            None => Err(platform_failure(
                stage.as_str(),
                &source.source_url,
                &source.name,
                "CPU 池已关闭",
            )),
        }
    }

    pub(crate) async fn eval_list(
        &self,
        entry: Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        rule: xy_reader_rule::CompiledRule,
        content: String,
        env: StageEnv,
    ) -> Result<Vec<Item>, SourceFailure> {
        let source = entry.source.clone();
        let field_name = field.to_string();
        let js = self.js.clone();
        let kind = xy_reader_rule::exec::template::detect_kind(&content);
        let request_class = current_js_request_class();
        let run = self
            .cpu
            .run(move || {
                let ctx = build_context(&entry, stage, &field_name, &env, js, request_class);
                let mut exec = RuleExecutor::new(ctx);
                exec.eval_list(&rule, &content, kind)
            })
            .await;
        match run {
            Some(Ok(items)) => Ok(items),
            Some(Err(error)) => Err(map_rule_error(
                stage.as_str(),
                &source.source_url,
                &source.name,
                &error,
            )),
            None => Err(platform_failure(
                stage.as_str(),
                &source.source_url,
                &source.name,
                "CPU 池已关闭",
            )),
        }
    }

    /// 按字段名取规则并求值；字段缺失返回空串。
    pub(crate) async fn eval_field(
        &self,
        entry: Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        content: &str,
        env: &StageEnv,
    ) -> Result<String, SourceFailure> {
        let Some(rule) = self.group_rule(&entry, stage, field) else {
            return Ok(String::new());
        };
        self.eval_string(entry, stage, field, rule, content.to_string(), env.clone())
            .await
    }

    /// 求值并回传更新后的 `@put` 变量；详情 `init` 用它将变量传给后续字段。
    pub(crate) async fn eval_field_with_vars(
        &self,
        entry: Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        content: &str,
        env: &StageEnv,
    ) -> Result<(String, HashMap<String, String>), SourceFailure> {
        let Some(rule) = self.group_rule(&entry, stage, field) else {
            return Ok((String::new(), env.vars.clone()));
        };
        let source = entry.source.clone();
        let field_name = field.to_string();
        let js = self.js.clone();
        let kind = xy_reader_rule::exec::template::detect_kind(content);
        let content_owned = content.to_string();
        let env_cloned = env.clone();
        let request_class = current_js_request_class();
        let run = self
            .cpu
            .run(move || {
                let ctx = build_context(&entry, stage, &field_name, &env_cloned, js, request_class);
                let mut exec = RuleExecutor::new(ctx);
                exec.eval_string_with_vars(&rule, &content_owned, kind)
            })
            .await;
        match run {
            Some(Ok((value, vars))) => Ok((value, vars)),
            Some(Err(error)) => Err(map_rule_error(
                stage.as_str(),
                &source.source_url,
                &source.name,
                &error,
            )),
            None => Err(platform_failure(
                stage.as_str(),
                &source.source_url,
                &source.name,
                "CPU 池已关闭",
            )),
        }
    }

    pub(crate) async fn eval_item_field(
        &self,
        entry: Arc<CompiledSourceEntry>,
        stage: RuleStage,
        field: &str,
        item: Item,
        base_url: &str,
        env: &StageEnv,
    ) -> Result<String, SourceFailure> {
        let Some(rule) = self.group_rule(&entry, stage, field) else {
            return Ok(String::new());
        };
        let source = entry.source.clone();
        let field_name = field.to_string();
        let js = self.js.clone();
        let mut item_env = env.clone();
        item_env.base_url = base_url.to_string();
        let request_class = current_js_request_class();
        let run = self
            .cpu
            .run(move || {
                let ctx = build_context(&entry, stage, &field_name, &item_env, js, request_class);
                let mut exec = RuleExecutor::new(ctx);
                exec.eval_field(&rule, &item)
            })
            .await;
        match run {
            Some(Ok(value)) => Ok(value),
            Some(Err(error)) => Err(map_rule_error(
                stage.as_str(),
                &source.source_url,
                &source.name,
                &error,
            )),
            None => Err(platform_failure(
                stage.as_str(),
                &source.source_url,
                &source.name,
                "CPU 池已关闭",
            )),
        }
    }
}

pub(crate) fn platform_failure(
    stage: &str,
    source_key: &str,
    source_name: &str,
    message: &str,
) -> SourceFailure {
    SourceFailure::new(
        SourceErrorKind::Platform,
        stage,
        source_key,
        source_name,
        message,
    )
}
