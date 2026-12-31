//! `SourceEngine`：源引擎组合根（配置、调度器、请求门 HTTP、JS 端口、SourceCache、编译缓存、健康度、CPU 池）。
//! 不持有 tokio Runtime；async 方法供 Host 同步桥与测试调用。

use std::sync::{Arc, OnceLock};

use xy_reader_model::ports::{HttpFetcher, JsEvaluator, SourceCache, WebPageFetcher};
use xy_reader_model::BookSource;
use xy_reader_rule::{CacheKey, CompiledSource, COMPILER_VERSION, IR_FORMAT_VERSION};

use crate::cache::{CompiledCacheStats, CompiledSourceCache, CompiledSourceEntry};
use crate::config::EngineConfig;
use crate::cpu::CpuPool;
use crate::health::{HealthTracker, SourceHealth};
use crate::runtime::EngineRuntime;
use crate::scheduler::{RequestClass, SchedulerConfig, SourceScheduler};
use crate::scope::AppScope;

pub struct SourceEngine {
    pub(crate) config: EngineConfig,
    pub(crate) scheduler: Arc<SourceScheduler>,
    pub(crate) http: Arc<dyn HttpFetcher>,
    /// 校验独立 host gate 2（`RequestClass::Check`）的请求门；与搜索的 host gate 5 分离。
    pub(crate) check_http: Arc<dyn HttpFetcher>,
    pub(crate) js: Option<Arc<dyn JsEvaluator>>,
    /// WebView 页面执行端口（XY-ADR-0021）；None 时页面规则显式 Unsupported，不静默回退 HTTP。
    pub(crate) web_page: Option<Arc<dyn WebPageFetcher>>,
    pub(crate) cache: Option<Arc<dyn SourceCache>>,
    pub(crate) compiled: CompiledSourceCache,
    pub(crate) cpu: Arc<CpuPool>,
    pub(crate) health: HealthTracker,
    pub(crate) scope: Arc<AppScope>,
    /// 共享引擎 runtime（`XY-PLAN-030` Phase 5）：首次需要时按档位创建，所有 SyncSource 共享。
    runtime: OnceLock<Result<Arc<EngineRuntime>, String>>,
}

impl SourceEngine {
    /// 便捷构造：自建调度器并为原始 HTTP 端口套上每 host 请求门（JS `java.ajax` 复用同一门）。
    pub fn new(
        config: EngineConfig,
        raw_http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
    ) -> Arc<Self> {
        let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
        let http = scheduler.scheduled_fetcher(raw_http.clone());
        Self::with_parts_and_raw_http(
            config,
            scheduler,
            http,
            raw_http,
            js,
            cache,
            Arc::new(AppScope::new()),
        )
    }

    /// 组装构造（兼容旧测试）：未单独提供原始 HTTP 时校验请求复用 `http`。
    pub fn with_parts(
        config: EngineConfig,
        scheduler: Arc<SourceScheduler>,
        http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
        scope: Arc<AppScope>,
    ) -> Arc<Self> {
        let check_http = http.clone();
        Self::assemble(config, scheduler, http, check_http, js, cache, scope, None)
    }

    /// 组装构造：`http` 为搜索/换源请求门（host gate 5），`raw_http` 另套校验门（host gate 2）。
    #[allow(clippy::too_many_arguments)]
    pub fn with_parts_and_raw_http(
        config: EngineConfig,
        scheduler: Arc<SourceScheduler>,
        http: Arc<dyn HttpFetcher>,
        raw_http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
        scope: Arc<AppScope>,
    ) -> Arc<Self> {
        let check_http = scheduler.scheduled_fetcher_for(RequestClass::Check, raw_http);
        Self::assemble(config, scheduler, http, check_http, js, cache, scope, None)
    }

    /// 组装构造：另注入 WebView 页面执行端口（`XY-ADR-0021`）；其他端口语义同 `with_parts_and_raw_http`。
    #[allow(clippy::too_many_arguments)]
    pub fn with_parts_and_raw_http_web_page(
        config: EngineConfig,
        scheduler: Arc<SourceScheduler>,
        http: Arc<dyn HttpFetcher>,
        raw_http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
        scope: Arc<AppScope>,
        web_page: Option<Arc<dyn WebPageFetcher>>,
    ) -> Arc<Self> {
        let check_http = scheduler.scheduled_fetcher_for(RequestClass::Check, raw_http);
        Self::assemble(
            config, scheduler, http, check_http, js, cache, scope, web_page,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn assemble(
        config: EngineConfig,
        scheduler: Arc<SourceScheduler>,
        http: Arc<dyn HttpFetcher>,
        check_http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
        scope: Arc<AppScope>,
        web_page: Option<Arc<dyn WebPageFetcher>>,
    ) -> Arc<Self> {
        let workers = config.cpu_workers.max(1);
        let cpu = CpuPool::new(workers);
        let compiled = CompiledSourceCache::new_with_versions(
            IR_FORMAT_VERSION,
            COMPILER_VERSION,
            config.compiled_source_capacity.max(1),
        );
        Arc::new(Self {
            config,
            scheduler,
            http,
            check_http,
            js,
            web_page,
            cache,
            compiled,
            cpu,
            health: HealthTracker::new(),
            scope,
            runtime: OnceLock::new(),
        })
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub fn scheduler(&self) -> &Arc<SourceScheduler> {
        &self.scheduler
    }

    pub fn http(&self) -> Arc<dyn HttpFetcher> {
        self.http.clone()
    }

    pub(crate) fn http_for(&self, class: RequestClass) -> Arc<dyn HttpFetcher> {
        match class {
            RequestClass::Check => self.check_http.clone(),
            _ => self.http.clone(),
        }
    }

    pub fn scope(&self) -> &Arc<AppScope> {
        &self.scope
    }

    /// 共享引擎 runtime：桌面 2 worker / 低配 1 worker，全部同步桥与异步源任务共用同一实例。
    pub fn shared_runtime(&self) -> Result<Arc<EngineRuntime>, String> {
        self.runtime
            .get_or_init(|| {
                EngineRuntime::for_engine(&self.config)
                    .map(Arc::new)
                    .map_err(|error| format!("初始化共享引擎 runtime 失败：{error}"))
            })
            .clone()
    }

    pub fn compiled_for(&self, source: &BookSource) -> Arc<CompiledSourceEntry> {
        self.compiled.get_or_compile(source)
    }

    pub fn compile_key_for(&self, source: &BookSource) -> (CacheKey, String) {
        let legado = crate::source_map::to_legado_json(source);
        self.compiled.key_for(&legado)
    }

    pub fn invalidate_compilation(&self) {
        self.compiled.invalidate_all();
    }

    pub fn compilation_stats(&self) -> CompiledCacheStats {
        self.compiled.stats()
    }

    pub fn health_snapshot(&self, source_key: &str) -> Option<SourceHealth> {
        self.health.snapshot(source_key)
    }

    pub fn health_all(&self) -> Vec<SourceHealth> {
        self.health.all()
    }

    pub fn reset_health(&self) {
        self.health.clear();
    }

    /// 预编译（供 Warm 作业/首屏预热使用）；返回编译诊断数量。
    pub fn warm_source(&self, source: &BookSource) -> usize {
        let entry = self.compiled.get_or_compile(source);
        entry.diagnostics.len()
    }

    /// 只读访问编译后的源（测试/诊断用）。
    pub fn compiled_snapshot(&self, source: &BookSource) -> Arc<CompiledSource> {
        self.compiled.get_or_compile(source).compiled.clone()
    }
}
