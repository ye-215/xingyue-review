//! 发现页入口模型辅助（XY-PLAN-035 P0）：入口行签名与按可见下标构建行数据。

use std::hash::{Hash, Hasher};

use super::*;
use crate::bindings::explore_projection::{category_message, status_code};
use xy_reader_app::ExploreState;

fn entry_row_sig(
    entry: &xy_reader_app::ExploreEntry,
    snapshot: &ExploreState,
    selected_source: &str,
    selected_category: &str,
) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    entry.source_id.hash(&mut hasher);
    entry.name.hash(&mut hasher);
    entry.source_type.label().hash(&mut hasher);
    entry.source_url.hash(&mut hasher);
    entry.explore_url.hash(&mut hasher);
    entry.comment.hash(&mut hasher);
    entry.group_names.hash(&mut hasher);
    entry.is_pinned.hash(&mut hasher);
    entry.is_enabled.hash(&mut hasher);
    entry.is_explore_enabled.hash(&mut hasher);
    (selected_source == entry.source_id).hash(&mut hasher);
    snapshot
        .expanded_source_ids
        .contains(&entry.source_id)
        .hash(&mut hasher);
    let categories = snapshot.categories_by_source.get(&entry.source_id);
    if let Some(categories) = categories {
        for category in categories {
            category.source_id.hash(&mut hasher);
            category.category_key.hash(&mut hasher);
            category.title.hash(&mut hasher);
            category.order.hash(&mut hasher);
        }
    }
    let status = snapshot
        .categories_status_by_source
        .get(&entry.source_id)
        .copied()
        .unwrap_or(ExploreStatus::Idle);
    status_code(status).hash(&mut hasher);
    snapshot.error.hash(&mut hasher);
    snapshot.message.hash(&mut hasher);
    if selected_source == entry.source_id {
        selected_category.hash(&mut hasher);
    }
    hasher.finish()
}

fn entry_item(
    entry: &xy_reader_app::ExploreEntry,
    snapshot: &ExploreState,
    selected_source: &str,
    selected_category: &str,
) -> ExploreEntryItem {
    let categories = snapshot
        .categories_by_source
        .get(&entry.source_id)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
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
            !categories.is_empty(),
            snapshot.error.as_deref().unwrap_or_default(),
        )
        .into(),
        categories_status: status_code(categories_status).into(),
    }
}

pub(super) struct EntryMeta {
    pub(super) keys: Vec<String>,
    pub(super) sigs: Vec<u64>,
    pub(super) total: usize,
}

pub(super) fn collect_entry_meta(state: &Rc<RefCell<AppState>>) -> EntryMeta {
    let borrowed = state.borrow();
    let feature = borrowed.host.explore();
    let snapshot = feature.state();
    let selected_source = snapshot.selected_source_id.clone().unwrap_or_default();
    let selected_category = snapshot.selected_category_key.clone().unwrap_or_default();
    let refs = feature.visible_entry_refs();
    let mut keys = Vec::with_capacity(refs.len());
    let mut sigs = Vec::with_capacity(refs.len());
    for entry in refs {
        keys.push(entry.source_id.clone());
        sigs.push(entry_row_sig(
            entry,
            snapshot,
            &selected_source,
            &selected_category,
        ));
    }
    EntryMeta {
        keys,
        sigs,
        total: feature.visible_entry_total(),
    }
}

pub(super) fn build_entry_items_at(
    state: &Rc<RefCell<AppState>>,
    indices: &[usize],
) -> Vec<(usize, ExploreEntryItem)> {
    let borrowed = state.borrow();
    let feature = borrowed.host.explore();
    let snapshot = feature.state();
    let selected_source = snapshot.selected_source_id.as_deref().unwrap_or("");
    let selected_category = snapshot.selected_category_key.as_deref().unwrap_or("");
    let refs = feature.visible_entry_refs();
    indices
        .iter()
        .filter_map(|index| {
            refs.get(*index).map(|entry| {
                (
                    *index,
                    entry_item(entry, snapshot, selected_source, selected_category),
                )
            })
        })
        .collect()
}

