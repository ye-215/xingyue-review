/// 发现页允许编辑的源字段子集。
///
/// `source_url`、`is_enabled` 与规则主体不暴露给发现页；删除/禁用/登录仍归书源管理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExploreSourceEdit {
    pub source_id: String,
    pub name: String,
    pub comment: String,
    pub group_names: Vec<String>,
    pub is_explore_enabled: bool,
}
