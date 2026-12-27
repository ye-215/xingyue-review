use xy_reader_app::ExploreStatus;

/// 发现状态到 Slint 字符串状态码的统一映射（GAP-011 抽取，保持 explore Binder 行数棘轮）。
pub(crate) fn status_code(status: ExploreStatus) -> &'static str {
    match status {
        ExploreStatus::Idle => "idle",
        ExploreStatus::Loading => "loading",
        ExploreStatus::Ready => "ready",
        ExploreStatus::Empty => "empty",
        ExploreStatus::Error => "error",
    }
}

/// 分类区域消息：加载/空态/无缓存错误态使用动作级前缀，有缓存时沿用书单错误横幅。
pub(crate) fn category_message(status: ExploreStatus, has_cache: bool, error: &str) -> String {
    match status {
        ExploreStatus::Loading if !has_cache => "正在加载分类…".into(),
        ExploreStatus::Empty => "该源暂无分类".into(),
        ExploreStatus::Error if !has_cache => {
            if error.trim().is_empty() {
                "加载分类失败，请重试".into()
            } else {
                format!("加载分类失败：{error}")
            }
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_message_keeps_action_prefix_and_avoids_duplicate_fallback() {
        assert_eq!(
            category_message(ExploreStatus::Error, false, "请稍后重试"),
            "加载分类失败：请稍后重试"
        );
        assert_eq!(
            category_message(ExploreStatus::Error, false, ""),
            "加载分类失败，请重试"
        );
        assert_eq!(
            category_message(ExploreStatus::Loading, false, ""),
            "正在加载分类…"
        );
        assert_eq!(
            category_message(ExploreStatus::Empty, false, ""),
            "该源暂无分类"
        );
        assert_eq!(
            category_message(ExploreStatus::Error, true, "请稍后重试"),
            ""
        );
    }
}
