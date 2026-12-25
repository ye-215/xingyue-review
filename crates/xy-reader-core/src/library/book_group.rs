use serde::{Deserialize, Serialize};

/// 书架分组：同一本书可属于多个分组，成员关系存 book_group_members。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookGroup {
    pub id: String,
    pub group_code: Option<String>,
    pub name: String,
    pub cover_key: Option<String>,
    pub sort_order: i64,
    pub is_visible: bool,
    pub is_builtin: bool,
    pub is_private: bool,
    pub created_at: i64,
    pub updated_at: i64,
}
