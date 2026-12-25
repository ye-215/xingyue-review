//! 规则词法切分（XY-SPEC-005 v0.2 §3.1 / XY-PLAN-013 §5.1）：切分感知引号、括号、注释与 JS 代码块。
//! 禁止裸 `split`；333 源（7.5%）在 `@js:` 后 200 字符内出现 `##` 或 `||`。

mod lexer_scan;
pub use lexer_scan::find_top_level;
use lexer_scan::{next_char, scan_comment, scan_js_tail_byte, ScanState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub code: &'static str,
    pub message: String,
    pub start: usize,
    pub end: usize,
}

impl LexError {
    pub fn new(code: &'static str, message: impl Into<String>, start: usize, end: usize) -> Self {
        Self {
            code,
            message: message.into(),
            start,
            end,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned {
    pub start: usize,
    pub text: String,
}

/// 顶层切分（按 `sep`）。`sep` 常见：`||`、`&&`、`%%`、`##`。
/// - JS 代码块 `<js>...</js>` 与 `@js:`/`js:` 尾部：保护 `||`/`&&`/`%%`/`@@`；允许顶层 `##` 作为替换分隔；
/// - 引号（`'` `"` `` ` ``，含反斜杠转义）、圆/方/花括号、`{{...}}` 模板保护分隔符；
/// - JS 内的 `//` 行注释与 `/* */` 块注释保护分隔符；
/// - 引号/括号/`{{`/`<js>` 不闭合返回 `LexError`（编译期诊断用）。
pub fn split_top(input: &str, sep: &str) -> Result<Vec<Spanned>, LexError> {
    if sep.is_empty() {
        return Ok(vec![Spanned {
            start: 0,
            text: input.to_string(),
        }]);
    }
    let bytes = input.as_bytes();
    let len = input.len();
    let mut st = ScanState::default();
    let mut out: Vec<Spanned> = Vec::new();
    let mut piece_start = 0usize;
    let mut i = 0usize;
    while i < len {
        if st.in_tag_js {
            if input[i..].starts_with("</js>") {
                st.in_tag_js = false;
                i += 5;
            } else {
                i += next_char(input, i).map(|(_, n)| n).unwrap_or(1);
            }
            continue;
        }
        if st.in_js_tail {
            // 与旧引擎一致：`##` 在 `@js:` 尾部无条件作为替换分隔（旧 split_top 不跟踪 JS 内引号/括号）。
            if sep == "##" && input[i..].starts_with("##") {
                out.push(Spanned {
                    start: piece_start,
                    text: input[piece_start..i].to_string(),
                });
                i += 2;
                piece_start = i;
                continue;
            }
            scan_js_tail_byte(input, &mut i, &mut st);
            continue;
        }
        if st.template > 0 {
            // 模板内部按旧引擎语义只认首个 `}}`，不解析引号/括号/分隔符
            if input[i..].starts_with("{{") {
                st.template += 1;
                i += 2;
            } else if input[i..].starts_with("}}") {
                st.template -= 1;
                i += 2;
            } else {
                i += next_char(input, i).map(|(_, n)| n).unwrap_or(1);
            }
            continue;
        }
        // 正常规则文本
        if let Some(q) = st.quote {
            let (ch, n) = match next_char(input, i) {
                Some(v) => v,
                None => break,
            };
            if st.escape {
                st.escape = false;
            } else if ch == '\\' {
                st.escape = true;
            } else if ch == q {
                st.quote = None;
            } else if q == '`' {
                // 模板字符串里的 ${...} 不参与规则分隔；简单跳过
            }
            i += n;
            continue;
        }
        if st.line_comment || st.block_comment {
            scan_comment(input, &mut i, &mut st);
            continue;
        }
        if st.at_top()
            && input[i..].starts_with(sep)
            && !(sep == "##" && input[i..].starts_with("###") && false)
        {
            out.push(Spanned {
                start: piece_start,
                text: input[piece_start..i].to_string(),
            });
            i += sep.len();
            piece_start = i;
            continue;
        }
        let (ch, n) = match next_char(input, i) {
            Some(v) => v,
            None => break,
        };
        match ch {
            '\'' | '"' | '`' => {
                st.quote = Some(ch);
                i += n;
            }
            '<' if input[i..].starts_with("<js>") && st.template == 0 => {
                st.in_tag_js = true;
                i += 4;
            }
            '@' if input[i..].starts_with("@js:") && st.template == 0 => {
                st.in_js_tail = true;
                i += 4;
            }
            'j' if st.at_top()
                && input[i..].starts_with("js:")
                && input[piece_start..i].trim().is_empty() =>
            {
                st.in_js_tail = true;
                i += 3;
            }
            '{' => {
                if input[i..].starts_with("{{") {
                    st.template += 1;
                    i += 2;
                } else {
                    st.curly += 1;
                    i += n;
                }
            }
            '}' => {
                if input[i..].starts_with("}}") && st.template > 0 {
                    st.template -= 1;
                    i += 2;
                } else if st.template > 0 {
                    // 模板表达式内部的花括号属于 JS/对象字面量，不参与顶层计数
                    i += n;
                } else if st.curly > 0 {
                    st.curly -= 1;
                    i += n;
                } else {
                    i += n;
                }
            }
            '(' => {
                st.paren += 1;
                i += n;
            }
            ')' => {
                st.paren -= 1;
                if st.paren < 0 {
                    return Err(LexError::new("unbalanced_bracket", "多余的 ')'", i, i + 1));
                }
                i += n;
            }
            '[' => {
                st.square += 1;
                i += n;
            }
            ']' => {
                st.square -= 1;
                if st.square < 0 {
                    return Err(LexError::new("unbalanced_bracket", "多余的 ']'", i, i + 1));
                }
                i += n;
            }
            _ => i += n,
        }
        let _ = bytes;
    }
    if st.in_tag_js {
        return Err(LexError::new(
            "unclosed_js_tag",
            "<js> 缺少 </js>",
            len,
            len,
        ));
    }
    let js_rule =
        input.contains("@js:") || input.contains("<js>") || input.trim_start().starts_with("js:");
    if let Some(q) = st.quote {
        // 模板型/JS 型规则的正文可含 HTML/JSON/正则字面量引号，旧引擎不做引号校验；
        // 仅对纯规则保留严格诊断。
        if !js_rule && !input.contains("{{") && !input.contains("{$") {
            return Err(LexError::new(
                "unclosed_quote",
                format!("引号 {q} 未闭合"),
                len,
                len,
            ));
        }
    }
    if st.line_comment || st.block_comment {
        // JS 注释允许到规则末尾；不视为错误
    }
    if (st.paren != 0 || st.square != 0 || st.curly != 0) && !js_rule {
        return Err(LexError::new(
            "unbalanced_bracket",
            format!(
                "括号未闭合：()={} []= {} {{}}={}",
                st.paren, st.square, st.curly
            ),
            len,
            len,
        ));
    }
    if st.template != 0 {
        return Err(LexError::new(
            "unclosed_template",
            "{{ 模板未闭合",
            len,
            len,
        ));
    }
    out.push(Spanned {
        start: piece_start,
        text: input[piece_start..].to_string(),
    });
    Ok(out)
}
