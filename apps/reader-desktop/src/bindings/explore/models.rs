use super::*;

pub(super) fn apply_models_to_ui(
    window: &ReaderSliceWindow,
    app_state: &Rc<RefCell<AppState>>,
    snapshot: &ExploreState,
    feature_state: &ExploreFeatureView,
) {
    let ui = window.global::<ExploreUi>();
    ui.set_layout_class(feature_state.layout_class);

    let groups: Vec<ExploreGroupItem> = feature_state
        .group_options
        .iter()
        .map(|name| ExploreGroupItem {
            name: name.clone().into(),
            is_selected: if name == "全部" {
                snapshot.group_filter.is_none()
            } else {
                snapshot.group_filter.as_deref() == Some(name.as_str())
            },
        })
        .collect();
    ui.set_groups(slint::ModelRc::new(slint::VecModel::from(groups)));

    let selected_source = snapshot.selected_source_id.as_deref().unwrap_or("");
    let selected_category = snapshot.selected_category_key.as_deref().unwrap_or("");
    let entries: Vec<ExploreEntryItem> = feature_state
        .visible_entries
        .iter()
        .map(|entry| {
            let categories = snapshot
                .categories_by_source
                .get(&entry.source_id)
                .cloned()
                .unwrap_or_default();
            let categories_status = snapshot
                .categories_status_by_source
                .get(&entry.source_id)
                .copied()
                .unwrap_or(ExploreStatus::Idle);
            let category_items: Vec<ExploreCategoryItem> = categories
                .iter()
                .map(|category| ExploreCategoryItem {
                    source_id: entry.source_id.clone().into(),
                    category_key: category.category_key.clone().into(),
                    title: category.title.clone().into(),
                    is_selected: selected_source == entry.source_id
                        && selected_category == category.category_key,
                })
                .collect();
            ExploreEntryItem {
                source_id: entry.source_id.clone().into(),
                name: entry.name.clone().into(),
                type_label: entry.source_type.label().into(),
                group_text: if entry.group_names.is_empty() {
                    "未分组".into()
                } else {
                    entry.group_names.join(" / ").into()
                },
                is_pinned: entry.is_pinned,
                is_expanded: snapshot.expanded_source_ids.contains(&entry.source_id),
                is_selected: selected_source == entry.source_id,
                categories: slint::ModelRc::new(slint::VecModel::from(category_items)),
                categories_message: category_message(
                    categories_status,
                    categories.len() > 0,
                    snapshot.error.as_deref().unwrap_or_default(),
                )
                .into(),
                categories_status: status_code(categories_status).into(),
            }
        })
        .collect();
    ui.set_entries(slint::ModelRc::new(slint::VecModel::from(entries)));
    ui.set_entries_status(status_code(snapshot.entries_status).into());
    ui.set_entries_error(snapshot.error.clone().unwrap_or_default().into());
    ui.set_entries_message(snapshot.message.clone().unwrap_or_default().into());
    ui.set_entries_stale(snapshot.stale);
    ui.set_entries_total(feature_state.entries_total.min(i32::MAX as usize) as i32);
    ui.set_selected_source_id(selected_source.into());

    let selected_entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.source_id == selected_source);
    let selected_name = selected_entry
        .map(|entry| entry.name.clone())
        .unwrap_or_default();
    ui.set_selected_source_name(selected_name.clone().into());

    let selected_categories = snapshot
        .categories_by_source
        .get(selected_source)
        .cloned()
        .unwrap_or_default();
    let selected_category_items: Vec<ExploreCategoryItem> = selected_categories
        .iter()
        .map(|category| ExploreCategoryItem {
            source_id: selected_source.to_string().into(),
            category_key: category.category_key.clone().into(),
            title: category.title.clone().into(),
            is_selected: selected_category == category.category_key,
        })
        .collect();
    ui.set_selected_categories(slint::ModelRc::new(slint::VecModel::from(
        selected_category_items,
    )));
    let selected_categories_status = if selected_source.is_empty() {
        ExploreStatus::Idle
    } else {
        snapshot
            .categories_status_by_source
            .get(selected_source)
            .copied()
            .unwrap_or(ExploreStatus::Idle)
    };
    ui.set_selected_categories_status(status_code(selected_categories_status).into());
    ui.set_selected_categories_message(
        if selected_source.is_empty() {
            String::new()
        } else {
            category_message(
                selected_categories_status,
                selected_categories.len() > 0,
                snapshot.error.as_deref().unwrap_or_default(),
            )
        }
        .into(),
    );
    let selected_category_title = selected_categories
        .iter()
        .find(|category| category.category_key == selected_category)
        .map(|category| category.title.clone())
        .unwrap_or_default();
    ui.set_selected_category_title(selected_category_title.clone().into());

    let books: Option<&ExploreBooksState> = feature_state.selected_books.as_ref();
    let book_items: Vec<ExploreBookItem> = books
        .map(|books_state| {
            super::super::explore_cover::book_items(&mut app_state.borrow_mut(), books_state)
        })
        .unwrap_or_default();
    ui.set_books(slint::ModelRc::new(slint::VecModel::from(book_items)));
    let books_status = snapshot.books_status;
    ui.set_books_status(status_code(books_status).into());
    ui.set_books_message(snapshot.error.clone().unwrap_or_default().into());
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
    ui.set_books_has_more(books.map(|state| state.has_more).unwrap_or(false));
    ui.set_books_loading_more(
        books_status == ExploreStatus::Loading
            && books.is_some_and(|state| !state.items.is_empty()),
    );
    ui.set_books_page_label(
        books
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
            .unwrap_or_default()
            .into(),
    );
}

pub(super) struct ExploreFeatureView {
    pub(super) layout_class: i32,
    pub(super) group_options: Vec<String>,
    pub(super) visible_entries: Vec<xy_reader_app::ExploreEntry>,
    pub(super) entries_total: usize,
    pub(super) selected_books: Option<ExploreBooksState>,
}
