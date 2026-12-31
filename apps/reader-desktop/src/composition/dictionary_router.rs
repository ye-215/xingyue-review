//! 词典规则双轨路由：`fixture://dict` 走无网络夹具，其余规则交给真实词典执行器。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::composition::engine_adapters::HostRuleBridge;
use crate::composition::tier::low_memory_tier;
use xy_reader_app::HostError;
use xy_reader_app::{DictRule, DictionaryMatch};
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::SourceCancel;
use xy_reader_net::{MemoryCookieStore, NetClient, NetConfig, NetHttpFetcher, ProxyHandle};
use xy_reader_platform::BrowserAssistControl;
use xy_reader_store::{DictionaryRuleExecutor, FixtureDictionaryExecutor};

/// 词典 JS 等待窗口（毫秒）：超过后 JS 规则执行超时，包装器回退最近一次成功缓存。
pub(crate) const DICTIONARY_JS_WAIT_MS: u64 = 250;
const DICTIONARY_CACHE_CAPACITY: usize = 64;

pub(crate) struct CompositeDictionaryExecutor {
    real: Arc<dyn DictionaryRuleExecutor>,
    fixture: Arc<dyn DictionaryRuleExecutor>,
    cache: Mutex<HashMap<(String, String), DictionaryMatch>>,
}

impl CompositeDictionaryExecutor {
    pub(crate) fn new(
        real: Arc<dyn DictionaryRuleExecutor>,
        fixture: Arc<dyn DictionaryRuleExecutor>,
    ) -> Self {
        Self {
            real,
            fixture,
            cache: Mutex::new(HashMap::new()),
        }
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
            match self.real.execute_with_cancel(rule, query, cancel) {
                Ok(Some(hit)) => {
                    self.remember(rule, query, &hit);
                    Ok(Some(hit))
                }
                Ok(None) => Ok(None),
                Err(error) => {
                    if let Some(cached) = self.cached(rule, query) {
                        return Ok(Some(cached));
                    }
                    Err(error)
                }
            }
        }
    }
}

impl CompositeDictionaryExecutor {
    fn cached(&self, rule: &DictRule, query: &str) -> Option<DictionaryMatch> {
        self.cache
            .lock()
            .ok()
            .and_then(|cache| cache.get(&(rule.id.clone(), query.to_string())).cloned())
    }

    fn remember(&self, rule: &DictRule, query: &str, hit: &DictionaryMatch) {
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() >= DICTIONARY_CACHE_CAPACITY {
                cache.clear();
            }
            cache.insert((rule.id.clone(), query.to_string()), hit.clone());
        }
    }
}

/// M5-3：真实词典执行器已迁入 `xy-reader-rule`；此处注入新网络适配器与带 `HostRuleBridge` 的 JS 池。
pub(crate) fn build_real_dictionary_executor(
    proxy: &ProxyHandle,
    browser_assist: &BrowserAssistControl,
) -> Result<Arc<dyn DictionaryRuleExecutor>, HostError> {
    let client = NetClient::new_with_proxy(
        NetConfig::source_compat(),
        Arc::new(MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|error| HostError::Source(format!("初始化词典网络客户端失败：{error}")))?
    .with_challenge_solver(browser_assist.solver());
    let http = Arc::new(
        NetHttpFetcher::new(client)
            .map_err(|error| HostError::Source(format!("初始化词典网络适配器失败：{error}")))?,
    );
    let bridge = Arc::new(HostRuleBridge::new());
    let dictionary_js_workers = if low_memory_tier() { 1 } else { 2 };
    let js_pool = JsPool::new(
        JsPoolConfig {
            workers: dictionary_js_workers,
            timeout_ms: DICTIONARY_JS_WAIT_MS,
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
