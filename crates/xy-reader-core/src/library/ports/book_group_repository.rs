use crate::library::{BookGroup, BookGroupSummary, BookSummary};
use crate::ReadingError;

/// 书架分组端口：写操作均应在实现层单事务执行；「全部」「默认」为虚拟只读汇总。
pub trait BookGroupRepository: Send + Sync {
    fn list_groups(&self) -> Result<Vec<BookGroup>, ReadingError>;
    fn list_group_summaries(&self) -> Result<Vec<BookGroupSummary>, ReadingError>;
    fn ensure_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError>;
    fn create_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, ReadingError>;
    fn rename_group(&self, group_id: &str, name: &str, now_ms: i64) -> Result<bool, ReadingError>;
    /// 自定义分组集合必须与当前集合完全一致；按传入顺序写 sort_order=0..n。
    fn reorder_groups(
        &self,
        ordered_group_ids: &[String],
        now_ms: i64,
    ) -> Result<bool, ReadingError>;
    /// 仅删除自定义分组与成员关系，不删书；不存在返回 false，内置/非法返回 InvalidInput。
    fn delete_group(&self, group_id: &str) -> Result<bool, ReadingError>;
    /// 批量移动：先清旧自定义成员，再按目标写入；None 表示移入「默认」。任一失败整体回滚。
    fn move_books_to_group(
        &self,
        book_ids: &[String],
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, ReadingError>;
    fn assign_book(&self, book_id: &str, group_id: &str, now_ms: i64) -> Result<(), ReadingError>;
    fn list_books_in_group(&self, group_id: &str) -> Result<Vec<BookSummary>, ReadingError>;
    fn list_default_group_books(&self) -> Result<Vec<BookSummary>, ReadingError>;
}
