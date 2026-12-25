use crate::ReadingError;

/// 用户选中的查询词：只做 trim 校验，不改变界面展示的原文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryQuery {
    pub text: String,
}

impl DictionaryQuery {
    pub fn parse(input: &str) -> Result<Self, ReadingError> {
        let text = input.trim();
        if text.is_empty() {
            return Err(ReadingError::InvalidInput("请选择要查询的文字".into()));
        }
        Ok(Self {
            text: text.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_rejects_blank_queries() {
        assert_eq!(DictionaryQuery::parse("  星阅 ").unwrap().text, "星阅");
        assert!(matches!(
            DictionaryQuery::parse(" \n\t "),
            Err(ReadingError::InvalidInput(_))
        ));
    }
}
