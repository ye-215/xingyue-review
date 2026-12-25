use crate::ReadingError;

pub const MAX_BOOK_GROUP_NAME_CHARS: usize = 12;
pub const RESERVED_BOOK_GROUP_NAMES: [&str; 2] = ["全部", "默认"];

/// 统一的自定义分组名校验：trim 后非空、按 Unicode 标量 ≤12、拒绝保留名「全部」「默认」。
pub fn validate_book_group_name(name: &str) -> Result<String, ReadingError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(ReadingError::InvalidInput("分组名称不能为空".into()));
    }
    if trimmed.chars().count() > MAX_BOOK_GROUP_NAME_CHARS {
        return Err(ReadingError::InvalidInput(format!(
            "分组名称不能超过 {MAX_BOOK_GROUP_NAME_CHARS} 个字"
        )));
    }
    if RESERVED_BOOK_GROUP_NAMES.contains(&trimmed) {
        return Err(ReadingError::InvalidInput(
            "「全部」「默认」为内置分组名，不能使用".into(),
        ));
    }
    Ok(trimmed.to_string())
}
