//! 词法扫描状态与 JS 尾段扫描辅助。

#[derive(Default)]
pub(super) struct ScanState {
    pub(super) quote: Option<char>,
    pub(super) escape: bool,
    pub(super) paren: i32,
    pub(super) square: i32,
    pub(super) curly: i32,
    pub(super) in_tag_js: bool,
    pub(super) in_js_tail: bool,
    pub(super) line_comment: bool,
    pub(super) block_comment: bool,
}

impl ScanState {
    pub(super) fn at_top(&self) -> bool {
        self.quote.is_none()
            && !self.line_comment
            && !self.block_comment
            && self.paren == 0
            && self.square == 0
            && self.curly == 0
    }
}

pub(super) fn next_char(input: &str, i: usize) -> Option<(char, usize)> {
    input[i..].chars().next().map(|c| (c, c.len_utf8()))
}

pub(super) fn scan_js_tail_byte(input: &str, i: &mut usize, st: &mut ScanState) {
    let rest = &input[*i..];
    let (ch, n) = match next_char(input, *i) {
        Some(v) => v,
        None => return,
    };
    if let Some(q) = st.quote {
        if st.escape {
            st.escape = false;
        } else if ch == '\\' {
            st.escape = true;
        } else if ch == q {
            st.quote = None;
        }
        *i += n;
        return;
    }
    if st.line_comment {
        if ch == '\n' {
            st.line_comment = false;
        }
        *i += n;
        return;
    }
    if st.block_comment {
        if rest.starts_with("*/") {
            st.block_comment = false;
            *i += 2;
        } else {
            *i += n;
        }
        return;
    }
    match ch {
        '\'' | '"' | '`' => {
            st.quote = Some(ch);
            *i += n;
        }
        '/' if rest.starts_with("//") => {
            st.line_comment = true;
            *i += 2;
        }
        '/' if rest.starts_with("/*") => {
            st.block_comment = true;
            *i += 2;
        }
        '(' => {
            st.paren += 1;
            *i += n;
        }
        ')' => {
            st.paren -= 1;
            *i += n;
        }
        '[' => {
            st.square += 1;
            *i += n;
        }
        ']' => {
            st.square -= 1;
            *i += n;
        }
        '{' => {
            st.curly += 1;
            *i += n;
        }
        '}' => {
            st.curly -= 1;
            *i += n;
        }
        _ => *i += n,
    }
}

pub(super) fn scan_comment(input: &str, i: &mut usize, st: &mut ScanState) {
    if *i >= input.len() {
        return;
    }
    let rest = &input[*i..];
    if st.line_comment {
        if rest.starts_with('\n') {
            st.line_comment = false;
        }
        *i += next_char(input, *i).map(|(_, n)| n).unwrap_or(1);
    } else if st.block_comment {
        if rest.starts_with("*/") {
            st.block_comment = false;
            *i += 2;
        } else {
            *i += next_char(input, *i).map(|(_, n)| n).unwrap_or(1);
        }
    }
}

/// 从 `{{` 之后的字节位置扫描模板结束，返回闭合 `}}` 首个 `}` 的字节索引。
/// 模板内按 JS 表达式处理：感知引号/转义、行/块注释与嵌套花括号，避免字符串里的 `}}` 提前闭合。
fn has_close_quote(input: &str, mut i: usize, q: char) -> bool {
    let mut esc = false;
    while i < input.len() {
        if !esc && input[i..].starts_with("}}") {
            return false;
        }
        let Some((ch, n)) = next_char(input, i) else {
            return false;
        };
        i += n;
        if esc {
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == q {
            return true;
        }
    }
    false
}

pub(crate) fn scan_template_end(input: &str, start: usize) -> Option<usize> {
    let mut i = start;
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut curly = 0i32;
    let mut prev_sig: Option<char> = None;
    while i < input.len() {
        let rest = &input[i..];
        if line_comment {
            let (ch, n) = next_char(input, i)?;
            if ch == '\n' {
                line_comment = false;
            }
            i += n;
            continue;
        }
        if block_comment {
            if rest.starts_with("*/") {
                block_comment = false;
                i += 2;
            } else {
                let (_, n) = next_char(input, i)?;
                i += n;
            }
            continue;
        }
        if let Some(q) = quote {
            let (ch, n) = next_char(input, i)?;
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == q {
                quote = None;
                prev_sig = Some(q);
            }
            i += n;
            continue;
        }
        // 单行模板里的 `//div/a` 是 XPath；只有后续存在换行时才按 JS 行注释跳过。
        if rest.starts_with("//") {
            let nl = rest.find('\n');
            let kind = nl.is_some() && rest.find("}}").map_or(true, |end| nl.unwrap_or(0) < end);
            if kind {
                line_comment = true;
                i += 2;
            } else {
                // 成对消费 `//`，避免第二个 `/` 与后续 `*` 被误判为块注释（如 `//*[@class]`）。
                i += 2;
                prev_sig = Some('/');
            }
            continue;
        }
        if rest.starts_with("/*") {
            block_comment = true;
            i += 2;
            continue;
        }
        // 正则字面量：跳过其中的引号/花括号，避免 `/['"]/` 破坏字符串状态机。
        let regex_ok = matches!(
            prev_sig,
            None | Some('(')
                | Some('=')
                | Some(':')
                | Some(',')
                | Some('[')
                | Some('!')
                | Some('&')
                | Some('|')
                | Some('?')
                | Some('{')
                | Some('}')
                | Some(';')
        );
        if rest.starts_with('/') && !rest.starts_with("//") && !rest.starts_with("/*") && regex_ok {
            i += 1;
            let mut in_class = false;
            let mut esc = false;
            while i < input.len() {
                let (ch, n) = next_char(input, i)?;
                i += n;
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '[' {
                    in_class = true;
                } else if ch == ']' {
                    in_class = false;
                } else if ch == '/' && !in_class {
                    break;
                } else if ch == '\n' {
                    break;
                }
            }
            prev_sig = Some('/');
            continue;
        }
        let (ch, n) = next_char(input, i)?;
        let quote_ok = matches!(
            prev_sig,
            None | Some('(')
                | Some('=')
                | Some(':')
                | Some(',')
                | Some('[')
                | Some('!')
                | Some('&')
                | Some('|')
                | Some('?')
                | Some('{')
                | Some('}')
                | Some(';')
                | Some('+')
                | Some('-')
                | Some('*')
                | Some('%')
                | Some('^')
                | Some('~')
                | Some('<')
                | Some('>')
        );
        match ch {
            '\'' | '"' | '`' if quote_ok && has_close_quote(input, i + n, ch) => quote = Some(ch),
            '{' => {
                curly += 1;
                prev_sig = Some('{');
            }
            '}' => {
                if curly > 0 {
                    curly -= 1;
                    prev_sig = Some('}');
                } else if rest.starts_with("}}") {
                    return Some(i);
                } else {
                    prev_sig = Some('}');
                }
            }
            c if !c.is_whitespace() => prev_sig = Some(c),
            _ => {}
        }
        i += n;
    }
    None
}

/// 查找顶层未受保护的子串位置（如 `@js:`、`@put:{`、`@get:{`）。返回字节起点。
pub fn find_top_level(input: &str, needle: &str) -> Option<usize> {
    let len = input.len();
    let mut st = ScanState::default();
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
            // JS 尾段是黑盒：只有 `##` 作为尾替换分隔；`@put`/`@get` 等指令
            // 出现在 JS 文本内时不从脚本中抽出，由编译上下文校验拒绝。
            if needle == "##" && input[i..].starts_with(needle) {
                return Some(i);
            }
            scan_js_tail_byte(input, &mut i, &mut st);
            continue;
        }
        if st.at_top() && input[i..].starts_with(needle) {
            return Some(i);
        }
        let (ch, n) = match next_char(input, i) {
            Some(v) => v,
            None => break,
        };
        if let Some(q) = st.quote {
            if st.escape {
                st.escape = false;
            } else if ch == '\\' {
                st.escape = true;
            } else if ch == q {
                st.quote = None;
            }
            i += n;
            continue;
        }
        if st.line_comment || st.block_comment {
            scan_comment(input, &mut i, &mut st);
            continue;
        }
        match ch {
            '\'' | '"' | '`' => {
                st.quote = Some(ch);
                i += n;
            }
            '<' if input[i..].starts_with("<js>") => {
                st.in_tag_js = true;
                i += 4;
            }
            '@' if input[i..].starts_with("@js:") => {
                st.in_js_tail = true;
                i += 4;
            }
            '{' if input[i..].starts_with("{{") => {
                let Some(end) = scan_template_end(input, i + 2) else {
                    return None;
                };
                i = end + 2;
            }
            '(' => {
                st.paren += 1;
                i += n;
            }
            ')' => {
                st.paren -= 1;
                i += n;
            }
            '[' => {
                st.square += 1;
                i += n;
            }
            ']' => {
                st.square -= 1;
                i += n;
            }
            '{' => {
                st.curly += 1;
                i += n;
            }
            '}' => {
                if st.curly > 0 {
                    st.curly -= 1;
                }
                i += n;
            }
            _ => i += n,
        }
    }
    None
}
