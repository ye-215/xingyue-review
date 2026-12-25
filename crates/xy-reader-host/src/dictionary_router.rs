//! 词典规则双轨路由：`fixture://dict` 走无网络夹具，其余规则交给真实词典执行器。

use std::sync::Arc;

use xy_reader_core::{DictRule, DictionaryMatch};
use xy_reader_data::{DictionaryRuleExecutor, FixtureDictionaryExecutor};

pub(crate) struct CompositeDictionaryExecutor {
    real: Arc<dyn DictionaryRuleExecutor>,
    fixture: Arc<dyn DictionaryRuleExecutor>,
}

impl CompositeDictionaryExecutor {
    pub(crate) fn new(
        real: Arc<dyn DictionaryRuleExecutor>,
        fixture: Arc<dyn DictionaryRuleExecutor>,
    ) -> Self {
        Self { real, fixture }
    }
}

impl DictionaryRuleExecutor for CompositeDictionaryExecutor {
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String> {
        if rule.url_rule.trim() == FixtureDictionaryExecutor::URL_RULE {
            self.fixture.execute(rule, query)
        } else {
            self.real.execute(rule, query)
        }
    }
}
