use std::sync::{Arc, Mutex};

use regex::Regex;
use xy_reader_model::{
    Book, Chapter, ChapterTextFilterPort, FilteredChapterText, ReplaceRule, Rule, RuleKind,
};

use crate::source::RuleStore;

/// 替换净化执行器：每次加载章节时读取已启用规则并作用在标题/正文的展示副本上。
/// 原始正文缓存不被改写；规则修改后重新加载即可生效。
pub struct ReplaceRuleTextFilter {
    rules: Arc<dyn RuleStore>,
    cache: Mutex<Option<CompiledRulesCache>>,
}

struct CompiledRule {
    pattern: Option<Regex>,
    scope: Option<Regex>,
    exclude: Option<Regex>,
}

struct CompiledRulesCache {
    rules: Vec<ReplaceRule>,
    compiled: Vec<CompiledRule>,
}

impl ReplaceRuleTextFilter {
    pub fn new(rules: Arc<dyn RuleStore>) -> Self {
        Self {
            rules,
            cache: Mutex::new(None),
        }
    }

    fn compiled_for(&self, rules: &[ReplaceRule]) -> Vec<CompiledRule> {
        if let Ok(mut guard) = self.cache.lock() {
            if let Some(cache) = guard.as_ref() {
                if cache.rules == rules {
                    return cache.compiled.clone();
                }
            }
            let compiled: Vec<CompiledRule> = rules
                .iter()
                .map(|rule| CompiledRule {
                    pattern: compile_non_empty(rule.is_regex, &rule.pattern),
                    scope: compile_scope(&rule.scope),
                    exclude: compile_scope(&rule.exclude_scope),
                })
                .collect();
            *guard = Some(CompiledRulesCache {
                rules: rules.to_vec(),
                compiled: compiled.clone(),
            });
            return compiled;
        }
        rules
            .iter()
            .map(|rule| CompiledRule {
                pattern: compile_non_empty(rule.is_regex, &rule.pattern),
                scope: compile_scope(&rule.scope),
                exclude: compile_scope(&rule.exclude_scope),
            })
            .collect()
    }
}

fn compile_non_empty(is_regex: bool, pattern: &str) -> Option<Regex> {
    if !is_regex || pattern.is_empty() {
        return None;
    }
    Regex::new(pattern).ok()
}

fn compile_scope(scope: &str) -> Option<Regex> {
    let trimmed = scope.trim();
    if trimmed.is_empty() {
        return None;
    }
    Regex::new(trimmed).ok()
}

impl Clone for CompiledRule {
    fn clone(&self) -> Self {
        Self {
            pattern: self.pattern.clone(),
            scope: self.scope.clone(),
            exclude: self.exclude.clone(),
        }
    }
}

impl ChapterTextFilterPort for ReplaceRuleTextFilter {
    fn enabled_rule_count(&self) -> usize {
        self.rules
            .list_rules(RuleKind::Replace)
            .map(|rules| {
                rules
                    .into_iter()
                    .filter(|rule| matches!(rule, Rule::Replace(rule) if rule.is_enabled))
                    .count()
            })
            .unwrap_or(0)
    }

    fn filter_chapter(
        &self,
        _book: &Book,
        chapter: &Chapter,
        title: &str,
        text: &str,
    ) -> FilteredChapterText {
        let Ok(rules) = self.rules.list_rules(RuleKind::Replace) else {
            return FilteredChapterText {
                title: title.to_string(),
                text: text.to_string(),
                warning: Some("替换规则读取失败，已跳过正文净化".into()),
            };
        };
        let replace_rules: Vec<ReplaceRule> = rules
            .into_iter()
            .filter_map(|rule| match rule {
                Rule::Replace(rule) if rule.is_enabled => Some(rule),
                _ => None,
            })
            .collect();
        let compiled = self.compiled_for(&replace_rules);
        apply_replace_rules(&replace_rules, &compiled, chapter, title, text)
    }
}

fn apply_replace_rules(
    rules: &[ReplaceRule],
    compiled: &[CompiledRule],
    chapter: &Chapter,
    title: &str,
    text: &str,
) -> FilteredChapterText {
    let mut output_title = title.to_string();
    let mut output_text = text.to_string();
    let mut invalid_rules = 0usize;
    for (rule, compiled) in rules.iter().zip(compiled.iter()) {
        // GAP-032：历史/外部空模式跳过并计入告警，避免字面量/空正则在每个字符边界插入膨胀。
        if rule.pattern.is_empty() {
            invalid_rules += 1;
            continue;
        }
        if !scope_matches(rule, compiled, &chapter.title, &mut invalid_rules) {
            continue;
        }
        if rule.is_regex {
            let Some(pattern) = compiled.pattern.as_ref() else {
                // 非法正则跳过，不影响其余规则与章节可读性，但把降级原因交给顶部警告条。
                invalid_rules += 1;
                continue;
            };
            if rule.scope_title {
                output_title = pattern
                    .replace_all(&output_title, rule.replacement.as_str())
                    .into_owned();
            }
            if rule.scope_content {
                output_text = pattern
                    .replace_all(&output_text, rule.replacement.as_str())
                    .into_owned();
            }
        } else {
            if rule.scope_title {
                output_title = output_title.replace(&rule.pattern, &rule.replacement);
            }
            if rule.scope_content {
                output_text = output_text.replace(&rule.pattern, &rule.replacement);
            }
        }
    }
    FilteredChapterText {
        title: output_title,
        text: output_text,
        warning: (invalid_rules > 0)
            .then(|| format!("部分替换规则无效，已跳过（{invalid_rules} 条）")),
    }
}

/// scope / exclude_scope 按章节标题正则判断：不满足包含范围或被排除范围命中时跳过规则。
fn scope_matches(
    rule: &ReplaceRule,
    compiled: &CompiledRule,
    chapter_title: &str,
    invalid_rules: &mut usize,
) -> bool {
    if !rule.scope.trim().is_empty() {
        let Some(scope) = compiled.scope.as_ref() else {
            *invalid_rules += 1;
            return false;
        };
        if !scope.is_match(chapter_title) {
            return false;
        }
    }
    if !rule.exclude_scope.trim().is_empty() {
        let Some(exclude) = compiled.exclude.as_ref() else {
            *invalid_rules += 1;
            return false;
        };
        if exclude.is_match(chapter_title) {
            return false;
        }
    }
    true
}
