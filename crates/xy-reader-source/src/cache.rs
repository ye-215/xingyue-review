//! `CompiledSource` 有界缓存：键 = `(IR_FORMAT_VERSION, compiler_version, source_hash)`。
//! 版本升级或书源规则/名称/URL/header 变化都会生成新键并重编译；1.0 不持久化 IR。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use xy_reader_model::failure::RuleDiagnostic;
use xy_reader_model::BookSource;
use xy_reader_rule::ir::ast::CompiledSource;
use xy_reader_rule::ir::cache_key::fnv1a64;
use xy_reader_rule::{compile_source, CacheKey, COMPILER_VERSION, IR_FORMAT_VERSION};

use crate::source_map::to_legado_json;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompiledCacheStats {
    pub hits: u64,
    pub misses: u64,
    pub compilations: u64,
    pub entries: usize,
    pub evictions: u64,
    pub ir_format_version: u32,
    pub compiler_version: u32,
}

pub struct CompiledSourceEntry {
    pub source: BookSource,
    pub legado: Value,
    pub compiled: Arc<CompiledSource>,
    pub key: CacheKey,
    pub slot: String,
    pub diagnostics: Vec<RuleDiagnostic>,
}

struct Slot {
    entry: Arc<CompiledSourceEntry>,
    tick: u64,
}

struct Inner {
    map: HashMap<String, Slot>,
    tick: u64,
    cap: usize,
    hits: u64,
    misses: u64,
    compilations: u64,
    evictions: u64,
}

pub struct CompiledSourceCache {
    inner: Mutex<Inner>,
    ir_format_version: u32,
    compiler_version: u32,
}

impl Default for CompiledSourceCache {
    fn default() -> Self {
        Self::new(64)
    }
}

impl CompiledSourceCache {
    pub fn new(capacity: usize) -> Self {
        Self::new_with_versions(IR_FORMAT_VERSION, COMPILER_VERSION, capacity.max(1))
    }

    pub fn new_with_versions(
        ir_format_version: u32,
        compiler_version: u32,
        capacity: usize,
    ) -> Self {
        Self {
            inner: Mutex::new(Inner {
                map: HashMap::new(),
                tick: 0,
                cap: capacity.max(1),
                hits: 0,
                misses: 0,
                compilations: 0,
                evictions: 0,
            }),
            ir_format_version,
            compiler_version,
        }
    }

    pub fn key_for(&self, legado: &Value) -> (CacheKey, String) {
        let text = serde_json::to_string(legado).unwrap_or_default();
        let hash = fnv1a64(text.as_bytes());
        let key = CacheKey::new(self.ir_format_version, self.compiler_version, &text);
        let slot = format!(
            "{}:{}:{:016x}",
            self.ir_format_version, self.compiler_version, hash
        );
        (key, slot)
    }

    pub fn get_or_compile(&self, source: &BookSource) -> Arc<CompiledSourceEntry> {
        let legado = to_legado_json(source);
        let (key, slot) = self.key_for(&legado);
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.tick += 1;
            let tick = g.tick;
            if let Some(found) = g.map.get_mut(&slot) {
                found.tick = tick;
                let entry = found.entry.clone();
                g.hits += 1;
                return entry;
            }
            g.misses += 1;
        }
        let compiled = Arc::new(compile_source(
            &legado,
            &source.name,
            &source.source_url,
            key,
        ));
        let entry = Arc::new(CompiledSourceEntry {
            source: source.clone(),
            legado,
            diagnostics: compiled.diagnostics.clone(),
            compiled,
            key,
            slot: slot.clone(),
        });
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.compilations += 1;
        g.tick += 1;
        let tick = g.tick;
        g.map.insert(
            slot,
            Slot {
                entry: entry.clone(),
                tick,
            },
        );
        while g.map.len() > g.cap {
            let Some(oldest) = g
                .map
                .iter()
                .min_by_key(|(_, slot)| slot.tick)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            g.map.remove(&oldest);
            g.evictions += 1;
        }
        entry
    }

    pub fn invalidate_all(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.map.clear();
        g.tick = 0;
    }

    pub fn stats(&self) -> CompiledCacheStats {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        CompiledCacheStats {
            hits: g.hits,
            misses: g.misses,
            compilations: g.compilations,
            entries: g.map.len(),
            evictions: g.evictions,
            ir_format_version: self.ir_format_version,
            compiler_version: self.compiler_version,
        }
    }
}
