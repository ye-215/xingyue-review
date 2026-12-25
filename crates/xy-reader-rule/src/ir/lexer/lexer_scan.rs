//! 词法扫描状态与 JS 尾段扫描辅助。

#[derive(Default)]
pub(super) struct ScanState {
    pub(super) quote: Option<char>,
    pub(super) escape: bool,
    pub(super) paren: i32,
    pub(super) square: i32,
    pub(super) curly: i32,
    pub(super) template: i32,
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
            && self.template == 0
    }
    #[allow(dead_code)]
    fn in_js(&self) -> bool {
        self.in_tag_js || self.in_js_tail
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
        if st.template > 0 {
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
            '<' if input[i..].starts_with("<js>") && st.template == 0 => {
                st.in_tag_js = true;
                i += 4;
            }
            '@' if input[i..].starts_with("@js:") && st.template == 0 => {
                st.in_js_tail = true;
                i += 4;
            }
            '{' if input[i..].starts_with("{{") => {
                st.template += 1;
                i += 2;
            }
            '}' if input[i..].starts_with("}}") && st.template > 0 => {
                st.template -= 1;
                i += 2;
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
            '}' if st.template > 0 => {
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
