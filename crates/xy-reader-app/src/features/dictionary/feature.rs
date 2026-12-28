use crate::{DictionaryLookupResult, LookupDictionary, ReadingError, SourceCancel};

/// 后台词典查词任务：不读写 Feature/UI 状态；持有共享取消句柄，关闭/重试/重选词时立即取消。
pub struct DictionaryLookupTask {
    lookup: LookupDictionary,
    query: String,
    cancel: SourceCancel,
}

impl DictionaryLookupTask {
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn run(self) -> Result<DictionaryLookupResult, ReadingError> {
        self.lookup.execute_with_cancel(&self.query, &self.cancel)
    }
}

use super::state::{DictionaryState, DictionaryStatus};

/// 词典查词状态机：调用 Core 用例并归并展示态；错误统一转成可读文本（不泄露内部堆栈）。
pub struct DictionaryFeature {
    lookup: LookupDictionary,
    state: DictionaryState,
    active_cancel: Option<SourceCancel>,
}

impl DictionaryFeature {
    pub fn new(lookup: LookupDictionary) -> Self {
        Self {
            lookup,
            state: DictionaryState::default(),
            active_cancel: None,
        }
    }

    pub fn snapshot(&self) -> DictionaryState {
        self.state.clone()
    }

    /// 进入加载态并返回后台查词任务；空查询直接给出提示并返回 `None`。
    pub fn prepare_lookup(&mut self, text: &str) -> Option<DictionaryLookupTask> {
        if let Some(previous) = self.active_cancel.take() {
            previous.cancel();
        }
        let trimmed = text.trim();
        self.state.query = trimmed.to_string();
        self.state.result = None;
        self.state.error = None;
        if trimmed.is_empty() {
            self.state.status = DictionaryStatus::Ready;
            self.state.error = Some("请选择要查询的文字".into());
            return None;
        }
        self.state.status = DictionaryStatus::Loading;
        let cancel = SourceCancel::new();
        self.active_cancel = Some(cancel.clone());
        Some(DictionaryLookupTask {
            lookup: self.lookup.clone(),
            query: trimmed.to_string(),
            cancel,
        })
    }

    pub fn apply_lookup_result(
        &mut self,
        result: Result<DictionaryLookupResult, ReadingError>,
    ) -> DictionaryState {
        self.active_cancel = None;
        match result {
            Ok(result) => {
                self.state.result = Some(result);
                self.state.error = None;
                self.state.status = DictionaryStatus::Ready;
            }
            Err(error) => {
                self.state.result = None;
                self.state.error = Some(format_lookup_error(&error));
                self.state.status = DictionaryStatus::Ready;
            }
        }
        self.snapshot()
    }

    pub fn lookup(&mut self, text: &str) -> DictionaryState {
        match self.prepare_lookup(text) {
            Some(task) => {
                let result = task.run();
                self.apply_lookup_result(result)
            }
            None => self.snapshot(),
        }
    }

    /// 重试当前查询词；空查询不触发用例。
    pub fn prepare_retry(&mut self) -> Option<DictionaryLookupTask> {
        if self.state.query.trim().is_empty() {
            self.state.status = DictionaryStatus::Ready;
            self.state.error = Some("请选择要查询的文字".into());
            return None;
        }
        let query = self.state.query.clone();
        self.prepare_lookup(&query)
    }

    pub fn retry(&mut self) -> DictionaryState {
        match self.prepare_retry() {
            Some(task) => {
                let result = task.run();
                self.apply_lookup_result(result)
            }
            None => self.snapshot(),
        }
    }

    /// 离开阅读页/切换书籍时清空查询词、结果、错误与状态。
    pub fn clear(&mut self) -> DictionaryState {
        if let Some(previous) = self.active_cancel.take() {
            previous.cancel();
        }
        self.state = DictionaryState::default();
        self.snapshot()
    }
}

/// 把结构化失败展开为可读文本：保留失败规则名与原因，不展示内部调试结构。
fn format_lookup_error(error: &ReadingError) -> String {
    match error {
        ReadingError::RuleFailed { failures } => {
            let mut lines = vec!["没有规则命中，且至少一条启用规则执行失败。".to_string()];
            for failure in failures {
                lines.push(format!("· {}：{}", failure.rule_name, failure.message));
            }
            lines.join("\n")
        }
        other => crate::safe_error_text(other, "查词失败，请稍后重试"),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::{
        DictionaryLookupResult, DictionaryMatch, DictionaryRepository, DictionaryRuleFailure,
    };

    use super::*;

    struct FakeDictionary {
        calls: Mutex<Vec<String>>,
        result: Result<DictionaryLookupResult, ReadingError>,
    }

    impl DictionaryRepository for FakeDictionary {
        fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> {
            self.calls.lock().unwrap().push(query.to_string());
            self.result.clone()
        }
    }

    fn feature_with(
        result: Result<DictionaryLookupResult, ReadingError>,
    ) -> (Arc<FakeDictionary>, DictionaryFeature) {
        let repo = Arc::new(FakeDictionary {
            calls: Mutex::new(Vec::new()),
            result,
        });
        let feature = DictionaryFeature::new(LookupDictionary::new(repo.clone()));
        (repo, feature)
    }

    #[test]
    fn hit_transitions_to_ready() {
        let (_, mut feature) = feature_with(Ok(DictionaryLookupResult {
            query: "星阅".into(),
            matched: Some(DictionaryMatch {
                rule_id: "r1".into(),
                rule_name: "夹具词典".into(),
                title: "星阅".into(),
                definition: "示例释义".into(),
                source: "fixture://dict".into(),
            }),
            attempted_rules: 1,
        }));
        let state = feature.lookup(" 星阅 ");
        assert_eq!(state.status, DictionaryStatus::Ready);
        assert_eq!(state.query, "星阅");
        assert!(state.error.is_none());
        assert!(state.result.unwrap().matched.is_some());
    }

    #[test]
    fn rule_failed_error_lists_rule_names_and_retry_reruns_query() {
        let (repo, mut feature) = feature_with(Err(ReadingError::RuleFailed {
            failures: vec![DictionaryRuleFailure {
                rule_id: "r2".into(),
                rule_name: "断网词典".into(),
                message: "词典规则执行器尚未接入网络/规则引擎".into(),
            }],
        }));
        let state = feature.lookup("道心");
        assert_eq!(state.status, DictionaryStatus::Ready);
        let error = state.error.unwrap();
        assert!(error.contains("没有规则命中"));
        assert!(error.contains("断网词典"));
        assert!(error.contains("尚未接入"));
        feature.retry();
        assert_eq!(repo.calls.lock().unwrap().as_slice(), ["道心", "道心"]);
    }

    #[test]
    fn clear_resets_all_state_and_blank_query_does_not_call_repository() {
        let (repo, mut feature) = feature_with(Ok(DictionaryLookupResult {
            query: "星阅".into(),
            matched: None,
            attempted_rules: 0,
        }));
        let state = feature.lookup("   ");
        assert!(state.error.unwrap().contains("请选择要查询的文字"));
        assert!(repo.calls.lock().unwrap().is_empty());
        feature.lookup("星阅");
        let state = feature.clear();
        assert_eq!(state, DictionaryState::default());
        assert_eq!(state.status, DictionaryStatus::Idle);
    }

    #[test]
    fn no_match_is_not_an_error() {
        let (_, mut feature) = feature_with(Ok(DictionaryLookupResult {
            query: "道心".into(),
            matched: None,
            attempted_rules: 1,
        }));
        let state = feature.lookup("道心");
        assert!(state.error.is_none());
        let result = state.result.unwrap();
        assert!(result.matched.is_none());
        assert_eq!(result.attempted_rules, 1);
    }

    struct CancelAwareDictionary;

    impl DictionaryRepository for CancelAwareDictionary {
        fn lookup(&self, _query: &str) -> Result<DictionaryLookupResult, ReadingError> {
            unreachable!("must use lookup_with_cancel")
        }

        fn lookup_with_cancel(
            &self,
            query: &str,
            cancel: &SourceCancel,
        ) -> Result<DictionaryLookupResult, ReadingError> {
            if cancel.is_cancelled() {
                return Err(ReadingError::InvalidInput("查词已取消".into()));
            }
            Ok(DictionaryLookupResult {
                query: query.to_string(),
                matched: None,
                attempted_rules: 1,
            })
        }
    }

    #[test]
    fn clear_cancels_inflight_lookup_task() {
        let repo: Arc<dyn DictionaryRepository> = Arc::new(CancelAwareDictionary);
        let mut feature = DictionaryFeature::new(LookupDictionary::new(repo));
        let task = feature.prepare_lookup("星阅").unwrap();
        feature.clear();
        let error = task.run().unwrap_err();
        assert!(matches!(error, ReadingError::InvalidInput(message) if message.contains("已取消")));
    }
}
