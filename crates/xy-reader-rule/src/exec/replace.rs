//! `##regex##replacement` 替换应用（XY-SPEC-005 §3.3）：预算/引擎错误映射为结构化 `RuleError`。

use std::collections::HashMap;

use xy_reader_model::failure::{RuleError, RuleErrorCause, RuleStage};

use crate::exec::regex::RegexRuntimeError;
use crate::ir::ast::ReplaceOp;

pub fn apply_replacements(
    ops: &[ReplaceOp],
    input: &str,
    stage: RuleStage,
    field: &str,
    fragment: &str,
    snippet: &str,
) -> Result<String, RuleError> {
    let mut out = input.to_string();
    for op in ops {
        let rep = op.replacement.clone().unwrap_or_default();
        match op.regex.replace_all(&out, &rep) {
            Ok(next) => out = next,
            Err(RegexRuntimeError::BudgetExceeded(msg)) => {
                return Err(RuleError::new(
                    stage,
                    field,
                    fragment,
                    RuleErrorCause::BudgetExceeded,
                    msg,
                    snippet,
                ));
            }
            Err(RegexRuntimeError::Engine(msg)) => {
                return Err(RuleError::rule(stage, field, fragment, msg, snippet));
            }
        }
    }
    Ok(out)
}

/// 展开规则中的 `@get:{key}`；未知变量保持字面量（旧引擎 replace_get_vars 语义）。
pub(crate) fn expand_get_vars(raw: &str, vars: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(pos) = rest.find("@get:{") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 6..];
        if let Some(end) = after.find('}') {
            let key = &after[..end];
            if let Some(v) = vars.get(key) {
                out.push_str(v);
            } else {
                out.push_str(&rest[pos..pos + 6 + end + 1]);
            }
            rest = &after[end + 1..];
        } else {
            out.push_str(&rest[pos..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}
