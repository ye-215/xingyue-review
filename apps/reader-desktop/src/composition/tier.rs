//! 低配档位判定（`XY-PLAN-030` Phase 5）：`XINGYUE_LOW_MEMORY=1/true` 统一降档 UI 池、JS 池、
//! 词典 JS 池、下载协调、WebView sidecar 与引擎 runtime；默认桌面档。

pub(crate) const LOW_MEMORY_ENV: &str = "XINGYUE_LOW_MEMORY";

pub(crate) fn low_memory_tier() -> bool {
    std::env::var(LOW_MEMORY_ENV)
        .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes"))
        .unwrap_or(false)
}
