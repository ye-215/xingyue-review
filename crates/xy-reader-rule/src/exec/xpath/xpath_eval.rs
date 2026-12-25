//! XPath 子集求值：谓词过滤、位置步与文档结果输出。

use super::*;
use scraper::{ElementRef, Html};

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_positional(p: &Predicate) -> bool {
    matches!(
        p,
        Predicate::Index(_)
            | Predicate::PositionLt(_)
            | Predicate::PositionLe(_)
            | Predicate::PositionEq(_)
            | Predicate::Last
    )
}

fn predicate_holds(el: &ElementRef, pred: &Predicate) -> bool {
    match pred {
        Predicate::AttrExists(a) => el.value().attr(a).is_some(),
        Predicate::AttrCompare { attr, op, value } => {
            let Some(got) = el.value().attr(attr) else {
                return false;
            };
            match op {
                AttrOp::Eq => got == value,
                AttrOp::Ne => got != value,
                AttrOp::Prefix => got.starts_with(value.as_str()),
                AttrOp::Suffix => got.ends_with(value.as_str()),
                AttrOp::Contains => got.contains(value.as_str()),
            }
        }
        Predicate::HasChild(tag) => el
            .children()
            .filter_map(|n| ElementRef::wrap(n))
            .any(|c| c.value().name() == tag),
        _ => true,
    }
}

fn apply_positional<'a>(mut next: Vec<ElementRef<'a>>, preds: &[Predicate]) -> Vec<ElementRef<'a>> {
    for pred in preds {
        match pred {
            Predicate::Index(n) => {
                let len = next.len() as i64;
                let real = if *n < 0 { len + *n } else { *n - 1 };
                next = if real >= 0 && real < len {
                    vec![next[real as usize]]
                } else {
                    vec![]
                };
            }
            Predicate::PositionLt(n) => {
                next = next
                    .into_iter()
                    .enumerate()
                    .filter(|(i, _)| (*i as i64) < n - 1)
                    .map(|(_, e)| e)
                    .collect()
            }
            Predicate::PositionLe(n) => {
                next = next
                    .into_iter()
                    .enumerate()
                    .filter(|(i, _)| (*i as i64) < *n)
                    .map(|(_, e)| e)
                    .collect()
            }
            Predicate::PositionEq(n) => {
                next = next
                    .into_iter()
                    .enumerate()
                    .filter(|(i, _)| (*i as i64) == n - 1)
                    .map(|(_, e)| e)
                    .collect()
            }
            Predicate::Last => next = next.pop().into_iter().collect(),
            _ => {}
        }
    }
    next
}

fn apply_predicates<'a>(mut next: Vec<ElementRef<'a>>, preds: &[Predicate]) -> Vec<ElementRef<'a>> {
    next.retain(|el| {
        preds
            .iter()
            .filter(|p| !is_positional(p))
            .all(|p| predicate_holds(el, p))
    });
    apply_positional(next, preds)
}

/// 执行元素段（首段从 root，后续从当前集合）。
fn eval_element_segments<'a>(doc: &'a Html, segs: &[XPathSegment]) -> Vec<ElementRef<'a>> {
    let root = doc.root_element();
    let mut cur: Vec<ElementRef<'a>> = Vec::new();
    for (idx, seg) in segs.iter().enumerate() {
        let mut next: Vec<ElementRef<'a>> = Vec::new();
        let test = |el: &ElementRef<'a>| match &seg.node {
            NodeTest::Any => true,
            NodeTest::Element(name) => el.value().name() == name,
            _ => false,
        };
        if idx == 0 {
            let iter: Vec<ElementRef<'a>> = match seg.axis {
                Axis::Child => root
                    .children()
                    .filter_map(|n| ElementRef::wrap(n))
                    .collect(),
                _ => root
                    .descendants()
                    .filter_map(|n| ElementRef::wrap(n))
                    .collect(),
            };
            for el in iter {
                if test(&el) {
                    next.push(el);
                }
            }
        } else {
            for el in &cur {
                let cand: Vec<ElementRef<'a>> = match seg.axis {
                    Axis::FollowingSibling => el
                        .next_siblings()
                        .filter_map(|n| ElementRef::wrap(n))
                        .collect(),
                    Axis::Descendant => el
                        .descendants()
                        .filter_map(|n| ElementRef::wrap(n))
                        .collect(),
                    Axis::Child => el.children().filter_map(|n| ElementRef::wrap(n)).collect(),
                };
                for c in cand {
                    if test(&c) {
                        next.push(c);
                    }
                }
            }
        }
        cur = apply_predicates(next, &seg.predicates);
        if cur.is_empty() {
            break;
        }
    }
    cur
}

/// 在已解析文档上执行 XPath 子集。
pub fn run_document(doc: &Html, plan: &XPathPlan, list_mode: bool) -> Vec<String> {
    let Some(last) = plan.segments.last() else {
        return Vec::new();
    };
    if matches!(last.node, NodeTest::Text | NodeTest::Attr(_)) {
        let parent_segs = &plan.segments[..plan.segments.len() - 1];
        let parents = if parent_segs.is_empty() {
            doc.root_element()
                .descendants()
                .filter_map(|n| ElementRef::wrap(n))
                .collect::<Vec<_>>()
        } else {
            eval_element_segments(doc, parent_segs)
        };
        let mut out = Vec::new();
        match &last.node {
            NodeTest::Text => {
                for el in parents {
                    for node in el.children() {
                        if let Some(t) = node.value().as_text() {
                            let s = norm_ws(&t.text);
                            if !s.is_empty() {
                                out.push(s);
                            }
                        }
                    }
                }
            }
            NodeTest::Attr(attr) => {
                for el in parents {
                    if let Some(v) = el.value().attr(attr.as_str()) {
                        if !v.is_empty() {
                            out.push(v.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
        if !list_mode {
            return out.into_iter().take(1).collect();
        }
        return out;
    }
    let els = eval_element_segments(doc, &plan.segments);
    if els.is_empty() {
        return Vec::new();
    }
    if list_mode {
        els.iter().map(|e| e.html()).collect()
    } else {
        vec![norm_ws(&els[0].text().collect::<String>())]
    }
}

pub fn run(html: &str, xp: &str, list_mode: bool) -> Result<Vec<String>, String> {
    let plan = parse(xp)?;
    let doc = Html::parse_document(html);
    Ok(run_document(&doc, &plan, list_mode))
}
