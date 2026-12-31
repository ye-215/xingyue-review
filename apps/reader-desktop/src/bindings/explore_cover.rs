//! 发现书单封面投影（XY-PLAN-023 CHAIN-02）。
//! 从旧 `explore.rs` 抽出，避免触碰迁移旧文件行数棘轮；只做封面投影与调度。

use std::cell::RefCell;
use std::rc::Rc;

use crate::navigation::Route;
use crate::*;
use xy_reader_app::ExploreBooksState;

/// 按共享封面 loader 为书单项生成封面图；加载中/失败保持默认空图由 CoverArt 显示占位。
pub(super) fn book_items(
    app_state: &mut AppState,
    books_state: &ExploreBooksState,
) -> Vec<ExploreBookItem> {
    let show_covers = app_state.host.appearance().show_covers();
    books_state
        .items
        .iter()
        .map(|book| {
            let cover_url = book.cover_url.clone().unwrap_or_default();
            let cover_image = shelf_covers::cover_image(app_state, &cover_url, show_covers);
            ExploreBookItem {
                detail_key: book.detail_key.clone().into(),
                cover_url: cover_url.into(),
                cover_image,
                name: book.name.clone().into(),
                author: book.author.clone().into(),
                source_name: book.source_name.clone().into(),
                book_type_label: book.book_type.label().into(),
                latest_chapter: book
                    .latest_chapter_title
                    .clone()
                    .filter(|title| !title.trim().is_empty())
                    .unwrap_or_else(|| "暂无最新章节".to_string())
                    .into(),
                intro: book.intro.clone().into(),
            }
        })
        .collect()
}

/// 仅在发现/书单路由可见时补调度 Pending 封面，其他路由不触发无谓后台任务。
pub(super) fn schedule_if_visible(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    if matches!(
        state.borrow().routes.current(),
        Route::Discover | Route::ExploreBooks
    ) {
        shelf_covers::schedule_pending_covers(state, window);
    }
}
