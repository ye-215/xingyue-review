//! 词典规则双轨路由：`fixture://dict` 走无网络夹具，其余规则交给真实词典执行器。

use std::sync::Arc;

use crate::test_support::engine_adapters::HostRuleBridge;
use crate::{DictRule, DictionaryMatch, HostError};
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::SourceCancel;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, NetHttpFetcher};
use xy_reader_store::{DictionaryRuleExecutor, FixtureDictionaryExecutor};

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
        self.execute_with_cancel(rule, query, &SourceCancel::new())
    }

    fn execute_with_cancel(
        &self,
        rule: &DictRule,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<Option<DictionaryMatch>, String> {
        if rule.url_rule.trim() == FixtureDictionaryExecutor::URL_RULE {
            self.fixture.execute_with_cancel(rule, query, cancel)
        } else {
            self.real.execute_with_cancel(rule, query, cancel)
        }
    }
}

/// M5-3：真实词典执行器已迁入 `xy-reader-rule`；此处注入新网络适配器与带 `HostRuleBridge` 的 JS 池。
pub(crate) fn build_real_dictionary_executor() -> Result<Arc<dyn DictionaryRuleExecutor>, HostError>
{
    let client = NetClient::new(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
    )
    .map_err(|error| HostError::Source(format!("初始化词典网络客户端失败：{error}")))?;
    let http = Arc::new(
        NetHttpFetcher::new(client)
            .map_err(|error| HostError::Source(format!("初始化词典网络适配器失败：{error}")))?,
    );
    let bridge = Arc::new(HostRuleBridge::new());
    let js_pool = JsPool::new(
        JsPoolConfig {
            workers: 2,
            ..JsPoolConfig::default()
        },
        EnginePorts {
            check_http: None,
            http: Some(http.clone()),
            cookies: None,
            rule: Some(bridge.clone()),
            web_page: None,
        }
        .into_ports(),
    );
    bridge.set_js_pool(Arc::downgrade(&js_pool));
    let executor = xy_reader_rule::RealDictionaryExecutor::new(http, Some(js_pool));
    Ok(Arc::new(executor))
}
