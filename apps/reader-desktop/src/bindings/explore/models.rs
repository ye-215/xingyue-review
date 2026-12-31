//! 发现页模型投影（XY-PLAN-035 P0）：分组/入口/选中分类/书单分别按签名增量更新，
//! 入口行与书单行保留 Slint 模型句柄，仅变化行 set_row_data、追加行 push，避免整页重建。

use std::hash::{Hash, Hasher};

use super::book_models::{collect_book_meta, update_books_ui};
use super::entry_models::{build_entry_items_at, collect_entry_meta, EntryMeta};
use super::*;
use crate::bindings::explore_projection::{category_message, status_code};
use slint::Model;

fn hash_value<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn update_entries_ui(window: &ReaderSliceWindow, state: &Rc<RefCell<AppState>>, meta: &EntryMeta) {
    let ui = window.global::<ExploreUi>();
    let previous = {
        let borrowed = state.borrow();
        let cache = &borrowed.explore_projection;
        if cache.entries_keys == meta.keys && cache.entries_row_sigs == meta.sigs {
            None
        } else {
            Some((
                cache.entries_keys.clone(),
                cache.entries_row_sigs.clone(),
                cache.entries_model.clone(),
            ))
        }
    };
    let Some((old_keys, old_sigs, old_model)) = previous else {
        return;
    };
    let appendable = meta.keys.len() >= old_keys.len() && meta.keys.starts_with(&old_keys);
    if appendable {
        let old_len = old_keys.len();
        let changed_prefix: Vec<usize> = (0..old_len)
            .filter(|index| old_sigs[*index] != meta.sigs[*index])
            .collect();
        let suffix: Vec<usize> = (old_len..meta.keys.len()).collect();
        let model = old_model.clone().or_else(|| {
            // 旧模型缺失时退回整表重建。
            None
        });
        if let Some(vec) = model.as_ref().and_then(|model| {
            model
                .as_any()
                .downcast_ref::<slint::VecModel<ExploreEntryItem>>()
        }) {
            for (index, item) in build_entry_items_at(state, &changed_prefix) {
                vec.set_row_data(index, item);
            }
            for (_, item) in build_entry_items_at(state, &suffix) {
                vec.push(item);
            }
            let mut borrowed = state.borrow_mut();
            let cache = &mut borrowed.explore_projection;
            cache.entries_keys = meta.keys.clone();
            cache.entries_row_sigs = meta.sigs.clone();
            return;
        }
    }
    let items: Vec<ExploreEntryItem> =
        build_entry_items_at(state, &(0..meta.keys.len()).collect::<Vec<_>>())
            .into_iter()
            .map(|(_, item)| item)
            .collect();
    let model = slint::ModelRc::new(slint::VecModel::from(items));
    ui.set_entries(model.clone());
    let mut borrowed = state.borrow_mut();
    let cache = &mut borrowed.explore_projection;
    cache.entries_keys = meta.keys.clone();
    cache.entries_row_sigs = meta.sigs.clone();
    cache.entries_model = Some(model);
}

pub(super) fn apply_models_to_ui(
    window: &ReaderSliceWindow,
    app_state: &Rc<RefCell<AppState>>,
    layout_class: i32,
) {
    let started = std::time::Instant::now();
    let ui = window.global::<ExploreUi>();
    ui.set_layout_class(layout_class);

    // 分组模型：签名 = 分组选项 + 当前过滤，未变化跳过重设。
    let (group_options, group_filter) = {
        let borrowed = app_state.borrow();
        let feature = borrowed.host.explore();
        (
            feature.group_options(),
            feature.state().group_filter.clone(),
        )
    };
    let groups_sig = hash_value(&(&group_options, &group_filter));
    let groups_changed = app_state
        .borrow()
        .explore_projection
        .groups_sig
        .is_none_or(|sig| sig != groups_sig);
    if groups_changed {
        let groups: Vec<ExploreGroupItem> = group_options
            .iter()
            .map(|name| ExploreGroupItem {
                name: name.clone().into(),
                is_selected: if name == "全部" {
                    group_filter.is_none()
                } else {
                    group_filter.as_deref() == Some(name.as_str())
                },
            })
            .collect();
        ui.set_groups(slint::ModelRc::new(slint::VecModel::from(groups)));
        app_state.borrow_mut().explore_projection.groups_sig = Some(groups_sig);
    }

    let entry_meta = collect_entry_meta(app_state);
    update_entries_ui(window, app_state, &entry_meta);

    let (
        entries_status,
        entries_error,
        entries_message,
        entries_stale,
        selected_source,
        selected_category,
        selected_name,
    ) = {
        let borrowed = app_state.borrow();
        let feature = borrowed.host.explore();
        let snapshot = feature.state();
        let selected_source = snapshot.selected_source_id.clone().unwrap_or_default();
        let selected_category = snapshot.selected_category_key.clone().unwrap_or_default();
        let selected_name = snapshot
            .entries
            .iter()
            .find(|entry| entry.source_id == selected_source)
            .map(|entry| entry.name.clone())
            .unwrap_or_default();
        (
            snapshot.entries_status,
            snapshot.error.clone().unwrap_or_default(),
            snapshot.message.clone().unwrap_or_default(),
            snapshot.stale,
            selected_source,
            selected_category,
            selected_name,
        )
    };
    ui.set_entries_status(status_code(entries_status).into());
    ui.set_entries_error(entries_error.into());
    ui.set_entries_message(entries_message.into());
    ui.set_entries_stale(entries_stale);
    ui.set_entries_total(entry_meta.total.min(i32::MAX as usize) as i32);
    ui.set_selected_source_id(selected_source.clone().into());
    ui.set_selected_source_name(selected_name.clone().into());

    // 选中分类模型：签名包含源/分类/分类列表/状态/错误，未变化跳过。
    let selected_sig = {
        let borrowed = app_state.borrow();
        let feature = borrowed.host.explore();
        let snapshot = feature.state();
        let categories = snapshot.categories_by_source.get(&selected_source);
        let status = snapshot
            .categories_status_by_source
            .get(&selected_source)
            .copied()
            .unwrap_or(ExploreStatus::Idle);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        selected_source.hash(&mut hasher);
        selected_category.hash(&mut hasher);
        if let Some(categories) = categories {
            for category in categories {
                category.source_id.hash(&mut hasher);
                category.category_key.hash(&mut hasher);
                category.title.hash(&mut hasher);
                category.order.hash(&mut hasher);
            }
        }
        status_code(status).hash(&mut hasher);
        snapshot.error.hash(&mut hasher);
        hasher.finish()
    };
    if app_state
        .borrow()
        .explore_projection
        .selected_categories_sig
        .is_none_or(|sig| sig != selected_sig)
    {
        let borrowed = app_state.borrow();
        let feature = borrowed.host.explore();
        let snapshot = feature.state();
        let selected_categories = snapshot
            .categories_by_source
            .get(&selected_source)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let selected_category_items: Vec<ExploreCategoryItem> = selected_categories
            .iter()
            .map(|category| ExploreCategoryItem {
                source_id: selected_source.clone().into(),
                category_key: category.category_key.clone().into(),
                title: category.title.clone().into(),
                is_selected: selected_category == category.category_key,
            })
            .collect();
        drop(borrowed);
        ui.set_selected_categories(slint::ModelRc::new(slint::VecModel::from(
            selected_category_items,
        )));
        app_state
            .borrow_mut()
            .explore_projection
            .selected_categories_sig = Some(selected_sig);
    }
    let (
        selected_categories_status,
        selected_categories_message,
        selected_category_title,
        books_meta,
    ) = {
        let borrowed = app_state.borrow();
        let feature = borrowed.host.explore();
        let snapshot = feature.state();
        let selected_categories = snapshot
            .categories_by_source
            .get(&selected_source)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let status = if selected_source.is_empty() {
            ExploreStatus::Idle
        } else {
            snapshot
                .categories_status_by_source
                .get(&selected_source)
                .copied()
                .unwrap_or(ExploreStatus::Idle)
        };
        let message = if selected_source.is_empty() {
            String::new()
        } else {
            category_message(
                status,
                !selected_categories.is_empty(),
                snapshot.error.as_deref().unwrap_or_default(),
            )
        };
        let title = selected_categories
            .iter()
            .find(|category| category.category_key == selected_category)
            .map(|category| category.title.clone())
            .unwrap_or_default();
        drop(borrowed);
        let books_meta = collect_book_meta(app_state);
        (status, message, title, books_meta)
    };
    ui.set_selected_categories_status(status_code(selected_categories_status).into());
    ui.set_selected_categories_message(selected_categories_message.into());
    ui.set_selected_category_title(selected_category_title.clone().into());
    let books_meta_len = books_meta.as_ref().map(|(keys, _)| keys.len()).unwrap_or(0);
    update_books_ui(window, app_state, books_meta);

    let (books_status, books_has_more, books_loading_more, books_page_label) = {
        let borrowed = app_state.borrow();
        let snapshot = borrowed.host.explore().state();
        let books = snapshot
            .selected_source_id
            .as_ref()
            .and_then(|_| borrowed.host.explore().selected_books());
        let status = snapshot.books_status;
        let has_more = books.map(|state| state.has_more).unwrap_or(false);
        let loading_more =
            status == ExploreStatus::Loading && books.is_some_and(|state| !state.items.is_empty());
        let label = books
            .map(|state| {
                let mut label = format!(
                    "第 {} 页 · 已加载 {} 本",
                    state.loaded_page,
                    state.items.len()
                );
                if state.has_more {
                    label.push_str(" · 可加载更多");
                }
                label
            })
            .unwrap_or_default();
        (status, has_more, loading_more, label)
    };
    ui.set_books_status(status_code(books_status).into());
    ui.set_books_message(entries_error_or_empty(app_state).into());
    ui.set_books_source_name(selected_name.into());
    ui.set_books_title(
        if selected_source.is_empty() || selected_category.is_empty() {
            "发现 / 书单".to_string()
        } else if selected_category_title.is_empty() {
            format!("发现 / {selected_category}")
        } else {
            format!("发现 / {selected_category_title}")
        }
        .into(),
    );
    ui.set_books_has_more(books_has_more);
    ui.set_books_loading_more(books_loading_more);
    ui.set_books_page_label(books_page_label.into());
    let elapsed_ms = started.elapsed().as_millis();
    if elapsed_ms >= 8 {
        crate::log_info!(
            "[perf] explore_projection elapsed_ms={elapsed_ms} entries={} books={}",
            entry_meta.keys.len(),
            books_meta_len
        );
    }
}

fn entries_error_or_empty(state: &Rc<RefCell<AppState>>) -> String {
    state
        .borrow()
        .host
        .explore()
        .state()
        .error
        .clone()
        .unwrap_or_default()
}
