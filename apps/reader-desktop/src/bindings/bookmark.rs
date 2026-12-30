use crate::form_state::PendingConfirm;
use crate::navigation::Route;
use crate::shell::Overlay;
use crate::*;
use xy_reader_app::safe_error_text;

pub(crate) fn apply_bookmark_snapshot(window: &ReaderSliceWindow, snapshot: &BookmarkState) {
    let items: Vec<BookmarkItem> = snapshot
        .bookmarks
        .iter()
        .enumerate()
        .map(|(index, bookmark)| {
            let note = if bookmark.note.trim().is_empty() {
                String::new()
            } else {
                format!(" · 备注：{}", bookmark.note.trim())
            };
            let excerpt = if bookmark.excerpt.trim().is_empty() {
                "无摘录".to_string()
            } else {
                bookmark.excerpt.trim().to_string()
            };
            BookmarkItem {
                index: index as i32,
                title: format!(
                    "{} · {} · 偏移 {}",
                    bookmark.book_name, bookmark.chapter_title, bookmark.chapter_offset
                )
                .into(),
                subtitle: format!("{}{}", excerpt, note).into(),
            }
        })
        .collect();
    window.set_bookmark_items(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_bookmark_message(snapshot.message.clone().unwrap_or_default().into());
    window.set_bookmark_error(snapshot.error.clone().unwrap_or_default().into());
}

/// 从设置与维护进入独立书签页：保留当前返回栈（返回回到维护页）。
pub(crate) fn open_bookmarks_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let snapshot = {
        let mut borrowed = state.borrow_mut();
        borrowed.host.bookmarks_mut().clear_message();
        borrowed.host.bookmarks_mut().load_all()
    };
    apply_bookmark_snapshot(window, &snapshot);
    window.set_bookmark_message(String::new().into());
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() != Route::Bookmarks {
            borrowed.routes.push(Route::Bookmarks);
        }
    }
    sync_route_projection(state, window);
}

/// 独立书签页确认删除（XY-SPEC-004 M12）；阅读抽屉直接移除不经过这里。
pub(crate) fn remove_bookmark_confirmed(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    index: usize,
) {
    let bookmark_id = state
        .borrow()
        .host
        .bookmarks()
        .items()
        .get(index)
        .map(|bookmark| bookmark.id.clone());
    let Some(bookmark_id) = bookmark_id else {
        return;
    };
    let (result, snapshot) = {
        let mut borrowed = state.borrow_mut();
        let result = borrowed.host.bookmarks_mut().remove(&bookmark_id);
        let snapshot = if result.is_ok() {
            borrowed.host.bookmarks_mut().load_all()
        } else {
            borrowed.host.bookmarks().snapshot()
        };
        (result, snapshot)
    };
    apply_bookmark_snapshot(window, &snapshot);
    if let Err(error) = result {
        window.set_bookmark_error(safe_error_text(&error, "删除书签失败，请稍后重试").into());
    }
}

/// 登记书签相关回调（XY-IMPL-020 R-2b）：全局书签页与阅读页书签共用。
pub(crate) fn install_bookmark_callbacks(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_bookmarks(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            open_bookmarks_view(&state, &window);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_close_bookmarks(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            // GAP-022：页面按钮承诺「← 书架」，显式回书架；Esc/系统返回走 back_bookmarks_view 保留来源页。
            let query = window.get_shelf_query().to_string();
            {
                let mut borrowed = state.borrow_mut();
                borrowed.routes.clear_to(Route::Shelf);
            }
            sync_route_projection(&state, &window);
            refresh_shelf_view(&state, &window, &query);
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_open_bookmark(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let bookmark = state
                .borrow()
                .host
                .bookmarks()
                .items()
                .get(index.max(0) as usize)
                .cloned();
            let Some(bookmark) = bookmark else {
                return;
            };
            let Some(book_id) = bookmark.book_id.clone() else {
                window.set_bookmark_error("对应书籍已删除，无法跳转".into());
                return;
            };
            open_reading_async(
                &state,
                &window,
                ReaderOpenTarget::Anchor {
                    book_id: &book_id,
                    chapter_index: bookmark.chapter_index,
                    chapter_offset: bookmark.chapter_offset,
                    excerpt: Some(bookmark.excerpt.as_str()),
                },
                false,
                move |result, _state, window| {
                    if let Err(error) = result {
                        window.set_bookmark_error(format!("跳转书签失败：{error}").into());
                    }
                },
            );
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_remove_bookmark(move |index| {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let index = index.max(0) as usize;
            let exists = state.borrow().host.bookmarks().items().get(index).is_some();
            if !exists {
                return;
            }
            open_confirm(&state, &window, PendingConfirm::DeleteBookmark(index));
        });
    }
    {
        let state = state.clone();
        let ui_weak = window.as_weak();
        window.on_toggle_bookmark(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let command = {
                let borrowed = state.borrow();
                let reader = borrowed.host.reader();
                let Some(book) = reader.book() else {
                    return;
                };
                let Some(chapter) = reader.chapter() else {
                    return;
                };
                let fallback_page_text = reader.snapshot().page_text;
                let excerpt = bookmark_excerpt_at(
                    reader.content().map(|content| content.text.as_str()),
                    reader.offset(),
                    &fallback_page_text,
                    60,
                );
                (
                    book.id.clone(),
                    book.name.clone(),
                    book.author.clone(),
                    chapter.id.clone(),
                    chapter.chapter_index,
                    reader.offset(),
                    chapter.title.clone(),
                    excerpt,
                    borrowed.host.now_ms(),
                )
            };
            let command = AddBookmarkCommand {
                book_id: command.0,
                book_name: command.1,
                book_author: command.2,
                chapter_id: Some(command.3),
                chapter_index: command.4,
                chapter_offset: command.5,
                chapter_title: command.6,
                excerpt: command.7,
                note: String::new(),
                now_ms: command.8,
            };
            let result = state.borrow_mut().host.bookmarks_mut().toggle(command);
            // 点击三点菜单中的“添加/移除书签”后关闭三点菜单。
            state.borrow_mut().overlays.remove(Overlay::ReaderMoreMenu);
            sync_reader_overlays(&state, &window);
            match result {
                Ok(_) => {
                    refresh_after_action(&state, &window);
                    let message = if window.get_bookmarked_current() {
                        "已添加书签"
                    } else {
                        "已移除书签"
                    };
                    let chapter_title = state
                        .borrow()
                        .host
                        .reader()
                        .chapter()
                        .map(|chapter| chapter.title.clone())
                        .unwrap_or_default();
                    record_reader_log(
                        &state,
                        &window,
                        "书签",
                        format!(
                            "{}：{} · 第 {} 屏",
                            message,
                            chapter_title,
                            window.get_reader_page() + 1
                        ),
                    );
                    window.set_reader_toast(message.into());
                }
                Err(error) => window
                    .set_error_text(safe_error_text(&error, "更新书签失败，请稍后重试").into()),
            }
        });
    }
}

/// Esc/窗口返回：保留来源页语义（GAP-022）。
pub(crate) fn back_bookmarks_view(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let previous = {
        let mut borrowed = state.borrow_mut();
        if borrowed.routes.current() == Route::Bookmarks {
            borrowed.routes.back()
        } else {
            borrowed.routes.current()
        }
    };
    sync_route_projection(state, window);
    if previous == Route::Shelf {
        let query = window.get_shelf_query().to_string();
        refresh_shelf_view(state, window, &query);
    }
}

/// 书签摘录从当前章节字符偏移起取，而不是从分页页首起取：滚动模式下偏移可能落在分页
/// 页内部，若仍取 `snapshot().page_text`，摘录会落到页首，恢复锚点时偏移与摘录距离可能
/// 超过 ±200 字窗口而退回章首。
fn bookmark_excerpt_at(
    content_text: Option<&str>,
    offset: i64,
    fallback_page_text: &str,
    limit: usize,
) -> String {
    if let Some(text) = content_text {
        let excerpt: String = text
            .chars()
            .skip(offset.max(0) as usize)
            .take(limit)
            .collect();
        if !excerpt.is_empty() {
            return excerpt;
        }
    }
    fallback_page_text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::bookmark_excerpt_at;

    #[test]
    fn bookmark_excerpt_starts_at_offset_not_page_start() {
        let chapter = "第 1 段：页首内容。第 2 段：滚动位置内容。";
        let offset = chapter[..chapter.find("第 2 段").unwrap()].chars().count() as i64;
        let excerpt = bookmark_excerpt_at(Some(chapter), offset, "第 1 段：页首内容。", 60);
        assert!(excerpt.starts_with("第 2 段：滚动位置内容"));
        assert!(!excerpt.starts_with("第 1 段"));
    }

    #[test]
    fn bookmark_excerpt_falls_back_to_page_text_without_content() {
        assert_eq!(
            bookmark_excerpt_at(None, 120, "第 1 段：回退页文本", 60),
            "第 1 段：回退页文本"
        );
    }
}
