use std::sync::Arc;

use xy_reader_model::{
    DictRule, DictionaryLookupResult, DictionaryRepository, DictionaryRuleFailure, ReadingError,
    Rule, RuleKind, RuleRepository, SourceCancel,
};

use super::dictionary_rule_executor::DictionaryRuleExecutor;

/// 词典查词仓储：按启用顺序（sort_order ASC, name ASC）执行规则，
/// 跳过禁用规则，首条命中短路，其余失败收集到结构化错误。
pub struct DefaultDictionaryRepository {
    rules: Arc<dyn RuleRepository>,
    executor: Arc<dyn DictionaryRuleExecutor>,
}

impl DefaultDictionaryRepository {
    pub fn new(rules: Arc<dyn RuleRepository>, executor: Arc<dyn DictionaryRuleExecutor>) -> Self {
        Self { rules, executor }
    }
}

impl DictionaryRepository for DefaultDictionaryRepository {
    fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> {
        self.lookup_with_cancel(query, &SourceCancel::new())
    }

    fn lookup_with_cancel(
        &self,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<DictionaryLookupResult, ReadingError> {
        if cancel.is_cancelled() {
            return Err(ReadingError::InvalidInput("查词已取消".into()));
        }
        let mut rules: Vec<DictRule> = self
            .rules
            .list_rules(RuleKind::Dict)?
            .into_iter()
            .filter_map(|rule| match rule {
                Rule::Dict(rule) if rule.is_enabled => Some(rule),
                _ => None,
            })
            .collect();
        rules.sort_by(|a, b| {
            a.sort_order
                .cmp(&b.sort_order)
                .then_with(|| a.name.cmp(&b.name))
        });

        if rules.is_empty() {
            return Ok(DictionaryLookupResult {
                query: query.to_string(),
                matched: None,
                attempted_rules: 0,
            });
        }

        let mut attempted_rules = 0u32;
        let mut failures = Vec::new();
        for rule in &rules {
            if cancel.is_cancelled() {
                return Err(ReadingError::InvalidInput("查词已取消".into()));
            }
            attempted_rules += 1;
            match self.executor.execute_with_cancel(rule, query, cancel) {
                Ok(Some(matched)) => {
                    return Ok(DictionaryLookupResult {
                        query: query.to_string(),
                        matched: Some(matched),
                        attempted_rules,
                    });
                }
                Ok(None) => {}
                Err(message) => failures.push(DictionaryRuleFailure {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    message,
                }),
            }
        }

        if failures.is_empty() {
            Ok(DictionaryLookupResult {
                query: query.to_string(),
                matched: None,
                attempted_rules,
            })
        } else {
            Err(ReadingError::RuleFailed { failures })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use xy_reader_model::{
        DictRuleInput, DictionaryMatch, ReplaceRule, ReplaceRuleInput, TxtTocRule, TxtTocRuleInput,
    };

    use super::*;
    use crate::dictionary::FixtureDictionaryExecutor;

    #[derive(Default)]
    struct MemoryRules {
        dicts: Mutex<Vec<DictRule>>,
        next: Mutex<i64>,
    }

    impl MemoryRules {
        fn with_dicts(dicts: Vec<DictRule>) -> Self {
            Self {
                dicts: Mutex::new(dicts),
                next: Mutex::new(1),
            }
        }

        fn push(&self, name: &str, url_rule: &str, sort_order: i64, is_enabled: bool) {
            let mut next = self.next.lock().unwrap();
            let id = format!("d{next}");
            *next += 1;
            self.dicts.lock().unwrap().push(DictRule {
                id,
                name: name.to_string(),
                url_rule: url_rule.to_string(),
                show_rule: String::new(),
                is_enabled,
                sort_order,
            });
        }
    }

    impl RuleRepository for MemoryRules {
        fn list_rules(&self, kind: RuleKind) -> Result<Vec<Rule>, ReadingError> {
            assert_eq!(kind, RuleKind::Dict);
            Ok(self
                .dicts
                .lock()
                .unwrap()
                .iter()
                .cloned()
                .map(Rule::Dict)
                .collect())
        }

        fn save_replace_rule(
            &self,
            _input: &ReplaceRuleInput,
            _now_ms: i64,
        ) -> Result<ReplaceRule, ReadingError> {
            unreachable!("not used by dictionary lookup tests")
        }

        fn save_txt_toc_rule(
            &self,
            _input: &TxtTocRuleInput,
            _now_ms: i64,
        ) -> Result<TxtTocRule, ReadingError> {
            unreachable!("not used by dictionary lookup tests")
        }

        fn save_dict_rule(
            &self,
            input: &DictRuleInput,
            _now_ms: i64,
        ) -> Result<DictRule, ReadingError> {
            let mut dicts = self.dicts.lock().unwrap();
            if let Some(id) = input.id.as_deref() {
                let rule = dicts
                    .iter_mut()
                    .find(|rule| rule.id == id)
                    .ok_or_else(|| ReadingError::InvalidInput("rule not found".into()))?;
                rule.name = input.name.clone();
                rule.url_rule = input.url_rule.clone();
                rule.show_rule = input.show_rule.clone();
                rule.is_enabled = input.is_enabled;
                rule.sort_order = input.sort_order;
                return Ok(rule.clone());
            }
            let mut next = self.next.lock().unwrap();
            let rule = DictRule {
                id: format!("d{next}"),
                name: input.name.clone(),
                url_rule: input.url_rule.clone(),
                show_rule: input.show_rule.clone(),
                is_enabled: input.is_enabled,
                sort_order: input.sort_order,
            };
            *next += 1;
            dicts.push(rule.clone());
            Ok(rule)
        }

        fn delete_rule(&self, kind: RuleKind, rule_id: &str) -> Result<bool, ReadingError> {
            assert_eq!(kind, RuleKind::Dict);
            let mut dicts = self.dicts.lock().unwrap();
            let before = dicts.len();
            dicts.retain(|rule| rule.id != rule_id);
            Ok(before != dicts.len())
        }

        fn set_rule_enabled(
            &self,
            kind: RuleKind,
            rule_id: &str,
            is_enabled: bool,
            _now_ms: i64,
        ) -> Result<bool, ReadingError> {
            assert_eq!(kind, RuleKind::Dict);
            let mut dicts = self.dicts.lock().unwrap();
            if let Some(rule) = dicts.iter_mut().find(|rule| rule.id == rule_id) {
                rule.is_enabled = is_enabled;
                return Ok(true);
            }
            Ok(false)
        }
    }

    fn repo() -> (Arc<MemoryRules>, DefaultDictionaryRepository) {
        let rules = Arc::new(MemoryRules::default());
        let repo =
            DefaultDictionaryRepository::new(rules.clone(), Arc::new(FixtureDictionaryExecutor));
        (rules, repo)
    }

    #[test]
    fn no_enabled_rules_returns_attempted_zero_not_error() {
        let (rules, repo) = repo();
        rules.push("禁用夹具", "fixture://dict", 1, false);
        let result = repo.lookup("星阅").unwrap();
        assert_eq!(result.matched, None);
        assert_eq!(result.attempted_rules, 0);
        assert_eq!(result.query, "星阅");
    }

    #[test]
    fn orders_by_sort_order_then_name_and_short_circuits_first_hit() {
        let (rules, repo) = repo();
        rules.push("二规则", "fixture://dict", 2, true);
        rules.push("一规则", "fixture://dict", 2, true);
        rules.push("先手规则", "fixture://dict", 1, true);
        let result = repo.lookup("星阅").unwrap();
        let matched = result.matched.unwrap();
        assert_eq!(matched.rule_name, "先手规则");
        assert_eq!(result.attempted_rules, 1);

        // 排序相同时按名称升序：停用先手规则后，一规则在二规则之前命中。
        let first_id = rules.dicts.lock().unwrap()[2].id.clone();
        rules
            .set_rule_enabled(RuleKind::Dict, &first_id, false, 1)
            .unwrap();
        let result = repo.lookup("剑意").unwrap();
        let matched = result.matched.unwrap();
        assert_eq!(matched.rule_name, "一规则");
        assert_eq!(result.attempted_rules, 1);
    }

    #[test]
    fn disabled_rules_are_skipped() {
        let (rules, repo) = repo();
        rules.push("停用规则", "fixture://dict", 0, false);
        rules.push("启用规则", "fixture://dict", 5, true);
        let result = repo.lookup("星阅").unwrap();
        assert_eq!(result.attempted_rules, 1);
        assert_eq!(result.matched.unwrap().rule_name, "启用规则");
    }

    #[test]
    fn no_match_is_normal_result_with_attempted_count() {
        let (rules, repo) = repo();
        rules.push("规则一", "fixture://dict", 0, true);
        rules.push("规则二", "fixture://dict", 1, true);
        let result = repo.lookup("道心").unwrap();
        assert_eq!(result.matched, None);
        assert_eq!(result.attempted_rules, 2);
    }

    #[test]
    fn unknown_executor_failures_are_collected_not_fabricated() {
        let (rules, repo) = repo();
        rules.push("未接线词典", "https://dict.example.com/{q}", 0, true);
        rules.push("未知规则二", "https://other.example.com/{q}", 1, true);
        let error = repo.lookup("星阅").unwrap_err();
        match error {
            ReadingError::RuleFailed { failures } => {
                assert_eq!(failures.len(), 2);
                assert_eq!(failures[0].rule_name, "未接线词典");
                assert!(failures[0].message.contains("尚未接入"));
                assert_eq!(failures[1].rule_name, "未知规则二");
            }
            other => panic!("expected RuleFailed, got {other:?}"),
        }
    }

    #[test]
    fn failure_before_later_hit_returns_hit() {
        let (rules, repo) = repo();
        rules.push("未接线词典", "https://dict.example.com/{q}", 0, true);
        rules.push("夹具词典", "fixture://dict", 1, true);
        let result = repo.lookup("星阅").unwrap();
        assert_eq!(result.matched.unwrap().rule_name, "夹具词典");
        assert_eq!(result.attempted_rules, 2);
    }

    #[test]
    fn invalid_rule_does_not_return_fake_definition() {
        let (rules, repo) = repo();
        rules.push("空地址规则", "", 0, true);
        let error = repo.lookup("星阅").unwrap_err();
        assert!(
            matches!(error, ReadingError::RuleFailed { failures } if failures[0].message.contains("尚未接入"))
        );
    }

    #[test]
    fn crud_changes_apply_to_next_lookup() {
        let (rules, repo) = repo();
        let saved = rules
            .save_dict_rule(
                &DictRuleInput {
                    id: None,
                    name: "夹具词典".into(),
                    url_rule: "fixture://dict".into(),
                    show_rule: String::new(),
                    is_enabled: true,
                    sort_order: 1,
                },
                1,
            )
            .unwrap();
        assert!(repo.lookup("星阅").unwrap().matched.is_some());

        rules
            .set_rule_enabled(RuleKind::Dict, &saved.id, false, 2)
            .unwrap();
        assert_eq!(repo.lookup("星阅").unwrap().attempted_rules, 0);

        rules
            .set_rule_enabled(RuleKind::Dict, &saved.id, true, 3)
            .unwrap();
        assert_eq!(
            repo.lookup("星阅").unwrap().matched.unwrap().rule_id,
            saved.id
        );

        assert!(rules.delete_rule(RuleKind::Dict, &saved.id).unwrap());
        assert_eq!(repo.lookup("星阅").unwrap().attempted_rules, 0);
    }

    #[test]
    fn fixture_executor_returns_match_for_fixed_words_only() {
        let executor = FixtureDictionaryExecutor;
        let rule = DictRule {
            id: "d1".into(),
            name: "夹具词典".into(),
            url_rule: FixtureDictionaryExecutor::URL_RULE.into(),
            show_rule: String::new(),
            is_enabled: true,
            sort_order: 0,
        };
        assert!(executor.execute(&rule, "星阅").unwrap().is_some());
        let matched: DictionaryMatch = executor.execute(&rule, "剑").unwrap().unwrap();
        assert_eq!(matched.title, "剑意");
        assert_eq!(matched.rule_name, "夹具词典");
        assert!(executor.execute(&rule, "未收录词").unwrap().is_none());
        let other = DictRule {
            url_rule: "https://dict.example.com/{q}".into(),
            ..rule
        };
        assert!(executor.execute(&other, "星阅").is_err());
    }
}
