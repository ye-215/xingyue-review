//! 规则 IR 的规范化输出：用于诊断、快照测试与实现记录。

use super::ast::*;

pub fn pretty_rule(rule: &CompiledRule) -> String {
    let mut out = format!("field={}\n", rule.field);
    out.push_str(&pretty_expr(&rule.pipeline.main, 0));
    for r in &rule.pipeline.replacements {
        out.push_str(&format!(
            "  replace /{}/ -> {:?}\n",
            r.pattern, r.replacement
        ));
    }
    for p in &rule.pipeline.puts {
        out.push_str(&format!("  put {}={}\n", p.key, p.value));
    }
    out
}

fn indent(n: usize) -> String {
    "  ".repeat(n)
}

fn pretty_expr(expr: &MainExpr, depth: usize) -> String {
    let pad = indent(depth);
    match expr {
        MainExpr::Empty => format!("{pad}Empty\n"),
        MainExpr::Get { key } => format!("{pad}Get({key})\n"),
        MainExpr::InlineGet { raw } => format!("{pad}InlineGet({raw:?})\n"),
        MainExpr::Alt(v) => {
            let mut s = format!("{pad}Alt\n");
            for e in v {
                s.push_str(&pretty_expr(e, depth + 1));
            }
            s
        }
        MainExpr::Concat(v) => {
            let mut s = format!("{pad}Concat\n");
            for e in v {
                s.push_str(&pretty_expr(e, depth + 1));
            }
            s
        }
        MainExpr::Interleave(v) => {
            let mut s = format!("{pad}Interleave\n");
            for e in v {
                s.push_str(&pretty_expr(e, depth + 1));
            }
            s
        }
        MainExpr::Js { kind, script, .. } => format!("{pad}Js({kind:?}, {script:?})\n"),
        MainExpr::JsWithTail { kind, script, tail } => {
            format!(
                "{pad}JsWithTail({kind:?}, {script:?})\n{}",
                pretty_expr(tail, depth + 1)
            )
        }
        MainExpr::SelectorJs {
            selector,
            kind,
            script,
            tail,
            ..
        } => {
            let mut s = format!(
                "{pad}SelectorJs({kind:?}, {script:?})\n{pad}  selector:\n{}",
                pretty_expr(selector, depth + 2)
            );
            if let Some(t) = tail {
                s.push_str(&format!("{pad}  tail:\n{}", pretty_expr(t, depth + 2)));
            }
            s
        }
        MainExpr::Template {
            parts,
            json_context,
        } => {
            format!(
                "{pad}Template(json={json_context}, parts={})\n",
                parts.len()
            )
        }
        MainExpr::Plain(p) => format!("{pad}Plain({p:?})\n"),
    }
}
