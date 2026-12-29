//! 缓存任务模型（XY-PLAN-025 Phase 3）：手动批量范围、任务状态与投影快照。
//!
//! 业务状态归 App/Feature，UI Binder 只读取 [`CacheTaskSnapshot`] 并转发命令。

use serde::{Deserialize, Serialize};

use crate::library::Chapter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CacheTaskState {
    #[default]
    Idle,
    Running,
    Pausing,
    Paused,
    Cancelling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CacheRangeMode {
    /// 当前章之后（不含当前章）。
    #[default]
    AfterCurrent,
    /// 从当前章起。
    FromCurrent,
    /// 全书。
    WholeBook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheJobPriority {
    /// P0 当前章加载/刷新。
    Current = 0,
    /// P1 下一章优先预取。
    Next = 1,
    /// P2 手动批量缓存。
    Manual = 2,
    /// P3 其他自动预取（前文）。
    Prefetch = 3,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CacheTaskSnapshot {
    pub state: CacheTaskState,
    pub total: usize,
    pub cached: usize,
    pub downloading: usize,
    pub waiting: usize,
    pub failed: usize,
    /// 尚未确认已有缓存正文的章节数（由队列状态推导，不伪造演示数据）。
    pub missing: usize,
    pub range_mode: CacheRangeMode,
    pub start_index: i64,
    pub end_index: i64,
}

/// 按范围模式与起止 `chapter_index` 选出可缓存正文章节（跳过卷条）。
///
/// - `AfterCurrent`：`chapter_index > start_index` 且 `<= end_index`；
/// - `FromCurrent`：`chapter_index >= start_index` 且 `<= end_index`；
/// - `WholeBook`：忽略起止值，选全书非卷章节；
/// - 若 `end_index < start_index` 且非全书模式，则返回空。
pub fn select_cache_chapters(
    chapters: &[Chapter],
    mode: CacheRangeMode,
    start_index: i64,
    end_index: i64,
) -> Vec<Chapter> {
    let mut selected: Vec<Chapter> = chapters
        .iter()
        .filter(|chapter| !chapter.is_volume)
        .filter(|chapter| match mode {
            CacheRangeMode::AfterCurrent => {
                chapter.chapter_index > start_index && chapter.chapter_index <= end_index
            }
            CacheRangeMode::FromCurrent => {
                chapter.chapter_index >= start_index && chapter.chapter_index <= end_index
            }
            CacheRangeMode::WholeBook => true,
        })
        .cloned()
        .collect();
    selected.sort_by_key(|chapter| chapter.chapter_index);
    selected
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(index: i64, volume: bool) -> Chapter {
        let mut c = Chapter::new("book-1", index, format!("u{index}"), format!("第{index}章"));
        c.is_volume = volume;
        c
    }

    #[test]
    fn selects_ranges_and_skips_volume_entries() {
        let chapters = vec![
            chapter(0, false),
            chapter(1, true),
            chapter(2, false),
            chapter(3, false),
            chapter(4, false),
        ];
        let after = select_cache_chapters(&chapters, CacheRangeMode::AfterCurrent, 1, 4);
        assert_eq!(
            after.iter().map(|c| c.chapter_index).collect::<Vec<_>>(),
            vec![2, 3, 4]
        );
        let from = select_cache_chapters(&chapters, CacheRangeMode::FromCurrent, 2, 3);
        assert_eq!(
            from.iter().map(|c| c.chapter_index).collect::<Vec<_>>(),
            vec![2, 3]
        );
        let whole = select_cache_chapters(&chapters, CacheRangeMode::WholeBook, 9, -1);
        assert_eq!(
            whole.iter().map(|c| c.chapter_index).collect::<Vec<_>>(),
            vec![0, 2, 3, 4]
        );
        assert!(select_cache_chapters(&chapters, CacheRangeMode::FromCurrent, 3, 2).is_empty());
    }
}
