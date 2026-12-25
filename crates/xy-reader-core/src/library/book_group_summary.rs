use serde::{Deserialize, Serialize};

/// 书架分组只读汇总（XY-PLAN-007 v1.3 §2.3）。
///
/// 「全部」「默认」为虚拟只读项：id 为 None、is_builtin=true，不落 book_groups 行。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookGroupSummary {
    pub id: Option<String>,
    pub group_code: Option<String>,
    pub name: String,
    pub is_builtin: bool,
    pub sort_order: i64,
    pub book_count: u32,
}

impl BookGroupSummary {
    pub const ALL_CODE: &'static str = "all";
    pub const DEFAULT_CODE: &'static str = "default";
}
