//! 搜索/换源/书源校验的冻结配额与超时常量（`XY-ADR-0020 §3.2/§3.3/§3.9`）。
//!
//! 本模块只提供纯值函数与常量，不读全局状态、不创建线程；待压测冻结项在注释中标明，
//! 未压测前不得在文档中写成“已达标”。

/// 普通搜索在源码数分档上的桌面并发许可。
pub fn desktop_concurrency(source_count: usize) -> usize {
    match source_count {
        0 => 0,
        1..=4 => source_count,
        5..=16 => 8,
        17..=64 => 12,
        65..=200 => 16,
        _ => SEARCH_CONCURRENCY_MAX,
    }
}

/// 普通搜索在源码数分档上的低配并发许可。
pub fn low_memory_concurrency(source_count: usize) -> usize {
    match source_count {
        0 => 0,
        1..=4 => source_count,
        5..=16 => 6,
        17..=64 => 8,
        _ => 12,
    }
}

/// `C_eff = min(档位并发, N, 当前可用搜索网络配额, 设备上限)`。
pub fn effective_search_concurrency(
    source_count: usize,
    available_network_quota: usize,
    device_limit: usize,
    low_memory: bool,
) -> usize {
    if source_count == 0 || available_network_quota == 0 {
        return 0;
    }
    let tiered = if low_memory {
        low_memory_concurrency(source_count)
    } else {
        desktop_concurrency(source_count)
    };
    tiered
        .min(source_count)
        .min(available_network_quota)
        .min(device_limit)
}

pub const SEARCH_CONCURRENCY_MAX: usize = 24;
pub const SEARCH_HOST_GATE: usize = 5;

pub const CHECK_DESKTOP_CONCURRENCY: usize = 8;
pub const CHECK_LOW_MEMORY_CONCURRENCY: usize = 4;
pub const CHECK_CONCURRENCY_MAX: usize = 16;
pub const CHECK_HOST_GATE: usize = 2;

/// 书源校验 `C_eff = min(档位并发, 源数, 设备上限)`；桌面 8 / 低配 4，硬上限 16。
pub fn effective_check_concurrency(
    source_count: usize,
    device_limit: usize,
    low_memory: bool,
) -> usize {
    if source_count == 0 || device_limit == 0 {
        return 0;
    }
    let tiered = if low_memory {
        CHECK_LOW_MEMORY_CONCURRENCY
    } else {
        CHECK_DESKTOP_CONCURRENCY
    };
    tiered
        .min(source_count)
        .min(device_limit)
        .min(CHECK_CONCURRENCY_MAX)
}

pub const GLOBAL_NETWORK_MAX_IN_FLIGHT: usize = 64;
pub const INTERACTIVE_NETWORK_RESERVED: usize = 16;
pub const SEARCH_NETWORK_MAX: usize = 24;
pub const DOWNLOAD_CONCURRENCY_MAX: usize = 4;
pub const DOWNLOAD_HOST_GATE: usize = 1;
pub const DOWNLOAD_TOKEN_BUCKET_MS: (u64, u64) = (300, 500);

pub const HTTP_CONNECT_TIMEOUT_MS: u64 = 15_000;
pub const HTTP_WRITE_TIMEOUT_MS: u64 = 15_000;
pub const HTTP_READ_TIMEOUT_MS: u64 = 60_000;
pub const HTTP_CALL_TIMEOUT_MS: u64 = 60_000;
pub const WEBVIEW_RULE_TIMEOUT_MS: u64 = 10_000;
pub const JS_TIMEOUT_DEFAULT_MS: u64 = 3_000;
pub const JS_TIMEOUT_MIN_MS: u64 = 3_000;
pub const JS_TIMEOUT_MAX_MS: u64 = 8_000;

/// 普通搜索单源预算（直接冻结）。
pub const NORMAL_SEARCH_SOURCE_TIMEOUT_MS: u64 = 60_000;
/// 换源首轮单源预算（直接冻结）。
pub const SWITCH_FIRST_ROUND_SOURCE_TIMEOUT_MS: u64 = 15_000;
/// 换源第二轮 deferred 单源预算（直接冻结）。
pub const SWITCH_SECOND_ROUND_SOURCE_TIMEOUT_MS: u64 = 25_000;
/// 书源校验单源总预算（直接冻结，所有阶段共享）。
pub const CHECK_SOURCE_TIMEOUT_MS: u64 = 180_000;

/// 待压测冻结：普通搜索软截止（候选值 120s）。
pub const SEARCH_SOFT_DEADLINE_MS: u64 = 120_000;
/// 待压测冻结：换源首轮软截止（候选值 60s）。
pub const SWITCH_FIRST_ROUND_SOFT_DEADLINE_MS: u64 = 60_000;
/// 待压测冻结：换源第二轮软截止（候选值 30s，从真正开始派发计时）。
pub const SWITCH_SECOND_ROUND_SOFT_DEADLINE_MS: u64 = 30_000;
/// 待压测冻结：书源校验软截止（候选值 600s）。
pub const CHECK_SOFT_DEADLINE_MS: u64 = 600_000;

/// 换源候选详情/目录后台补齐：并发与单源超时（待压测冻结）。
pub const CANDIDATE_ENRICHMENT_CONCURRENCY: usize = 8;
pub const CANDIDATE_ENRICHMENT_TIMEOUT_MS: u64 = 30_000;
pub const CANDIDATE_ENRICHMENT_HOST_GATE: usize = SEARCH_HOST_GATE;

/// 结果队列候选容量（256/512，待压测冻结；先用 256 作为默认候选）。
pub const RESULT_QUEUE_CAPACITY_DEFAULT: usize = 256;
pub const RESULT_QUEUE_CAPACITY_MAX: usize = 512;
/// 源数超过该值 UI 提示“建议按分组搜索”，不静默截断（待压测冻结）。
pub const SOURCE_COUNT_GROUP_HINT_THRESHOLD: usize = 1000;

/// JS 超时配置钳制到 3～8 秒。
pub fn clamp_js_timeout_ms(configured_ms: u64) -> u64 {
    configured_ms.clamp(JS_TIMEOUT_MIN_MS, JS_TIMEOUT_MAX_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_concurrency_tiers_match_adr() {
        assert_eq!(desktop_concurrency(0), 0);
        assert_eq!(desktop_concurrency(1), 1);
        assert_eq!(desktop_concurrency(4), 4);
        assert_eq!(desktop_concurrency(5), 8);
        assert_eq!(desktop_concurrency(16), 8);
        assert_eq!(desktop_concurrency(17), 12);
        assert_eq!(desktop_concurrency(64), 12);
        assert_eq!(desktop_concurrency(65), 16);
        assert_eq!(desktop_concurrency(200), 16);
        assert_eq!(desktop_concurrency(201), 24);
        assert_eq!(desktop_concurrency(10_000), SEARCH_CONCURRENCY_MAX);
    }

    #[test]
    fn low_memory_concurrency_tiers_match_adr() {
        assert_eq!(low_memory_concurrency(0), 0);
        assert_eq!(low_memory_concurrency(3), 3);
        assert_eq!(low_memory_concurrency(5), 6);
        assert_eq!(low_memory_concurrency(17), 8);
        assert_eq!(low_memory_concurrency(65), 12);
        assert_eq!(low_memory_concurrency(711), 12);
    }

    #[test]
    fn effective_concurrency_is_min_of_all_limits() {
        assert_eq!(effective_search_concurrency(0, 24, 24, false), 0);
        assert_eq!(effective_search_concurrency(711, 0, 24, false), 0);
        assert_eq!(effective_search_concurrency(711, 24, 0, false), 0);
        assert_eq!(effective_search_concurrency(711, 24, 16, false), 16);
        assert_eq!(effective_search_concurrency(711, 24, 24, false), 24);
        assert_eq!(effective_search_concurrency(711, 24, 24, true), 12);
        assert_eq!(effective_search_concurrency(3, 24, 16, false), 3);
        assert_eq!(effective_search_concurrency(10, 5, 24, false), 5);
    }

    #[test]
    fn check_concurrency_tiers_and_cap() {
        assert_eq!(effective_check_concurrency(0, 8, false), 0);
        assert_eq!(effective_check_concurrency(3, 8, false), 3);
        assert_eq!(effective_check_concurrency(200, 8, false), 8);
        assert_eq!(effective_check_concurrency(200, 8, true), 4);
        assert_eq!(effective_check_concurrency(200, 64, false), 8);
        assert_eq!(effective_check_concurrency(200, 64, true), 4);
        assert_eq!(effective_check_concurrency(200, 0, false), 0);
        assert_eq!(effective_check_concurrency(200, 32, true), 4);
    }

    #[test]
    fn js_timeout_is_clamped_to_configured_bounds() {
        assert_eq!(clamp_js_timeout_ms(0), JS_TIMEOUT_MIN_MS);
        assert_eq!(clamp_js_timeout_ms(4_500), 4_500);
        assert_eq!(clamp_js_timeout_ms(30_000), JS_TIMEOUT_MAX_MS);
    }

    #[test]
    fn frozen_host_and_network_values_do_not_drift() {
        assert_eq!(SEARCH_HOST_GATE, 5);
        assert_eq!(CHECK_HOST_GATE, 2);
        assert_eq!(DOWNLOAD_HOST_GATE, 1);
        assert_eq!(GLOBAL_NETWORK_MAX_IN_FLIGHT, 64);
        assert_eq!(INTERACTIVE_NETWORK_RESERVED, 16);
        assert_eq!(CHECK_CONCURRENCY_MAX, 16);
    }
}
