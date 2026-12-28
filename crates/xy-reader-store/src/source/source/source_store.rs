use std::collections::HashMap;

use xy_reader_model::{BookSource, BookSourceDraft, BookSourceEdit, BookSourceWriteOutcome};

use crate::DataError;

pub trait SourceStore: Send + Sync {
    fn list_book_sources(&self) -> Result<Vec<BookSource>, DataError>;
    fn get_book_source(&self, source_id: &str) -> Result<Option<BookSource>, DataError>;
    fn upsert_book_source_draft(
        &self,
        draft: &BookSourceDraft,
        now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, DataError>;
    fn update_book_source(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), DataError>;
    fn list_book_source_group_names(&self, source_id: &str) -> Result<Vec<String>, DataError>;

    /// OBS-036：批量读取书源分组名称，避免列表页逐源 N+1 查询；默认实现兼容测试替身。
    fn list_book_source_group_names_all(&self) -> Result<HashMap<String, Vec<String>>, DataError> {
        let mut map = HashMap::new();
        for source in self.list_book_sources()? {
            let names = self.list_book_source_group_names(&source.id)?;
            map.insert(source.id, names);
        }
        Ok(map)
    }
    fn set_manual_order(&self, source_id: &str, manual_order: i64) -> Result<(), DataError>;
    fn set_source_pinned(&self, source_id: &str, pinned: bool) -> Result<i64, DataError>;
}
