//! IR 版本键与两级有界 LRU（XY-SPEC-005 §4.4）：规则字符串→`CompiledRule`、源→`CompiledSource`。
//! 键含 `ir_format_version`、`compiler_version`、`source_hash`；版本或源内容变化时重新编译。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::ast::{CompiledRule, CompiledSource};
use super::compile::{compile_rule, compile_source};
use xy_reader_model::failure::RuleDiagnostic;

pub const IR_FORMAT_VERSION: u32 = 1;
pub const COMPILER_VERSION: u32 = 1;

/// 确定性 FNV-1a 64 位哈希（不依赖随机种子，跨进程稳定）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub ir_format_version: u32,
    pub compiler_version: u32,
    pub source_hash: u64,
}

impl CacheKey {
    pub fn new(ir_format_version: u32, compiler_version: u32, source_text: &str) -> Self {
        Self {
            ir_format_version,
            compiler_version,
            source_hash: fnv1a64(source_text.as_bytes()),
        }
    }
    pub fn current(source_text: &str) -> Self {
        Self::new(IR_FORMAT_VERSION, COMPILER_VERSION, source_text)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub rule_hits: u64,
    pub rule_misses: u64,
    pub source_hits: u64,
    pub source_misses: u64,
    pub rule_entries: usize,
    pub source_entries: usize,
}

struct Lru<V: Clone> {
    cap: usize,
    tick: u64,
    map: HashMap<String, (V, u64)>,
}

impl<V: Clone> Lru<V> {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            tick: 0,
            map: HashMap::new(),
        }
    }
    fn get(&mut self, key: &str) -> Option<V> {
        if !self.map.contains_key(key) {
            return None;
        }
        self.tick += 1;
        let tick = self.tick;
        let e = self.map.get_mut(key)?;
        e.1 = tick;
        Some(e.0.clone())
    }
    fn put(&mut self, key: String, value: V) {
        if self.cap == 0 {
            return;
        }
        self.tick += 1;
        let tick = self.tick;
        self.map.insert(key, (value, tick));
        while self.map.len() > self.cap {
            let Some(old) = self
                .map
                .iter()
                .min_by_key(|(_, (_, t))| *t)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            self.map.remove(&old);
        }
    }
    fn clear(&mut self) {
        self.map.clear();
    }
    fn len(&self) -> usize {
        self.map.len()
    }
}

struct Inner {
    ir_format_version: u32,
    compiler_version: u32,
    rules: Lru<Arc<CompiledRule>>,
    sources: Lru<Arc<CompiledSource>>,
    stats: CacheStats,
}

/// 线程安全两级有界 LRU；容量为 0 等价禁用缓存。
pub struct RuleCache {
    inner: Mutex<Inner>,
}

impl RuleCache {
    pub fn new(rule_cap: usize, source_cap: usize) -> Self {
        Self::new_with_versions(IR_FORMAT_VERSION, COMPILER_VERSION, rule_cap, source_cap)
    }

    pub fn new_with_versions(
        ir_format_version: u32,
        compiler_version: u32,
        rule_cap: usize,
        source_cap: usize,
    ) -> Self {
        Self {
            inner: Mutex::new(Inner {
                ir_format_version,
                compiler_version,
                rules: Lru::new(rule_cap),
                sources: Lru::new(source_cap),
                stats: CacheStats::default(),
            }),
        }
    }

    pub fn current_key(&self, source_text: &str) -> CacheKey {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        CacheKey::new(g.ir_format_version, g.compiler_version, source_text)
    }

    /// 规则级缓存：键 = 字段名 + 规则原文；编译失败不缓存（避免污染诊断）。
    pub fn compile_rule(
        &self,
        rule: &str,
        field: &str,
    ) -> Result<Arc<CompiledRule>, Vec<RuleDiagnostic>> {
        let key = format!("{field}\u{1f}{rule}");
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hit) = g.rules.get(&key) {
                g.stats.rule_hits += 1;
                return Ok(hit);
            }
            g.stats.rule_misses += 1;
        }
        let compiled = Arc::new(compile_rule(rule, field)?);
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.rules.put(key, compiled.clone());
            g.stats.rule_entries = g.rules.len();
        }
        Ok(compiled)
    }

    /// 源级缓存：源文本哈希变化或版本键变化时重编译并替换缓存项。
    pub fn compile_source(&self, source: &Value, name: &str, url: &str) -> Arc<CompiledSource> {
        let text = serde_json::to_string(source).unwrap_or_default();
        let (key, version) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (
                CacheKey::new(g.ir_format_version, g.compiler_version, &text),
                (g.ir_format_version, g.compiler_version),
            )
        };
        let cache_key = format!("{}:{}:{}:{}", version.0, version.1, url, key.source_hash);
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hit) = g.sources.get(&cache_key) {
                g.stats.source_hits += 1;
                return hit;
            }
            g.stats.source_misses += 1;
        }
        let compiled = Arc::new(compile_source(source, name, url, key));
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.sources.put(cache_key, compiled.clone());
            g.stats.source_entries = g.sources.len();
        }
        compiled
    }

    /// 失效全部缓存（版本升级/测试用）。
    pub fn invalidate_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.rules.clear();
        g.sources.clear();
        g.stats.rule_entries = 0;
        g.stats.source_entries = 0;
    }

    pub fn stats(&self) -> CacheStats {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        CacheStats {
            rule_entries: g.rules.len(),
            source_entries: g.sources.len(),
            ..g.stats
        }
    }
}

impl Default for RuleCache {
    fn default() -> Self {
        Self::new(1024, 64)
    }
}
