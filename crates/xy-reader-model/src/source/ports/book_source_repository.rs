use crate::source::{
    BookSource, BookSourceDraft, BookSourceEdit, BookSourceListItem, BookSourceRuleEdit,
    BookSourceWriteOutcome,
};
use crate::ReadingError;

pub trait BookSourceRepository: Send + Sync {
    fn list_sources(&self) -> Result<Vec<BookSourceListItem>, ReadingError>;
    fn get_source(&self, source_id: &str) -> Result<Option<BookSource>, ReadingError>;
    fn upsert_import_draft(
        &self,
        draft: &BookSourceDraft,
        now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, ReadingError>;
    fn update_source(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), ReadingError>;
    /// 基础字段与六页签规则字段同事务保存；默认实现兼容未覆盖规则列的测试替身。
    fn update_source_with_rules(
        &self,
        edit: &BookSourceEdit,
        _rules: &BookSourceRuleEdit,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.update_source(edit, now_ms)
    }
    /// 只改 manual_order，不改 updated_at；未知 id 返回 InvalidInput。
    fn set_manual_order(&self, source_id: &str, manual_order: i64) -> Result<(), ReadingError>;
    /// 单事务完成置顶值计算与写入，返回写入后的 manual_order；取消置顶写 0。
    fn set_source_pinned(&self, source_id: &str, pinned: bool) -> Result<i64, ReadingError>;
}
