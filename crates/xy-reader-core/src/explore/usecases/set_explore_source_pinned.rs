use std::sync::Arc;

use crate::source::BookSourceRepository;
use crate::ReadingError;

/// 源入口置顶/取消置顶：只表达最小排序意图，最小/最大值读取与写入由仓储单事务完成。
pub const SOURCE_PIN_BASE: i64 = -1_000_000_000_000;

pub struct SetExploreSourcePinned {
    sources: Arc<dyn BookSourceRepository>,
}

impl SetExploreSourcePinned {
    pub fn new(sources: Arc<dyn BookSourceRepository>) -> Self {
        Self { sources }
    }

    pub fn execute(&self, source_id: &str, pinned: bool) -> Result<i64, ReadingError> {
        if source_id.trim().is_empty() {
            return Err(ReadingError::InvalidInput("发现源标识不能为空".into()));
        }
        self.sources.set_source_pinned(source_id, pinned)
    }
}
