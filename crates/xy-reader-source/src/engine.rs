//! `SourceEngine`：源引擎组合根（配置、调度器、请求门 HTTP、JS 端口、SourceCache、编译缓存、健康度、CPU 池）。
//! 不持有 tokio Runtime；async 方法供 Host 同步桥与测试调用。

use std::sync::Arc;

use xy_reader_model::ports::{HttpFetcher, JsEvaluator, SourceCache};
use xy_reader_model::BookSource;
use xy_reader_rule::{CacheKey, CompiledSource, COMPILER_VERSION, IR_FORMAT_VERSION};

use crate::cache::{CompiledCacheStats, CompiledSourceCache, CompiledSourceEntry};
use crate::config::EngineConfig;
use crate::cpu::CpuPool;
use crate::health::{HealthTracker, SourceHealth};
use crate::scheduler::{SchedulerConfig, SourceScheduler};
use crate::scope::AppScope;

pub struct SourceEngine {
    pub(crate) config: EngineConfig,
    pub(crate) scheduler: Arc<SourceScheduler>,
    pub(crate) http: Arc<dyn HttpFetcher>,
    pub(crate) js: Option<Arc<dyn JsEvaluator>>,
    pub(crate) cache: Option<Arc<dyn SourceCache>>,
    pub(crate) compiled: CompiledSourceCache,
    pub(crate) cpu: Arc<CpuPool>,
    pub(crate) health: HealthTracker,
    pub(crate) scope: Arc<AppScope>,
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
        let http = scheduler.scheduled_fetcher(raw_http);
        Self::with_parts(
            config,
            scheduler,
            http,
            js,
            cache,
            Arc::new(AppScope::new()),
        )
    }

    /// 组装构造：Host 可先建调度器/请求门，再把同一 `http` 交给 JS 池（`java.ajax` 走同门）。
    pub fn with_parts(
        config: EngineConfig,
        scheduler: Arc<SourceScheduler>,
        http: Arc<dyn HttpFetcher>,
        js: Option<Arc<dyn JsEvaluator>>,
        cache: Option<Arc<dyn SourceCache>>,
        scope: Arc<AppScope>,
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
            js,
            cache,
            compiled,
            cpu,
            health: HealthTracker::new(),
            scope,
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

    pub fn scope(&self) -> &Arc<AppScope> {
        &self.scope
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
