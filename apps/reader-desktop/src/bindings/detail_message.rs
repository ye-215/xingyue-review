use xy_reader_app::{BookDetailActionState, BookDetailState};

/// 详情页消息条的唯一投影规则（GAP-009）。
///
/// 优先级：动作结果（加入/更新/动作失败）> 详情加载失败 > 加载/更新中保留当前提示 > Ready 清空加载消息。
pub(crate) fn detail_message_for(
    state: &BookDetailState,
    action: &BookDetailActionState,
    current: &str,
) -> String {
    match action {
        BookDetailActionState::Added(result) => format!(
            "{} · 已写入 {} 章",
            if result.created {
                "已加入书架"
            } else {
                "书籍已在书架，已刷新目录"
            },
            result.chapter_count
        ),
        BookDetailActionState::Updated(result) => {
            format!("目录已更新，共 {} 章", result.chapter_count)
        }
        BookDetailActionState::Error(error) => format!("操作失败：{error}"),
        BookDetailActionState::Adding | BookDetailActionState::Updating => current.to_string(),
        BookDetailActionState::Idle => match state {
            BookDetailState::Ready(_) => String::new(),
            BookDetailState::Error(error) => format!("加载详情失败：{error}"),
            BookDetailState::Idle | BookDetailState::Loading => current.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_app::{AddBookResult, BookDetail, ChapterDraft, UpdateCatalogResult};

    fn ready() -> BookDetailState {
        BookDetailState::Ready(BookDetail {
            detail_key: "k".into(),
            source_id: None,
            source_key: "fixture".into(),
            source_name: "夹具源".into(),
            book_url: "book://1".into(),
            toc_url: "toc://1".into(),
            name: "剑录".into(),
            author: "作者".into(),
            book_type: "text".into(),
            cover_url: None,
            intro: None,
            chapters: vec![ChapterDraft::new("ch://1", "第一章")],
        })
    }

    #[test]
    fn ready_idle_clears_stale_loading_message() {
        assert_eq!(
            detail_message_for(&ready(), &BookDetailActionState::Idle, "正在加载详情…"),
            ""
        );
    }

    #[test]
    fn loading_state_keeps_current_message_and_error_state_builds_load_error() {
        let loading = BookDetailState::Loading;
        assert_eq!(
            detail_message_for(&loading, &BookDetailActionState::Idle, "正在加载详情…"),
            "正在加载详情…"
        );
        let error = BookDetailState::Error("书籍或书源不存在，请刷新后重试".into());
        assert_eq!(
            detail_message_for(&error, &BookDetailActionState::Idle, "正在加载详情…"),
            "加载详情失败：书籍或书源不存在，请刷新后重试"
        );
    }

    #[test]
    fn action_result_takes_priority_over_detail_state() {
        let added = BookDetailActionState::Added(AddBookResult {
            book_id: "b1".into(),
            created: true,
            chapter_count: 4,
        });
        assert_eq!(
            detail_message_for(&ready(), &added, "正在加载详情…"),
            "已加入书架 · 已写入 4 章"
        );
        let updated = BookDetailActionState::Updated(UpdateCatalogResult {
            book_id: "b1".into(),
            chapter_count: 6,
            latest_chapter_title: None,
        });
        assert_eq!(
            detail_message_for(&ready(), &updated, ""),
            "目录已更新，共 6 章"
        );
        let failed = BookDetailActionState::Error("请稍后重试".into());
        assert_eq!(
            detail_message_for(&ready(), &failed, ""),
            "操作失败：请稍后重试"
        );
    }
}
