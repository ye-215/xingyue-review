//! 正则三档（XY-SPEC-005 v0.2 §3.3）：
//! - 档 1：线性安全子集 → `regex` crate；
//! - 档 2：lookaround / 反向引用等回溯特性 → `fancy_regex`，带回溯步数预算；
//! - 档 3：两档均编译失败 → 编译期诊断（不再像旧引擎那样静默按字面量替换）。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

/// `fancy_regex` 档默认回溯预算（S-3 实测后回填 XY-ENG-002 v1.1 allowlist 复审条件）。
pub const DEFAULT_FANCY_BACKTRACK_LIMIT: usize = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexTier {
    Linear,
    Fancy,
}

#[derive(Debug, Clone)]
pub struct RegexBudget {
    pub backtrack_limit: usize,
}

impl Default for RegexBudget {
    fn default() -> Self {
        Self {
            backtrack_limit: DEFAULT_FANCY_BACKTRACK_LIMIT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegexRuntimeError {
    BudgetExceeded(String),
    Engine(String),
}

impl std::fmt::Display for RegexRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegexRuntimeError::BudgetExceeded(m) => write!(f, "regex_budget_exceeded: {m}"),
            RegexRuntimeError::Engine(m) => write!(f, "regex_engine: {m}"),
        }
    }
}

#[derive(Debug)]
pub struct CompiledRegex {
    pattern: String,
    tier: RegexTier,
    linear: Option<Regex>,
    fancy: Option<FancyRegex>,
}

/// 编译错误 → 稳定诊断码：`regex_unsupported`（Java 特性暂不支持）或 `regex_invalid`。
pub fn regex_error_code(err: &str) -> &'static str {
    if err.starts_with("regex_unsupported:") {
        "regex_unsupported"
    } else {
        "regex_invalid"
    }
}

/// Java 正则特性对照表（XY-SPEC-005 v0.2 校订 1 §3.3）：检出本引擎两档都不支持的
/// 构造，编译期给 `regex_unsupported`，绝不静默降级成字面量。
fn detect_unsupported(pattern: &str) -> Option<&'static str> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0usize;
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            if let Some(&n) = chars.get(i + 1) {
                match n {
                    'Q' => return Some("\\Q...\\E"),
                    'E' => return Some("\\E"),
                    'G' => return Some("\\G"),
                    'k' => return Some("\\k<name>"),
                    'R' => return Some("\\R"),
                    'h' | 'H' | 'V' => return Some("\\h/\\H/\\V"),
                    _ => {}
                }
            }
            i += 2;
            continue;
        }
        if in_class {
            if c == ']' {
                in_class = false;
            } else if c == '&' && chars.get(i + 1) == Some(&'&') {
                return Some("[a&&b] intersection");
            }
            i += 1;
            continue;
        }
        match c {
            '[' => in_class = true,
            '*' | '+' | '?' if chars.get(i + 1) == Some(&'+') => {
                return Some("possessive quantifier");
            }
            '{' => {
                // `{m,n}+` 形式
                let mut j = i + 1;
                let mut closed = false;
                while j < chars.len() {
                    if chars[j] == '}' {
                        closed = chars.get(j + 1) == Some(&'+');
                        break;
                    }
                    if !(chars[j].is_ascii_digit() || chars[j] == ',' || chars[j] == ' ') {
                        break;
                    }
                    j += 1;
                }
                if closed {
                    return Some("possessive quantifier");
                }
            }
            '(' if chars.get(i + 1) == Some(&'?') => {
                let rest: String = chars[i + 2..].iter().take(2).collect();
                if rest.starts_with('>') {
                    return Some("atomic group");
                }
                if rest.starts_with('(') {
                    return Some("conditional group");
                }
                if rest.starts_with('|') {
                    return Some("branch reset group");
                }
                if rest.starts_with('#') {
                    return Some("comment group");
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Java `Matcher.appendReplacement` 风格替换串 → Rust/fancy replacement 语法。
/// 关键差异：Java `$1x` 是“组 1 + 字面量 x”，Rust 会解析成名为 `1x` 的组；
/// 这里统一输出 `${1}x`，并把 Java 的 `\\$`/`\\\\` 转义转成字面量。
fn java_replacement_to_rust(rep: &str) -> String {
    let chars: Vec<char> = rep.chars().collect();
    let mut out = String::with_capacity(rep.len() + 8);
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            if let Some(&n) = chars.get(i + 1) {
                match n {
                    '$' => out.push_str("$$"),
                    '\\' => out.push('\\'),
                    other => out.push(other),
                }
                i += 2;
            } else {
                out.push('\\');
                i += 1;
            }
            continue;
        }
        if c == '$' {
            if chars.get(i + 1) == Some(&'$') {
                out.push_str("$$");
                i += 2;
                continue;
            }
            if chars.get(i + 1) == Some(&'{') {
                // 已是 `${name}` 形式，原样保留。
                let mut j = i + 2;
                while j < chars.len() && chars[j] != '}' {
                    j += 1;
                }
                if j < chars.len() {
                    out.extend(chars[i..=j].iter());
                    i = j + 1;
                    continue;
                }
            }
            if let Some(&n) = chars.get(i + 1) {
                if n.is_ascii_digit() {
                    let mut j = i + 1;
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                    out.push_str("${");
                    out.extend(chars[i + 1..j].iter());
                    out.push('}');
                    i = j;
                    continue;
                }
                if n == '_' || n.is_alphabetic() {
                    let mut j = i + 1;
                    while j < chars.len() && (chars[j] == '_' || chars[j].is_alphanumeric()) {
                        j += 1;
                    }
                    out.extend(chars[i..j].iter());
                    i = j;
                    continue;
                }
            }
            out.push_str("$$");
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

impl CompiledRegex {
    /// 先试线性安全子集，再退到 fancy_regex（带预算）；都失败返回错误（调用方转编译诊断）。
    pub fn compile(pattern: &str, budget: &RegexBudget) -> Result<Self, String> {
        if let Some(feature) = detect_unsupported(pattern) {
            return Err(format!("regex_unsupported: {feature}"));
        }
        if let Ok(re) = Regex::new(pattern) {
            return Ok(Self {
                pattern: pattern.to_string(),
                tier: RegexTier::Linear,
                linear: Some(re),
                fancy: None,
            });
        }
        let built = fancy_regex::RegexBuilder::new(pattern)
            .backtrack_limit(budget.backtrack_limit)
            .build();
        match built {
            Ok(re) => Ok(Self {
                pattern: pattern.to_string(),
                tier: RegexTier::Fancy,
                linear: None,
                fancy: Some(re),
            }),
            Err(e) => {
                let msg = e.to_string();
                if msg.to_lowercase().contains("not supported") {
                    Err(format!("regex_unsupported: {msg}"))
                } else {
                    Err(format!("regex_invalid: {msg}"))
                }
            }
        }
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    pub fn tier(&self) -> RegexTier {
        self.tier
    }

    pub fn is_match(&self, text: &str) -> Result<bool, RegexRuntimeError> {
        match (&self.linear, &self.fancy) {
            (Some(re), _) => Ok(re.is_match(text)),
            (_, Some(re)) => re
                .is_match(text)
                .map_err(|e| RegexRuntimeError::Engine(e.to_string())),
            _ => Ok(false),
        }
    }

    /// 返回所有匹配的捕获组（组 0 为整体匹配；未参与组为 None）。
    pub fn captures_iter(&self, text: &str) -> Result<Vec<Vec<Option<String>>>, RegexRuntimeError> {
        let mut out = Vec::new();
        match (&self.linear, &self.fancy) {
            (Some(re), _) => {
                for caps in re.captures_iter(text) {
                    let n = caps.len();
                    let mut groups = Vec::with_capacity(n);
                    for i in 0..n {
                        groups.push(caps.get(i).map(|m| m.as_str().to_string()));
                    }
                    out.push(groups);
                }
            }
            (_, Some(re)) => {
                for caps in re.captures_iter(text) {
                    let caps = caps.map_err(map_fancy_err)?;
                    let n = caps.len();
                    let mut groups = Vec::with_capacity(n);
                    for i in 0..n {
                        groups.push(caps.get(i).map(|m| m.as_str().to_string()));
                    }
                    out.push(groups);
                }
            }
            _ => {}
        }
        Ok(out)
    }

    /// 全部替换（Legado `##regex##replacement` 语义，`$1` 引用捕获组）。
    pub fn replace_all(&self, text: &str, replacement: &str) -> Result<String, RegexRuntimeError> {
        let rust_rep = java_replacement_to_rust(replacement);
        match (&self.linear, &self.fancy) {
            (Some(re), _) => Ok(re.replace_all(text, rust_rep.as_str()).into_owned()),
            (_, Some(re)) => re
                .try_replacen(text, 0, rust_rep.as_str())
                .map(|c| c.into_owned())
                .map_err(map_fancy_err),
            _ => Ok(text.to_string()),
        }
    }
}

fn map_fancy_err(e: fancy_regex::Error) -> RegexRuntimeError {
    let msg = e.to_string();
    if msg.to_lowercase().contains("backtrack") || msg.to_lowercase().contains("limit") {
        RegexRuntimeError::BudgetExceeded(msg)
    } else {
        RegexRuntimeError::Engine(msg)
    }
}
