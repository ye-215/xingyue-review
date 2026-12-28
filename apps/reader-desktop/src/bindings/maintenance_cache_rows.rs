use super::maintenance::{format_bytes, format_local_time};
use crate::CacheKindRow;
use xy_reader_app::{CacheKindSummary, CacheOverview};

pub(crate) fn build_cache_rows(overview: Option<&CacheOverview>) -> Vec<CacheKindRow> {
    let Some(overview) = overview else {
        return Vec::new();
    };
    overview
        .by_kind
        .iter()
        .map(cache_kind_row)
        .collect::<Vec<_>>()
}

/// GAP-081：空分类禁用单类清理；`Other` 仅展示，清空/加载失败由调用方保留旧投影。
pub(crate) fn cache_kind_row(row: &CacheKindSummary) -> CacheKindRow {
    let clearable = row.kind.is_clearable();
    CacheKindRow {
        kind: row.kind.as_str().unwrap_or("other").into(),
        label: row.kind.label().into(),
        count_text: format!("{} 条", row.entry_count).into(),
        bytes_text: format_bytes(row.byte_size).into(),
        accessed_text: row
            .last_accessed_at
            .map(|ms| format!("最近访问 {}", format_local_time(ms)))
            .unwrap_or_else(|| "从未访问".to_string())
            .into(),
        clearable,
        enabled: clearable && row.entry_count > 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_app::CacheKind;

    fn summary(kind: CacheKind, entry_count: u64) -> CacheKindSummary {
        CacheKindSummary {
            kind,
            entry_count,
            byte_size: 0,
            last_accessed_at: None,
        }
    }

    #[test]
    fn cache_kind_row_disables_empty_clearable_and_other_rows() {
        let empty_chapter = cache_kind_row(&summary(CacheKind::Chapter, 0));
        assert!(empty_chapter.clearable);
        assert!(!empty_chapter.enabled);

        let filled_chapter = cache_kind_row(&summary(CacheKind::Chapter, 2));
        assert!(filled_chapter.clearable);
        assert!(filled_chapter.enabled);

        let other = cache_kind_row(&summary(CacheKind::Other, 3));
        assert!(!other.clearable);
        assert!(!other.enabled);
    }
}
