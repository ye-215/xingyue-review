//! XPath 子集（XY-SPEC-005 v0.2 §3.4 / XY-PLAN-013 §5.1 第 4 条）。
//! 旧子集：`//tag[@attr="v"]`、`/child`、`[tag]`、`[-1]`、`following-sibling::tag`、`*`；
//! E2 补充常用 `/text()`、`/@attr` 与 `contains(@a,'v')`、`position()<n`、属性比较运算符，
//! 不支持的特性在编译期拒绝（`xpath_unsupported`）；完整 XPath 边界见 S-4。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XPathPlan {
    pub segments: Vec<XPathSegment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XPathSegment {
    pub axis: Axis,
    pub node: NodeTest,
    pub predicates: Vec<Predicate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Descendant,
    Child,
    FollowingSibling,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeTest {
    Any,
    Element(String),
    Text,
    Attr(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Predicate {
    AttrExists(String),
    AttrCompare {
        attr: String,
        op: AttrOp,
        value: String,
    },
    HasChild(String),
    Index(i64),
    PositionLt(i64),
    PositionLe(i64),
    PositionEq(i64),
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrOp {
    Eq,
    Ne,
    Prefix,
    Suffix,
    Contains,
}

pub fn parse(xp: &str) -> Result<XPathPlan, String> {
    let xp = xp.trim();
    if xp.is_empty() {
        return Err("xpath_parse: empty xpath".to_string());
    }
    let mut rest = xp;
    let mut segments = Vec::new();
    let mut first = true;
    while !rest.is_empty() {
        let (mut axis, r) = if let Some(r) = rest.strip_prefix("//") {
            (Axis::Descendant, r)
        } else if let Some(r) = rest.strip_prefix('/') {
            (Axis::Child, r)
        } else {
            (Axis::Descendant, rest)
        };
        // 找到当前段的顶层 '/'（跳过方括号与引号内的内容）
        let mut i = 0usize;
        let bytes = r.as_bytes();
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        while i < bytes.len() {
            let ch = bytes[i] as char;
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    i += 1;
                }
                '[' => {
                    depth += 1;
                    i += 1;
                }
                ']' => {
                    depth -= 1;
                    i += 1;
                }
                '/' if depth == 0 => break,
                _ => i += 1,
            }
        }
        let seg_raw = &r[..i];
        // 轴前缀只在当前段内识别：`following-sibling::tag`
        let (seg, has_axis) = if let Some(pos) = seg_raw.find("::") {
            let ax = &seg_raw[..pos];
            if ax.contains('/') || ax.contains('[') {
                (seg_raw, false)
            } else {
                axis = match ax {
                    "following-sibling" => Axis::FollowingSibling,
                    "child" => Axis::Child,
                    "descendant" | "descendant-or-self" => Axis::Descendant,
                    other => return Err(format!("xpath_unsupported: axis::{other}")),
                };
                (&seg_raw[pos + 2..], true)
            }
        } else {
            (seg_raw, false)
        };
        let _ = has_axis;
        if seg.trim().is_empty() {
            return Err("xpath_parse: empty segment".to_string());
        }
        segments.push(parse_segment(axis, seg)?);
        rest = &r[i..];
        first = false;
        if rest.is_empty() {
            break;
        }
    }
    let _ = first;
    if segments.is_empty() {
        return Err("xpath_parse: empty xpath".to_string());
    }
    Ok(XPathPlan { segments })
}

fn split_predicates(seg: &str) -> Result<(String, Vec<String>), String> {
    let mut name = String::new();
    let mut preds = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut cur = String::new();
    for ch in seg.chars() {
        if let Some(q) = quote {
            if depth > 0 {
                cur.push(ch);
            }
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' if depth > 0 => {
                quote = Some(ch);
                cur.push(ch);
            }
            '[' => {
                if depth > 0 {
                    cur.push(ch);
                }
                depth += 1;
            }
            ']' => {
                depth -= 1;
                if depth == 0 {
                    preds.push(cur.trim().to_string());
                    cur.clear();
                } else if depth < 0 {
                    return Err("xpath_parse: unexpected ]".to_string());
                } else {
                    cur.push(ch);
                }
            }
            _ => {
                if depth > 0 {
                    cur.push(ch);
                } else {
                    name.push(ch);
                }
            }
        }
    }
    if depth != 0 {
        return Err("xpath_parse: unclosed [".to_string());
    }
    Ok((name.trim().to_string(), preds))
}

fn unquote(v: &str) -> String {
    let t = v.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn parse_segment(axis: Axis, seg: &str) -> Result<XPathSegment, String> {
    let (name, raw_preds) = split_predicates(seg)?;
    if name.is_empty() {
        return Err("xpath_parse: empty segment".to_string());
    }
    if name.contains('|') {
        return Err(format!("xpath_unsupported: union {name}"));
    }
    let node = if name == "*" {
        NodeTest::Any
    } else if name == "text()" {
        NodeTest::Text
    } else if let Some(attr) = name.strip_prefix('@') {
        if attr.is_empty() || attr.contains('(') {
            return Err(format!("xpath_unsupported: node test {name}"));
        }
        NodeTest::Attr(attr.to_string())
    } else if name.contains('(') || name.contains(' ') {
        return Err(format!("xpath_unsupported: node test {name}"));
    } else {
        NodeTest::Element(name.to_string())
    };
    let mut predicates = Vec::new();
    for p in raw_preds {
        predicates.push(parse_predicate(&p)?);
    }
    Ok(XPathSegment {
        axis,
        node,
        predicates,
    })
}

fn parse_predicate(p: &str) -> Result<Predicate, String> {
    let p = p.trim();
    if let Ok(idx) = p.parse::<i64>() {
        return Ok(Predicate::Index(idx));
    }
    if p == "last()" {
        return Ok(Predicate::Last);
    }
    if let Some(inner) = p
        .strip_prefix("contains(")
        .and_then(|x| x.strip_suffix(')'))
    {
        let (a, v) = inner
            .split_once(',')
            .ok_or_else(|| format!("xpath_unsupported: predicate {p}"))?;
        let a = a.trim();
        let Some(attr) = a.strip_prefix('@') else {
            return Err(format!("xpath_unsupported: predicate {p}"));
        };
        if attr.is_empty() {
            return Err(format!("xpath_unsupported: predicate {p}"));
        }
        let attr = attr.to_string();
        return Ok(Predicate::AttrCompare {
            attr,
            op: AttrOp::Contains,
            value: unquote(v),
        });
    }
    if let Some(inner) = p.strip_prefix("position()") {
        let inner = inner.trim();
        for (op, kind) in [("<=", 0), ("<", 1), ("=", 2)] {
            if let Some(num) = inner.strip_prefix(op) {
                let n = num
                    .trim()
                    .parse::<i64>()
                    .map_err(|_| format!("xpath_unsupported: predicate {p}"))?;
                return Ok(match kind {
                    0 => Predicate::PositionLe(n),
                    1 => Predicate::PositionLt(n),
                    _ => Predicate::PositionEq(n),
                });
            }
        }
        return Err(format!("xpath_unsupported: predicate {p}"));
    }
    if let Some(rest) = p.strip_prefix('@') {
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        let (attr, tail) = (rest[..end].to_string(), rest[end..].trim());
        if tail.is_empty() {
            return Ok(Predicate::AttrExists(attr));
        }
        for (op, kind) in [("!=", 1), ("^=", 2), ("$=", 3), ("*=", 4), ("=", 0)] {
            if let Some(v) = tail.strip_prefix(op) {
                let op = match kind {
                    1 => AttrOp::Ne,
                    2 => AttrOp::Prefix,
                    3 => AttrOp::Suffix,
                    4 => AttrOp::Contains,
                    _ => AttrOp::Eq,
                };
                return Ok(Predicate::AttrCompare {
                    attr,
                    op,
                    value: unquote(v),
                });
            }
        }
        return Err(format!("xpath_unsupported: predicate {p}"));
    }
    if p.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '*' || c == '-')
    {
        return Ok(Predicate::HasChild(p.to_string()));
    }
    Err(format!("xpath_unsupported: predicate {p}"))
}

mod xpath_eval;
pub use xpath_eval::{run, run_document};
