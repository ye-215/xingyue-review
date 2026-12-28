use std::sync::Arc;

use crate::{
    DictionaryLookupResult, DictionaryQuery, DictionaryRepository, ReadingError, SourceCancel,
};

/// 查词用例：先做 Core 侧查询词校验，再委托端口归并结果与结构化失败。
#[derive(Clone)]
pub struct LookupDictionary {
    repository: Arc<dyn DictionaryRepository>,
}

impl LookupDictionary {
    pub fn new(repository: Arc<dyn DictionaryRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> {
        self.execute_with_cancel(query, &SourceCancel::new())
    }

    pub fn execute_with_cancel(
        &self,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<DictionaryLookupResult, ReadingError> {
        let query = DictionaryQuery::parse(query)?;
        self.repository.lookup_with_cancel(&query.text, cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DictionaryMatch, DictionaryRuleFailure};
    use std::sync::Mutex;

    struct FakeRepository {
        seen: Mutex<Vec<String>>,
        result: Result<DictionaryLookupResult, ReadingError>,
    }

    impl DictionaryRepository for FakeRepository {
        fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> {
            self.seen.lock().unwrap().push(query.to_string());
            self.result.clone()
        }
    }

    #[test]
    fn trims_before_calling_repository() {
        let repo = Arc::new(FakeRepository {
            seen: Mutex::new(Vec::new()),
            result: Ok(DictionaryLookupResult {
                query: "星阅".into(),
                matched: Some(DictionaryMatch {
                    rule_id: "r1".into(),
                    rule_name: "示例词典".into(),
                    title: "星阅".into(),
                    definition: "示例释义".into(),
                    source: "fixture".into(),
                }),
                attempted_rules: 1,
            }),
        });
        let usecase = LookupDictionary::new(repo.clone());
        let result = usecase.execute("  星阅 ").unwrap();
        assert_eq!(result.query, "星阅");
        assert_eq!(repo.seen.lock().unwrap().as_slice(), ["星阅"]);
    }

    #[test]
    fn rejects_blank_without_calling_repository() {
        let repo = Arc::new(FakeRepository {
            seen: Mutex::new(Vec::new()),
            result: Ok(DictionaryLookupResult {
                query: String::new(),
                matched: None,
                attempted_rules: 0,
            }),
        });
        let usecase = LookupDictionary::new(repo.clone());
        assert!(matches!(
            usecase.execute("  "),
            Err(ReadingError::InvalidInput(_))
        ));
        assert!(repo.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn propagates_structured_rule_failures() {
        let repo = Arc::new(FakeRepository {
            seen: Mutex::new(Vec::new()),
            result: Err(ReadingError::RuleFailed {
                failures: vec![DictionaryRuleFailure {
                    rule_id: "r2".into(),
                    rule_name: "断网词典".into(),
                    message: "执行失败".into(),
                }],
            }),
        });
        let usecase = LookupDictionary::new(repo);
        assert!(matches!(
            usecase.execute("道心"),
            Err(ReadingError::RuleFailed { failures }) if failures.len() == 1
        ));
    }
}
