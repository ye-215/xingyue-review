use std::sync::Arc;

use xy_reader_model::{
    BookSource, BookSourceDraft, BookSourceEdit, BookSourceListItem, BookSourceRepository,
    BookSourceRuleEdit, BookSourceWriteOutcome, ReadingError,
};

use crate::source::source::SourceStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

/// 书源仓储：列表/导入 upsert/基础编辑；Legado 兼容解析不在本层，由 ImportPort 负责。
pub struct DefaultSourceRepository {
    store: Arc<dyn SourceStore>,
}

impl DefaultSourceRepository {
    pub fn new(store: Arc<dyn SourceStore>) -> Self {
        Self { store }
    }
}

impl BookSourceRepository for DefaultSourceRepository {
    fn list_sources(&self) -> Result<Vec<BookSourceListItem>, ReadingError> {
        let sources = self.store.list_book_sources().map_err(map_err)?;
        let mut group_map = self
            .store
            .list_book_source_group_names_all()
            .map_err(map_err)?;
        let mut items = Vec::with_capacity(sources.len());
        for source in sources {
            let group_names = group_map.remove(&source.id).unwrap_or_default();
            items.push(BookSourceListItem {
                source,
                group_names,
            });
        }
        Ok(items)
    }

    fn get_source(&self, source_id: &str) -> Result<Option<BookSource>, ReadingError> {
        self.store.get_book_source(source_id).map_err(map_err)
    }

    fn upsert_import_draft(
        &self,
        draft: &BookSourceDraft,
        now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, ReadingError> {
        self.store
            .upsert_book_source_draft(draft, now_ms)
            .map_err(map_err)
    }

    fn update_source(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), ReadingError> {
        self.store.update_book_source(edit, now_ms).map_err(map_err)
    }

    fn update_source_with_rules(
        &self,
        edit: &BookSourceEdit,
        rules: &BookSourceRuleEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.store
            .update_book_source_with_rules(edit, rules, now_ms)
            .map_err(map_err)
    }

    fn set_manual_order(&self, source_id: &str, manual_order: i64) -> Result<(), ReadingError> {
        self.store
            .set_manual_order(source_id, manual_order)
            .map_err(map_err)
    }

    fn set_source_pinned(&self, source_id: &str, pinned: bool) -> Result<i64, ReadingError> {
        self.store
            .set_source_pinned(source_id, pinned)
            .map_err(map_err)
    }
}
