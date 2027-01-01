//! 书架按行虚拟化模型投影（XY-PLAN-035 P2、XY-SPEC-003 v2.3 §2.13.4 补充）。
//!
//! Binder 按窗口逻辑宽度、LayoutClass 与卡片/列表视图计算列数，再把平铺 `ShelfBookItem`
//! 切成 `ShelfBookRow` 行模型写入 `ShelfUi`；Slint 只用 ListView 渲染可见行。

use std::cell::RefCell;
use std::rc::Rc;

use crate::*;
use slint::Model;

/// 当前书架列数：窗口逻辑宽度 + LayoutClass + 卡片/列表视图，与 Slint 视觉参数一致。
pub(crate) fn current_shelf_columns(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> i32 {
    let (width, layout, show_covers) = {
        let borrowed = state.borrow();
        (
            crate::shell::logical_window_size(window).0,
            borrowed.layout_class.code(),
            borrowed.host.appearance().show_covers(),
        )
    };
    crate::bindings::row_grid::shelf_columns(width, layout, show_covers).max(1)
}

/// 把书架条目切成行模型并写入 `ShelfUi`；`columns` 变化时整表按新列数分行。
pub(crate) fn set_shelf_rows(window: &ReaderSliceWindow, items: Vec<ShelfBookItem>, columns: i32) {
    let columns = columns.max(1) as usize;
    let rows: Vec<ShelfBookRow> = items
        .chunks(columns)
        .enumerate()
        .map(|(row_index, chunk)| ShelfBookRow {
            row_index: row_index as i32,
            items: slint::ModelRc::new(slint::VecModel::from(chunk.to_vec())),
        })
        .collect();
    let count = items.len().min(i32::MAX as usize) as i32;
    let ui = window.global::<ShelfUi>();
    ui.set_shelf_book_columns(columns as i32);
    ui.set_shelf_book_count(count);
    ui.set_shelf_book_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
}

/// 选择状态变化只更新行内变化条目的 `selected`，不重建外层行模型；
/// 行模型不可下钻时返回 false，由调用方回退整表刷新。
pub(crate) fn update_shelf_selection_rows(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) -> bool {
    let (selected, shelf_ids) = {
        let borrowed = state.borrow();
        (
            borrowed.host.bookshelf().selected_book_ids().clone(),
            borrowed.shelf_ids.clone(),
        )
    };
    let ui = window.global::<ShelfUi>();
    let model = ui.get_shelf_book_rows();
    let Some(rows) = model
        .as_any()
        .downcast_ref::<slint::VecModel<ShelfBookRow>>()
    else {
        return false;
    };
    for row_index in 0..rows.row_count() {
        let Some(row) = rows.row_data(row_index) else {
            continue;
        };
        let Some(items) = row
            .items
            .as_any()
            .downcast_ref::<slint::VecModel<ShelfBookItem>>()
        else {
            return false;
        };
        for item_index in 0..items.row_count() {
            let Some(mut item) = items.row_data(item_index) else {
                continue;
            };
            let selected_now = shelf_ids
                .get(item.index.max(0) as usize)
                .map(|book_id| selected.contains(book_id))
                .unwrap_or(false);
            if item.selected != selected_now {
                item.selected = selected_now;
                items.set_row_data(item_index, item);
            }
        }
    }
    true
}
