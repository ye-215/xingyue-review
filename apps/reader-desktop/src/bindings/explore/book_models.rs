//! 发现页书单模型投影（XY-PLAN-035 P0）：书单行按签名增量更新，封面到达只更新对应行；
//! 书单追加时保留句柄原位 push。

use std::hash::{Hash, Hasher};

use super::*;
use crate::bindings::shelf_covers;
use slint::Model;

fn book_base_sig(book: &xy_reader_app::ExploreBook) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    book.detail_key.hash(&mut hasher);
    book.source_key.hash(&mut hasher);
    book.name.hash(&mut hasher);
    book.author.hash(&mut hasher);
    book.source_name.hash(&mut hasher);
    book.book_type.label().hash(&mut hasher);
    book.cover_url.hash(&mut hasher);
    book.intro.hash(&mut hasher);
    book.latest_chapter_title.hash(&mut hasher);
    hasher.finish()
}

fn book_item(
    book: &xy_reader_app::ExploreBook,
    cache: &mut crate::bindings::cover_memory::CoverMemoryCache,
    versions: &mut std::collections::HashMap<String, String>,
    show_covers: bool,
) -> ExploreBookItem {
    let cover_url = book.cover_url.clone().unwrap_or_default();
    let cover_image = shelf_covers::cover_image_parts(cache, versions, &cover_url, show_covers);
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
}

pub(super) fn collect_book_meta(state: &Rc<RefCell<AppState>>) -> Option<(Vec<String>, Vec<u64>)> {
    let borrowed = state.borrow();
    let books = borrowed.host.explore().selected_books()?;
    let show_covers = borrowed.host.appearance().show_covers();
    let mut keys = Vec::with_capacity(books.items.len());
    let mut sigs = Vec::with_capacity(books.items.len());
    for book in &books.items {
        let cover_url = book.cover_url.as_deref().unwrap_or("");
        let cover_token = shelf_covers::cover_token_parts(
            &borrowed.cover_cache,
            &borrowed.cover_versions,
            cover_url,
            show_covers,
        );
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        book_base_sig(book).hash(&mut hasher);
        cover_token.hash(&mut hasher);
        keys.push(book.detail_key.clone());
        sigs.push(hasher.finish());
    }
    Some((keys, sigs))
}

pub(super) fn build_book_items_at(
    state: &Rc<RefCell<AppState>>,
    indices: &[usize],
) -> Vec<(usize, ExploreBookItem)> {
    let (seeds, show_covers) = {
        let borrowed = state.borrow();
        let show_covers = borrowed.host.appearance().show_covers();
        let books = borrowed
            .host
            .explore()
            .selected_books()
            .map(|state| {
                indices
                    .iter()
                    .filter_map(|index| state.items.get(*index).cloned().map(|book| (*index, book)))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        (books, show_covers)
    };
    let mut borrowed = state.borrow_mut();
    let app = &mut *borrowed;
    seeds
        .into_iter()
        .map(|(index, book)| {
            let item = book_item(
                &book,
                &mut app.cover_cache,
                &mut app.cover_versions,
                show_covers,
            );
            (index, item)
        })
        .collect()
}

pub(super) fn update_books_ui(
    window: &ReaderSliceWindow,
    state: &Rc<RefCell<AppState>>,
    meta: Option<(Vec<String>, Vec<u64>)>,
) {
    let ui = window.global::<ExploreUi>();
    let (keys, sigs) = match meta {
        Some((keys, sigs)) => (keys, sigs),
        None => {
            let mut borrowed = state.borrow_mut();
            let cache = &mut borrowed.explore_projection;
            if !cache.books_keys.is_empty() || cache.books_model.is_some() {
                cache.books_keys.clear();
                cache.books_row_sigs.clear();
                cache.books_model = None;
                ui.set_books(slint::ModelRc::new(slint::VecModel::from(Vec::<
                    ExploreBookItem,
                >::new(
                ))));
            }
            return;
        }
    };
    let previous = {
        let borrowed = state.borrow();
        let cache = &borrowed.explore_projection;
        if cache.books_keys == keys && cache.books_row_sigs == sigs {
            None
        } else {
            Some((
                cache.books_keys.clone(),
                cache.books_row_sigs.clone(),
                cache.books_model.clone(),
            ))
        }
    };
    let Some((old_keys, old_sigs, old_model)) = previous else {
        return;
    };
    let appendable = keys.len() >= old_keys.len() && keys.starts_with(&old_keys);
    if appendable {
        let old_len = old_keys.len();
        let changed_prefix: Vec<usize> = (0..old_len)
            .filter(|index| old_sigs[*index] != sigs[*index])
            .collect();
        let suffix: Vec<usize> = (old_len..keys.len()).collect();
        if let Some(vec) = old_model.as_ref().and_then(|model| {
            model
                .as_any()
                .downcast_ref::<slint::VecModel<ExploreBookItem>>()
        }) {
            for (index, item) in build_book_items_at(state, &changed_prefix) {
                vec.set_row_data(index, item);
            }
            for (_, item) in build_book_items_at(state, &suffix) {
                vec.push(item);
            }
            let mut borrowed = state.borrow_mut();
            let cache = &mut borrowed.explore_projection;
            cache.books_keys = keys;
            cache.books_row_sigs = sigs;
            return;
        }
    }
    let items: Vec<ExploreBookItem> =
        build_book_items_at(state, &(0..keys.len()).collect::<Vec<_>>())
            .into_iter()
            .map(|(_, item)| item)
            .collect();
    let model = slint::ModelRc::new(slint::VecModel::from(items));
    ui.set_books(model.clone());
    let mut borrowed = state.borrow_mut();
    let cache = &mut borrowed.explore_projection;
    cache.books_keys = keys;
    cache.books_row_sigs = sigs;
    cache.books_model = Some(model);
}
