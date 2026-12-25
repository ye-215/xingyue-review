//! XY-IR：不可变规则中间表示（XY-SPEC-005 v0.2 §3 / XY-PLAN-013 §5.1）。

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use crate::exec::regex::CompiledRegex;
use crate::exec::template::UrlOptions;
use crate::ir::cache_key::CacheKey;
use xy_reader_model::failure::{RuleDiagnostic, RuleStage};

/// 编译后的规则：源文本 + 字段 + Pipeline（不可变，可 `Arc` 共享 / 缓存）。
#[derive(Debug, Clone)]
pub struct CompiledRule {
    pub field: String,
    pub source: String,
    pub pipeline: Pipeline,
}

impl CompiledRule {
    pub fn has_js(&self) -> bool {
        self.pipeline.main.has_js()
            || self
                .pipeline
                .puts
                .iter()
                .any(|p| p.value.contains("@js:") || p.value.contains("<js>"))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Pipeline {
    pub main: MainExpr,
    pub replacements: Vec<ReplaceOp>,
    pub puts: Vec<PutOp>,
}

#[derive(Debug, Clone, Default)]
pub enum MainExpr {
    #[default]
    Empty,
    Get {
        key: String,
    },
    /// 规则文本内嵌 `@get:{k}`（URL 模板等）：运行时按 vars 展开后重新编译求值。
    InlineGet {
        raw: String,
    },
    Alt(Vec<MainExpr>),
    Concat(Vec<MainExpr>),
    /// `%%` 交替取值（按索引交错），不得 lowering 为 Alt/Concat（XY-SPEC-005 §4）。
    Interleave(Vec<MainExpr>),
    Js {
        kind: ScriptKind,
        script: String,
        template: bool,
    },
    JsWithTail {
        kind: ScriptKind,
        script: String,
        tail: Box<MainExpr>,
    },
    SelectorJs {
        selector: Box<MainExpr>,
        kind: ScriptKind,
        script: String,
        tail: Option<Box<MainExpr>>,
        template: bool,
    },
    Template {
        parts: Vec<TemplatePart>,
        json_context: bool,
    },
    Plain(PlainExpr),
}

impl MainExpr {
    pub fn has_js(&self) -> bool {
        match self {
            MainExpr::Js { .. } | MainExpr::JsWithTail { .. } | MainExpr::SelectorJs { .. } => true,
            MainExpr::Alt(v) | MainExpr::Concat(v) | MainExpr::Interleave(v) => {
                v.iter().any(MainExpr::has_js)
            }
            MainExpr::Template { parts, .. } => parts
                .iter()
                .any(|p| matches!(p, TemplatePart::JsExpr { .. })),
            _ => false,
        }
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, MainExpr::Empty)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    AtJs,
    JsPrefix,
    TagJs,
    MiddleTagJs,
    TailAtJs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectKind {
    Css,
    CssWithContains,
    LegacyDom,
    XPathSubset,
    JsonPath,
    RegexList,
}

/// 选择器 IR 节点：`Step::Select` 的载荷。
#[derive(Debug, Clone)]
pub struct Selector {
    pub kind: SelectKind,
    pub expr: String,
    pub contains: Option<String>,
    pub matches: Option<String>,
    pub index: Option<IndexSpec>,
    pub attr: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexSpec {
    Single(i64),
    Range(i64, i64),
    List(Vec<i64>),
    Exclude(i64),
    ExcludeMany(Vec<i64>),
}

#[derive(Debug, Clone)]
pub enum DomStep {
    Select(Selector),
    Prop(String),
}

#[derive(Debug, Clone)]
pub enum PlainExpr {
    Dom {
        raw: String,
        steps: Vec<DomStep>,
    },
    XPath {
        expr: String,
    },
    JsonPath {
        path: String,
        join_all: bool,
        first_only: bool,
        at_json: bool,
    },
    JsonTemplate {
        parts: Vec<TemplatePart>,
    },
    RegexList {
        pattern: String,
    },
}

/// `{{}}` 模板表达式的求值标志（XY-SPEC-005 §3/§4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateFlag {
    /// 无标志/默认 JS 表达式。
    JsExpr,
    /// `@@` 显式默认 Legado 规则标志头。
    DefaultRule,
    /// `@css:`/`@xpath:`/`//`/`@json:`/`$.`/旧 `@规则` 显式规则。
    ExplicitRule,
}

#[derive(Debug, Clone)]
pub enum TemplatePart {
    Literal(String),
    JsonPath {
        path: String,
        replacements: Vec<ReplaceOp>,
    },
    RuleRef {
        plan: Box<MainExpr>,
        replacements: Vec<ReplaceOp>,
        flag: TemplateFlag,
    },
    JsExpr {
        script: String,
        replacements: Vec<ReplaceOp>,
    },
}

#[derive(Debug, Clone)]
pub struct ReplaceOp {
    pub pattern: String,
    pub replacement: Option<String>,
    pub regex: Arc<CompiledRegex>,
}

#[derive(Debug, Clone)]
pub struct PutOp {
    pub key: String,
    pub value: String,
}

/// 字段阶段编组：把书源 JSON 中五个阶段的规则字段分别编译。
#[derive(Debug, Clone)]
pub struct GroupPlan {
    pub stage: RuleStage,
    pub fields: BTreeMap<String, CompiledRule>,
}

#[derive(Debug, Clone)]
pub struct CompiledSource {
    pub name: String,
    pub url: String,
    pub key: CacheKey,
    pub groups: Vec<GroupPlan>,
    /// `searchUrl`/`exploreUrl` 编译结果（URL 上下文模板/options 已校验）。
    pub urls: BTreeMap<String, CompiledRule>,
    /// URL options（E4 请求层消费；E2 仅解析映射与诊断）。
    pub url_options: BTreeMap<String, UrlOptions>,
    pub diagnostics: Vec<RuleDiagnostic>,
}

/// 规则值模型（XY-SPEC-005 §3）：规则求值始终产出一个 `RuleValue`。
#[derive(Debug, Clone, PartialEq)]
pub enum RuleValue {
    Text(String),
    Json(Value),
    Nodes(Vec<String>),
    Html(String),
    List(Vec<String>),
    Bytes(Vec<u8>),
}

impl RuleValue {
    pub fn render(&self) -> String {
        match self {
            RuleValue::Text(s) | RuleValue::Html(s) => s.clone(),
            RuleValue::Json(v) => match v {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                other => other.to_string(),
            },
            RuleValue::Nodes(v) | RuleValue::List(v) => v.join("\n"),
            RuleValue::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
        }
    }
}
