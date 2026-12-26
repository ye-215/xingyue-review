//! 根壳页面模型分组的 Rust 投影层（VS-17 R2-02）。

use slint::ComponentHandle;

#[allow(dead_code)]
pub trait WindowUiExt {
    fn set_books(&self, value: slint::ModelRc<crate::ShelfBookItem>);
    fn get_books(&self) -> slint::ModelRc<crate::ShelfBookItem>;
    fn set_shelf_error(&self, value: slint::SharedString);
    fn get_shelf_error(&self) -> slint::SharedString;
    fn set_shelf_focus_tick(&self, value: i32);
    fn get_shelf_focus_tick(&self) -> i32;
    fn set_groups(&self, value: slint::ModelRc<crate::GroupItem>);
    fn get_groups(&self) -> slint::ModelRc<crate::GroupItem>;
    fn set_active_group_label(&self, value: slint::SharedString);
    fn get_active_group_label(&self) -> slint::SharedString;
    fn set_shelf_message(&self, value: slint::SharedString);
    fn get_shelf_message(&self) -> slint::SharedString;
    fn set_shelf_confirm_delete_index(&self, value: i32);
    fn get_shelf_confirm_delete_index(&self) -> i32;
    fn set_shelf_query(&self, value: slint::SharedString);
    fn get_shelf_query(&self) -> slint::SharedString;
    fn set_shelf_group_chips(&self, value: slint::ModelRc<crate::ShelfGroupChipItem>);
    fn get_shelf_group_chips(&self) -> slint::ModelRc<crate::ShelfGroupChipItem>;
    fn set_shelf_selection_mode(&self, value: bool);
    fn get_shelf_selection_mode(&self) -> bool;
    fn set_shelf_selected_count(&self, value: i32);
    fn get_shelf_selected_count(&self) -> i32;
    fn set_shelf_can_drag(&self, value: bool);
    fn get_shelf_can_drag(&self) -> bool;
    fn set_shelf_active_code(&self, value: slint::SharedString);
    fn get_shelf_active_code(&self) -> slint::SharedString;
    fn set_shelf_move_options(&self, value: slint::ModelRc<crate::ShelfMoveOptionItem>);
    fn get_shelf_move_options(&self) -> slint::ModelRc<crate::ShelfMoveOptionItem>;
    fn set_shelf_move_menu_open(&self, value: bool);
    fn get_shelf_move_menu_open(&self) -> bool;
    fn set_shelf_info_visible(&self, value: bool);
    fn get_shelf_info_visible(&self) -> bool;
    fn set_shelf_info_title(&self, value: slint::SharedString);
    fn get_shelf_info_title(&self) -> slint::SharedString;
    fn set_shelf_info_author(&self, value: slint::SharedString);
    fn get_shelf_info_author(&self) -> slint::SharedString;
    fn set_shelf_info_source(&self, value: slint::SharedString);
    fn get_shelf_info_source(&self) -> slint::SharedString;
    fn set_shelf_info_chapters(&self, value: slint::SharedString);
    fn get_shelf_info_chapters(&self) -> slint::SharedString;
    fn set_shelf_info_progress(&self, value: slint::SharedString);
    fn get_shelf_info_progress(&self) -> slint::SharedString;
    fn set_shelf_info_added(&self, value: slint::SharedString);
    fn get_shelf_info_added(&self) -> slint::SharedString;
    fn set_shelf_switch_open(&self, value: bool);
    fn get_shelf_switch_open(&self) -> bool;
    fn set_shelf_switch_candidates(&self, value: slint::ModelRc<crate::ShelfSwitchCandidateItem>);
    fn get_shelf_switch_candidates(&self) -> slint::ModelRc<crate::ShelfSwitchCandidateItem>;
    fn set_shelf_switch_message(&self, value: slint::SharedString);
    fn get_shelf_switch_message(&self) -> slint::SharedString;
    fn set_shelf_switch_error(&self, value: slint::SharedString);
    fn get_shelf_switch_error(&self) -> slint::SharedString;
    fn set_book_group_items(&self, value: slint::ModelRc<crate::ManageGroupItem>);
    fn get_book_group_items(&self) -> slint::ModelRc<crate::ManageGroupItem>;
    fn set_book_groups_message(&self, value: slint::SharedString);
    fn get_book_groups_message(&self) -> slint::SharedString;
    fn set_book_groups_error(&self, value: slint::SharedString);
    fn get_book_groups_error(&self) -> slint::SharedString;
    fn set_book_groups_new_name(&self, value: slint::SharedString);
    fn get_book_groups_new_name(&self) -> slint::SharedString;
    fn set_book_groups_renaming_id(&self, value: slint::SharedString);
    fn get_book_groups_renaming_id(&self) -> slint::SharedString;
    fn set_book_groups_rename_name(&self, value: slint::SharedString);
    fn get_book_groups_rename_name(&self) -> slint::SharedString;
    fn on_open_book<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_book(&self, arg0: i32);
    fn on_open_shelf_detail<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_shelf_detail(&self, arg0: i32);
    fn on_pin_book<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_pin_book(&self, arg0: i32);
    fn on_delete_shelf_book<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_delete_shelf_book(&self, arg0: i32);
    fn on_back_to_shelf<F: Fn() + 'static>(&self, callback: F);
    fn invoke_back_to_shelf(&self);
    fn on_filter_shelf<F: Fn() + 'static>(&self, callback: F);
    fn invoke_filter_shelf(&self);
    fn on_filter_group<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_filter_group(&self, arg0: i32);
    fn on_filter_group_code<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_filter_group_code(&self, arg0: slint::SharedString);
    fn on_enter_shelf_selection<F: Fn() + 'static>(&self, callback: F);
    fn invoke_enter_shelf_selection(&self);
    fn on_exit_shelf_selection<F: Fn() + 'static>(&self, callback: F);
    fn invoke_exit_shelf_selection(&self);
    fn on_toggle_shelf_select<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_toggle_shelf_select(&self, arg0: i32);
    fn on_shelf_select_all<F: Fn() + 'static>(&self, callback: F);
    fn invoke_shelf_select_all(&self);
    fn on_shelf_clear_selection<F: Fn() + 'static>(&self, callback: F);
    fn invoke_shelf_clear_selection(&self);
    fn on_open_shelf_move_menu<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_shelf_move_menu(&self);
    fn on_close_shelf_move_menu<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_shelf_move_menu(&self);
    fn on_shelf_move_selected<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_shelf_move_selected(&self, arg0: slint::SharedString);
    fn on_shelf_delete_selected<F: Fn() + 'static>(&self, callback: F);
    fn invoke_shelf_delete_selected(&self);
    fn on_open_book_groups<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_book_groups(&self);
    fn on_back_to_book_groups<F: Fn() + 'static>(&self, callback: F);
    fn invoke_back_to_book_groups(&self);
    fn on_create_book_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_create_book_group(&self, arg0: slint::SharedString);
    fn on_start_rename_book_group<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    );
    fn invoke_start_rename_book_group(&self, arg0: slint::SharedString, arg1: slint::SharedString);
    fn on_save_rename_book_group<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    );
    fn invoke_save_rename_book_group(&self, arg0: slint::SharedString, arg1: slint::SharedString);
    fn on_cancel_rename_book_group<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cancel_rename_book_group(&self);
    fn on_move_book_group<F: Fn(slint::SharedString, i32) + 'static>(&self, callback: F);
    fn invoke_move_book_group(&self, arg0: slint::SharedString, arg1: i32);
    fn on_delete_book_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_delete_book_group(&self, arg0: slint::SharedString);
    fn on_open_book_group_from_manage<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_open_book_group_from_manage(&self, arg0: slint::SharedString);
    fn on_shelf_drag_reorder<F: Fn(i32, i32) + 'static>(&self, callback: F);
    fn invoke_shelf_drag_reorder(&self, arg0: i32, arg1: i32);
    fn on_open_shelf_info<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_shelf_info(&self, arg0: i32);
    fn on_close_shelf_info<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_shelf_info(&self);
    fn on_open_shelf_switch<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_shelf_switch(&self);
    fn on_close_shelf_switch<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_shelf_switch(&self);
    fn on_select_shelf_switch<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_shelf_switch(&self, arg0: i32);
    fn on_shelf_drag_transfer<F: Fn() -> slint::DataTransfer + 'static>(&self, callback: F);
    fn invoke_shelf_drag_transfer(&self) -> slint::DataTransfer;
    fn set_sources(&self, value: slint::ModelRc<crate::SourceItem>);
    fn get_sources(&self) -> slint::ModelRc<crate::SourceItem>;
    fn set_search_results(&self, value: slint::ModelRc<crate::SearchResultItem>);
    fn get_search_results(&self) -> slint::ModelRc<crate::SearchResultItem>;
    fn set_import_message(&self, value: slint::SharedString);
    fn get_import_message(&self) -> slint::SharedString;
    fn set_import_error(&self, value: slint::SharedString);
    fn get_import_error(&self) -> slint::SharedString;
    fn set_import_txt_path(&self, value: slint::SharedString);
    fn get_import_txt_path(&self) -> slint::SharedString;
    fn set_import_book_url(&self, value: slint::SharedString);
    fn get_import_book_url(&self) -> slint::SharedString;
    fn set_search_query(&self, value: slint::SharedString);
    fn get_search_query(&self) -> slint::SharedString;
    fn set_search_message(&self, value: slint::SharedString);
    fn get_search_message(&self) -> slint::SharedString;
    fn set_detail_back_label(&self, value: slint::SharedString);
    fn get_detail_back_label(&self) -> slint::SharedString;
    fn set_detail_title(&self, value: slint::SharedString);
    fn get_detail_title(&self) -> slint::SharedString;
    fn set_detail_subtitle(&self, value: slint::SharedString);
    fn get_detail_subtitle(&self) -> slint::SharedString;
    fn set_detail_intro(&self, value: slint::SharedString);
    fn get_detail_intro(&self) -> slint::SharedString;
    fn set_detail_chapters(&self, value: slint::SharedString);
    fn get_detail_chapters(&self) -> slint::SharedString;
    fn set_detail_message(&self, value: slint::SharedString);
    fn get_detail_message(&self) -> slint::SharedString;
    fn set_detail_failed(&self, value: bool);
    fn get_detail_failed(&self) -> bool;
    fn set_detail_error_text(&self, value: slint::SharedString);
    fn get_detail_error_text(&self) -> slint::SharedString;
    fn set_detail_added(&self, value: bool);
    fn get_detail_added(&self) -> bool;
    fn set_detail_group(&self, value: slint::SharedString);
    fn get_detail_group(&self) -> slint::SharedString;
    fn set_import_json(&self, value: slint::SharedString);
    fn get_import_json(&self) -> slint::SharedString;
    fn set_source_summary(&self, value: slint::SharedString);
    fn get_source_summary(&self) -> slint::SharedString;
    fn set_source_error(&self, value: slint::SharedString);
    fn get_source_error(&self) -> slint::SharedString;
    fn set_source_query(&self, value: slint::SharedString);
    fn get_source_query(&self) -> slint::SharedString;
    fn set_source_filter(&self, value: i32);
    fn get_source_filter(&self) -> i32;
    fn set_source_all_count(&self, value: i32);
    fn get_source_all_count(&self) -> i32;
    fn set_source_enabled_count(&self, value: i32);
    fn get_source_enabled_count(&self) -> i32;
    fn set_source_disabled_count(&self, value: i32);
    fn get_source_disabled_count(&self) -> i32;
    fn set_source_selected(&self, value: crate::SourceItem);
    fn get_source_selected(&self) -> crate::SourceItem;
    fn set_source_message(&self, value: slint::SharedString);
    fn get_source_message(&self) -> slint::SharedString;
    fn set_source_import_open(&self, value: bool);
    fn get_source_import_open(&self) -> bool;
    fn set_search_focus_tick(&self, value: i32);
    fn get_search_focus_tick(&self) -> i32;
    fn set_show_source_editor(&self, value: bool);
    fn get_show_source_editor(&self) -> bool;
    fn set_editing_index(&self, value: i32);
    fn get_editing_index(&self) -> i32;
    fn set_edit_name(&self, value: slint::SharedString);
    fn get_edit_name(&self) -> slint::SharedString;
    fn set_edit_url(&self, value: slint::SharedString);
    fn get_edit_url(&self) -> slint::SharedString;
    fn set_edit_comment(&self, value: slint::SharedString);
    fn get_edit_comment(&self) -> slint::SharedString;
    fn set_edit_groups(&self, value: slint::SharedString);
    fn get_edit_groups(&self) -> slint::SharedString;
    fn set_edit_enabled(&self, value: bool);
    fn get_edit_enabled(&self) -> bool;
    fn set_edit_explore(&self, value: bool);
    fn get_edit_explore(&self) -> bool;
    fn on_read_detail_book<F: Fn() + 'static>(&self, callback: F);
    fn invoke_read_detail_book(&self);
    fn on_open_sources<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_sources(&self);
    fn on_close_sources<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_sources(&self);
    fn on_open_import<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_import(&self);
    fn on_close_import<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_import(&self);
    fn on_import_local_txt<F: Fn() + 'static>(&self, callback: F);
    fn invoke_import_local_txt(&self);
    fn on_add_book_url<F: Fn() + 'static>(&self, callback: F);
    fn invoke_add_book_url(&self);
    fn on_open_search<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_search(&self);
    fn on_close_search<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_search(&self);
    fn on_run_search<F: Fn() + 'static>(&self, callback: F);
    fn invoke_run_search(&self);
    fn on_select_search_result<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_search_result(&self, arg0: i32);
    fn on_close_detail<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_detail(&self);
    fn on_retry_detail<F: Fn() + 'static>(&self, callback: F);
    fn invoke_retry_detail(&self);
    fn on_add_to_shelf<F: Fn() + 'static>(&self, callback: F);
    fn invoke_add_to_shelf(&self);
    fn on_update_catalog<F: Fn() + 'static>(&self, callback: F);
    fn invoke_update_catalog(&self);
    fn on_import_sources<F: Fn() + 'static>(&self, callback: F);
    fn invoke_import_sources(&self);
    fn on_select_source<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_source(&self, arg0: i32);
    fn on_toggle_edit_enabled<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_edit_enabled(&self);
    fn on_toggle_edit_explore<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_edit_explore(&self);
    fn on_save_source<F: Fn() + 'static>(&self, callback: F);
    fn invoke_save_source(&self);
    fn on_cancel_source_edit<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cancel_source_edit(&self);
    fn on_set_source_query<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_set_source_query(&self, arg0: slint::SharedString);
    fn on_set_source_filter<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_set_source_filter(&self, arg0: i32);
    fn on_toggle_source_enabled<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_toggle_source_enabled(&self, arg0: i32);
    fn on_open_source_import<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_source_import(&self);
    fn on_close_source_import<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_source_import(&self);
    fn on_recheck_source<F: Fn() + 'static>(&self, callback: F);
    fn invoke_recheck_source(&self);
    fn on_reset_source_form<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reset_source_form(&self);
    fn on_source_more_hint<F: Fn() + 'static>(&self, callback: F);
    fn invoke_source_more_hint(&self);
    fn on_dismiss_source_message<F: Fn() + 'static>(&self, callback: F);
    fn invoke_dismiss_source_message(&self);
    fn set_reader_chrome_visible(&self, value: bool);
    fn get_reader_chrome_visible(&self) -> bool;
    fn set_reader_toc_open(&self, value: bool);
    fn get_reader_toc_open(&self) -> bool;
    fn set_reader_more_open(&self, value: bool);
    fn get_reader_more_open(&self) -> bool;
    fn set_reader_settings_open(&self, value: bool);
    fn get_reader_settings_open(&self) -> bool;
    fn set_reader_settings_page(&self, value: i32);
    fn get_reader_settings_page(&self) -> i32;
    fn set_reader_font_open(&self, value: bool);
    fn get_reader_font_open(&self) -> bool;
    fn set_reader_cache_open(&self, value: bool);
    fn get_reader_cache_open(&self) -> bool;
    fn set_reader_cache_subtitle(&self, value: slint::SharedString);
    fn set_reader_cache_pill(&self, value: slint::SharedString);
    fn set_reader_cache_current_title(&self, value: slint::SharedString);
    fn set_reader_cache_current_state(&self, value: slint::SharedString);
    fn set_reader_cache_current_cached(&self, value: bool);
    fn set_reader_cache_total_line(&self, value: slint::SharedString);
    fn set_reader_cache_error(&self, value: slint::SharedString);
    fn set_reader_cache_can_clear(&self, value: bool);
    fn set_reader_search_open(&self, value: bool);
    fn set_reader_search_query(&self, value: slint::SharedString);
    fn set_reader_search_results(&self, value: slint::ModelRc<crate::ReaderSearchItem>);
    fn set_reader_search_count_text(&self, value: slint::SharedString);
    fn set_reader_log_open(&self, value: bool);
    fn set_reader_log_items(&self, value: slint::ModelRc<crate::ReaderLogItem>);
    fn set_reader_log_meta_text(&self, value: slint::SharedString);
    fn set_reader_switch_menu_open(&self, value: bool);
    fn get_reader_switch_menu_open(&self) -> bool;
    fn set_reader_overlay_open(&self, value: bool);
    fn get_reader_overlay_open(&self) -> bool;
    fn set_reader_source_name(&self, value: slint::SharedString);
    fn get_reader_source_name(&self) -> slint::SharedString;
    fn set_reader_chapter_url(&self, value: slint::SharedString);
    fn get_reader_chapter_url(&self) -> slint::SharedString;
    fn set_reader_page(&self, value: i32);
    fn get_reader_page(&self) -> i32;
    fn set_reader_page_count(&self, value: i32);
    fn get_reader_page_count(&self) -> i32;
    fn set_reader_progress_text(&self, value: slint::SharedString);
    fn get_reader_progress_text(&self) -> slint::SharedString;
    fn set_reader_progress_ratio(&self, value: f32);
    fn get_reader_progress_ratio(&self) -> f32;
    fn set_reader_scroll_ratio(&self, value: f32);
    fn get_reader_scroll_ratio(&self) -> f32;
    fn set_reader_scroll_thumb_ratio(&self, value: f32);
    fn get_reader_scroll_thumb_ratio(&self) -> f32;
    fn set_reader_scrollable(&self, value: bool);
    fn get_reader_scrollable(&self) -> bool;
    fn set_reader_chapters(&self, value: slint::ModelRc<crate::ReaderChapterItem>);
    fn get_reader_chapters(&self) -> slint::ModelRc<crate::ReaderChapterItem>;
    fn set_reader_bookmarks(&self, value: slint::ModelRc<crate::ReaderBookmarkItem>);
    fn get_reader_bookmarks(&self) -> slint::ModelRc<crate::ReaderBookmarkItem>;
    fn set_reader_chapter_count(&self, value: i32);
    fn get_reader_chapter_count(&self) -> i32;
    fn set_reader_chapter_summary(&self, value: slint::SharedString);
    fn get_reader_chapter_summary(&self) -> slint::SharedString;
    fn set_reader_bookmark_count(&self, value: i32);
    fn get_reader_bookmark_count(&self) -> i32;
    fn set_reader_bookmark_summary(&self, value: slint::SharedString);
    fn get_reader_bookmark_summary(&self) -> slint::SharedString;
    fn set_reader_bookmark_tab_label(&self, value: slint::SharedString);
    fn get_reader_bookmark_tab_label(&self) -> slint::SharedString;
    fn set_reader_toast(&self, value: slint::SharedString);
    fn get_reader_toast(&self) -> slint::SharedString;
    fn set_book_switch_open(&self, value: bool);
    fn get_book_switch_open(&self) -> bool;
    fn set_switch_query(&self, value: slint::SharedString);
    fn get_switch_query(&self) -> slint::SharedString;
    fn set_switch_candidates(&self, value: slint::ModelRc<crate::SwitchCandidateItem>);
    fn get_switch_candidates(&self) -> slint::ModelRc<crate::SwitchCandidateItem>;
    fn set_switch_book_title(&self, value: slint::SharedString);
    fn get_switch_book_title(&self) -> slint::SharedString;
    fn set_switch_message(&self, value: slint::SharedString);
    fn get_switch_message(&self) -> slint::SharedString;
    fn set_switch_error(&self, value: slint::SharedString);
    fn get_switch_error(&self) -> slint::SharedString;
    fn set_switch_menu_options(&self, value: i32);
    fn get_switch_menu_options(&self) -> i32;
    fn set_switch_options_open(&self, value: bool);
    fn get_switch_options_open(&self) -> bool;
    fn set_switch_options(&self, value: i32);
    fn get_switch_options(&self) -> i32;
    fn set_switch_groups_open(&self, value: bool);
    fn get_switch_groups_open(&self) -> bool;
    fn set_switch_group_items(&self, value: slint::ModelRc<crate::SourceGroupFilterItem>);
    fn get_switch_group_items(&self) -> slint::ModelRc<crate::SourceGroupFilterItem>;
    fn set_switch_source_items(&self, value: slint::ModelRc<crate::SourceFilterSourceItem>);
    fn get_switch_source_items(&self) -> slint::ModelRc<crate::SourceFilterSourceItem>;
    fn set_switch_group_all(&self, value: bool);
    fn get_switch_group_all(&self) -> bool;
    fn set_switch_group_total(&self, value: i32);
    fn get_switch_group_total(&self) -> i32;
    fn set_switch_group_tab(&self, value: i32);
    fn get_switch_group_tab(&self) -> i32;
    fn set_switch_group_query(&self, value: slint::SharedString);
    fn get_switch_group_query(&self) -> slint::SharedString;
    fn set_switch_group_active(&self, value: bool);
    fn get_switch_group_active(&self) -> bool;
    fn set_switch_verify_running(&self, value: bool);
    fn get_switch_verify_running(&self) -> bool;
    fn set_switch_verify_done(&self, value: i32);
    fn get_switch_verify_done(&self) -> i32;
    fn set_switch_verify_total(&self, value: i32);
    fn get_switch_verify_total(&self) -> i32;
    fn set_switch_verify_ok(&self, value: i32);
    fn get_switch_verify_ok(&self) -> i32;
    fn set_show_settings(&self, value: bool);
    fn get_show_settings(&self) -> bool;
    fn set_book_title(&self, value: slint::SharedString);
    fn get_book_title(&self) -> slint::SharedString;
    fn set_chapter_title(&self, value: slint::SharedString);
    fn get_chapter_title(&self) -> slint::SharedString;
    fn set_page_text(&self, value: slint::SharedString);
    fn get_page_text(&self) -> slint::SharedString;
    fn set_status_text(&self, value: slint::SharedString);
    fn get_status_text(&self) -> slint::SharedString;
    fn set_error_text(&self, value: slint::SharedString);
    fn get_error_text(&self) -> slint::SharedString;
    fn set_can_prev_page(&self, value: bool);
    fn get_can_prev_page(&self) -> bool;
    fn set_can_next_page(&self, value: bool);
    fn get_can_next_page(&self) -> bool;
    fn set_can_prev_chapter(&self, value: bool);
    fn get_can_prev_chapter(&self) -> bool;
    fn set_can_next_chapter(&self, value: bool);
    fn get_can_next_chapter(&self) -> bool;
    fn set_page_font_size(&self, value: f32);
    fn get_page_font_size(&self) -> f32;
    fn set_font_size_text(&self, value: slint::SharedString);
    fn get_font_size_text(&self) -> slint::SharedString;
    fn set_line_height_text(&self, value: slint::SharedString);
    fn get_line_height_text(&self) -> slint::SharedString;
    fn set_paragraph_spacing_text(&self, value: slint::SharedString);
    fn get_paragraph_spacing_text(&self) -> slint::SharedString;
    fn set_indent_text(&self, value: slint::SharedString);
    fn get_indent_text(&self) -> slint::SharedString;
    fn set_theme_index(&self, value: i32);
    fn get_theme_index(&self) -> i32;
    fn set_turn_mode_index(&self, value: i32);
    fn get_turn_mode_index(&self) -> i32;
    fn on_reader_back<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_back(&self);
    fn on_reader_dismiss_overlay<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_dismiss_overlay(&self);
    fn on_toggle_reader_chrome<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_reader_chrome(&self);
    fn on_toggle_reader_more<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_reader_more(&self);
    fn on_open_reader_settings<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_reader_settings(&self);
    fn on_set_reader_settings_page<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_set_reader_settings_page(&self, page: i32);
    fn on_open_reader_font<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_reader_font(&self);
    fn on_close_reader_font<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_reader_font(&self);
    fn on_open_reader_cache<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_reader_cache(&self);
    fn on_open_reader_search<F: Fn() + 'static>(&self, callback: F);
    fn on_reader_search_requested<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn on_reader_search_jump<F: Fn(i32) + 'static>(&self, callback: F);
    fn on_open_reader_log<F: Fn() + 'static>(&self, callback: F);
    fn on_clear_reader_log<F: Fn() + 'static>(&self, callback: F);
    fn on_toggle_switch_menu<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_switch_menu(&self);
    fn on_prev_page<F: Fn() + 'static>(&self, callback: F);
    fn invoke_prev_page(&self);
    fn on_next_page<F: Fn() + 'static>(&self, callback: F);
    fn invoke_next_page(&self);
    fn on_scroll_reader_by<F: Fn(f32) + 'static>(&self, callback: F);
    fn invoke_scroll_reader_by(&self, arg0: f32);
    fn on_scroll_reader_to<F: Fn(f32) + 'static>(&self, callback: F);
    fn invoke_scroll_reader_to(&self, arg0: f32);
    fn on_scroll_reader_line<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_scroll_reader_line(&self, arg0: i32);
    fn on_scroll_reader_end<F: Fn() + 'static>(&self, callback: F);
    fn invoke_scroll_reader_end(&self);
    fn on_prev_chapter<F: Fn() + 'static>(&self, callback: F);
    fn invoke_prev_chapter(&self);
    fn on_next_chapter<F: Fn() + 'static>(&self, callback: F);
    fn invoke_next_chapter(&self);
    fn on_save_now<F: Fn() + 'static>(&self, callback: F);
    fn invoke_save_now(&self);
    fn on_decrease_font_size<F: Fn() + 'static>(&self, callback: F);
    fn invoke_decrease_font_size(&self);
    fn on_increase_font_size<F: Fn() + 'static>(&self, callback: F);
    fn invoke_increase_font_size(&self);
    fn on_cycle_line_height<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cycle_line_height(&self);
    fn on_cycle_paragraph_spacing<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cycle_paragraph_spacing(&self);
    fn on_toggle_first_line_indent<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_first_line_indent(&self);
    fn on_set_reading_theme<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_set_reading_theme(&self, arg0: i32);
    fn on_set_page_turn_mode<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_set_page_turn_mode(&self, arg0: i32);
    fn on_reset_settings<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reset_settings(&self);
    fn on_open_book_switch<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_book_switch(&self);
    fn on_close_book_switch<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_book_switch(&self);
    fn on_select_switch_candidate<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_switch_candidate(&self, arg0: i32);
    fn on_open_reader_toc<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_reader_toc(&self);
    fn on_toggle_chapters_order<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_chapters_order(&self);
    fn on_open_reader_chapter<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_reader_chapter(&self, arg0: i32);
    fn on_open_reader_bookmark<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_reader_bookmark(&self, arg0: i32);
    fn on_remove_reader_bookmark<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_remove_reader_bookmark(&self, arg0: i32);
    fn on_refresh_current_chapter<F: Fn() + 'static>(&self, callback: F);
    fn invoke_refresh_current_chapter(&self);
    fn on_reader_notice<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_reader_notice(&self, arg0: slint::SharedString);
    fn on_dismiss_reader_toast<F: Fn() + 'static>(&self, callback: F);
    fn invoke_dismiss_reader_toast(&self);
    fn on_filter_switch_candidates<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn on_toggle_switch_menu_option<F: Fn(i32) + 'static>(&self, callback: F);
    fn on_open_switch_options<F: Fn() + 'static>(&self, callback: F);
    fn on_close_switch_options<F: Fn() + 'static>(&self, callback: F);
    fn on_confirm_switch_options<F: Fn(i32) + 'static>(&self, callback: F);
    fn on_open_switch_groups<F: Fn() + 'static>(&self, callback: F);
    fn on_close_switch_groups<F: Fn() + 'static>(&self, callback: F);
    fn on_confirm_switch_groups<F: Fn() + 'static>(&self, callback: F);
    fn on_select_all_switch_groups<F: Fn() + 'static>(&self, callback: F);
    fn on_toggle_switch_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn on_toggle_switch_source<F: Fn(i32) + 'static>(&self, callback: F);
    fn on_set_switch_group_tab<F: Fn(i32) + 'static>(&self, callback: F);
    fn on_filter_switch_groups<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn on_toggle_switch_verify<F: Fn() + 'static>(&self, callback: F);
    fn on_switch_verify_tick<F: Fn() + 'static>(&self, callback: F);
    fn invoke_filter_switch_candidates(&self, arg0: slint::SharedString);
    fn set_subscription_sources(&self, value: slint::ModelRc<crate::SubscriptionSourceItem>);
    fn get_subscription_sources(&self) -> slint::ModelRc<crate::SubscriptionSourceItem>;
    fn set_sub_message(&self, value: slint::SharedString);
    fn get_sub_message(&self) -> slint::SharedString;
    fn set_sub_active_source(&self, value: slint::SharedString);
    fn get_sub_active_source(&self) -> slint::SharedString;
    fn set_sub_reader_title(&self, value: slint::SharedString);
    fn get_sub_reader_title(&self) -> slint::SharedString;
    fn set_sub_reader_subtitle(&self, value: slint::SharedString);
    fn get_sub_reader_subtitle(&self) -> slint::SharedString;
    fn set_sub_reader_text(&self, value: slint::SharedString);
    fn get_sub_reader_text(&self) -> slint::SharedString;
    fn set_sub_reader_status(&self, value: slint::SharedString);
    fn get_sub_reader_status(&self) -> slint::SharedString;
    fn set_sub_reader_is_media(&self, value: bool);
    fn get_sub_reader_is_media(&self) -> bool;
    fn set_sub_reader_step(&self, value: i32);
    fn get_sub_reader_step(&self) -> i32;
    fn set_sub_url(&self, value: slint::SharedString);
    fn get_sub_url(&self) -> slint::SharedString;
    fn set_sub_name(&self, value: slint::SharedString);
    fn get_sub_name(&self) -> slint::SharedString;
    fn set_sub_group(&self, value: slint::SharedString);
    fn get_sub_group(&self) -> slint::SharedString;
    fn set_sub_kind_label(&self, value: slint::SharedString);
    fn get_sub_kind_label(&self) -> slint::SharedString;
    fn set_sub_kind_index(&self, value: i32);
    fn get_sub_kind_index(&self) -> i32;
    fn on_open_subscriptions<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_subscriptions(&self);
    fn on_close_subscriptions<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_subscriptions(&self);
    fn on_cycle_sub_kind<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cycle_sub_kind(&self);
    fn on_add_subscription<F: Fn() + 'static>(&self, callback: F);
    fn invoke_add_subscription(&self);
    fn on_select_subscription_source<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_subscription_source(&self, arg0: i32);
    fn on_refresh_subscription_source<F: Fn() + 'static>(&self, callback: F);
    fn invoke_refresh_subscription_source(&self);
    fn on_back_to_subscriptions<F: Fn() + 'static>(&self, callback: F);
    fn invoke_back_to_subscriptions(&self);
    fn on_open_subscription_article<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_subscription_article(&self, arg0: i32);
    fn on_close_subscription_reader<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_subscription_reader(&self);
    fn on_sub_reader_prev<F: Fn() + 'static>(&self, callback: F);
    fn invoke_sub_reader_prev(&self);
    fn on_sub_reader_next<F: Fn() + 'static>(&self, callback: F);
    fn invoke_sub_reader_next(&self);
    fn on_sub_reader_save<F: Fn() + 'static>(&self, callback: F);
    fn invoke_sub_reader_save(&self);
    fn on_sub_reader_mark_read<F: Fn() + 'static>(&self, callback: F);
    fn invoke_sub_reader_mark_read(&self);
    fn set_home_stats(&self, value: slint::SharedString);
    fn get_home_stats(&self) -> slint::SharedString;
    fn set_home_error(&self, value: slint::SharedString);
    fn get_home_error(&self) -> slint::SharedString;
    fn set_home_recommendations(&self, value: slint::ModelRc<crate::HomeRecommendItem>);
    fn get_home_recommendations(&self) -> slint::ModelRc<crate::HomeRecommendItem>;
    fn set_home_source_label(&self, value: slint::SharedString);
    fn get_home_source_label(&self) -> slint::SharedString;
    fn set_home_recent(&self, value: slint::ModelRc<crate::HomeRecentItem>);
    fn get_home_recent(&self) -> slint::ModelRc<crate::HomeRecentItem>;
    fn set_home_records(&self, value: slint::ModelRc<crate::HomeRecordItem>);
    fn get_home_records(&self) -> slint::ModelRc<crate::HomeRecordItem>;
    fn on_open_home<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_home(&self);
    fn on_close_home<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_home(&self);
    fn on_open_home_book<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_home_book(&self, arg0: i32);
    fn on_open_home_book_detail<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_home_book_detail(&self, arg0: i32);
    fn on_open_home_detail<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_home_detail(&self, arg0: i32);
    fn on_refresh_home<F: Fn() + 'static>(&self, callback: F);
    fn invoke_refresh_home(&self);
    fn on_cycle_home_source<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cycle_home_source(&self);
    fn set_home_stale(&self, value: bool);
    fn get_home_stale(&self) -> bool;
    fn set_home_today(&self, value: slint::SharedString);
    fn get_home_today(&self) -> slint::SharedString;
    fn set_home_goal_summary(&self, value: slint::SharedString);
    fn get_home_goal_summary(&self) -> slint::SharedString;
    fn set_home_goal_progress(&self, value: slint::SharedString);
    fn get_home_goal_progress(&self) -> slint::SharedString;
    fn set_home_goal_editing(&self, value: bool);
    fn get_home_goal_editing(&self) -> bool;
    fn set_home_goal_input_minutes(&self, value: slint::SharedString);
    fn get_home_goal_input_minutes(&self) -> slint::SharedString;
    fn set_home_goal_input_words(&self, value: slint::SharedString);
    fn get_home_goal_input_words(&self) -> slint::SharedString;
    fn on_open_home_goal_editor<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_home_goal_editor(&self);
    fn on_cancel_home_goal_editor<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cancel_home_goal_editor(&self);
    fn on_save_home_goal<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    );
    fn invoke_save_home_goal(&self, arg0: slint::SharedString, arg1: slint::SharedString);
    fn on_clear_home_goal<F: Fn() + 'static>(&self, callback: F);
    fn invoke_clear_home_goal(&self);
    fn set_bookmark_items(&self, value: slint::ModelRc<crate::BookmarkItem>);
    fn get_bookmark_items(&self) -> slint::ModelRc<crate::BookmarkItem>;
    fn set_bookmark_message(&self, value: slint::SharedString);
    fn get_bookmark_message(&self) -> slint::SharedString;
    fn set_bookmark_error(&self, value: slint::SharedString);
    fn get_bookmark_error(&self) -> slint::SharedString;
    fn set_bookmarked_current(&self, value: bool);
    fn get_bookmarked_current(&self) -> bool;
    fn on_open_bookmarks<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_bookmarks(&self);
    fn on_close_bookmarks<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_bookmarks(&self);
    fn on_open_bookmark<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_bookmark(&self, arg0: i32);
    fn on_remove_bookmark<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_remove_bookmark(&self, arg0: i32);
    fn on_toggle_bookmark<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_bookmark(&self);
    fn set_rule_items(&self, value: slint::ModelRc<crate::RuleItem>);
    fn get_rule_items(&self) -> slint::ModelRc<crate::RuleItem>;
    fn set_rule_kind(&self, value: i32);
    fn get_rule_kind(&self) -> i32;
    fn set_rule_message(&self, value: slint::SharedString);
    fn get_rule_message(&self) -> slint::SharedString;
    fn set_rule_error(&self, value: slint::SharedString);
    fn get_rule_error(&self) -> slint::SharedString;
    fn set_show_rule_editor(&self, value: bool);
    fn get_show_rule_editor(&self) -> bool;
    fn set_editing_rule_index(&self, value: i32);
    fn get_editing_rule_index(&self) -> i32;
    fn set_rule_name(&self, value: slint::SharedString);
    fn get_rule_name(&self) -> slint::SharedString;
    fn set_rule_group(&self, value: slint::SharedString);
    fn get_rule_group(&self) -> slint::SharedString;
    fn set_rule_pattern(&self, value: slint::SharedString);
    fn get_rule_pattern(&self) -> slint::SharedString;
    fn set_rule_replacement(&self, value: slint::SharedString);
    fn get_rule_replacement(&self) -> slint::SharedString;
    fn set_rule_is_regex(&self, value: bool);
    fn get_rule_is_regex(&self) -> bool;
    fn set_rule_scope_title(&self, value: bool);
    fn get_rule_scope_title(&self) -> bool;
    fn set_rule_scope_content(&self, value: bool);
    fn get_rule_scope_content(&self) -> bool;
    fn set_rule_scope(&self, value: slint::SharedString);
    fn get_rule_scope(&self) -> slint::SharedString;
    fn set_rule_exclude_scope(&self, value: slint::SharedString);
    fn get_rule_exclude_scope(&self) -> slint::SharedString;
    fn set_rule_timeout(&self, value: slint::SharedString);
    fn get_rule_timeout(&self) -> slint::SharedString;
    fn set_rule_chapter(&self, value: slint::SharedString);
    fn get_rule_chapter(&self) -> slint::SharedString;
    fn set_rule_volume(&self, value: slint::SharedString);
    fn get_rule_volume(&self) -> slint::SharedString;
    fn set_rule_example(&self, value: slint::SharedString);
    fn get_rule_example(&self) -> slint::SharedString;
    fn set_rule_url(&self, value: slint::SharedString);
    fn get_rule_url(&self) -> slint::SharedString;
    fn set_rule_show(&self, value: slint::SharedString);
    fn get_rule_show(&self) -> slint::SharedString;
    fn set_rule_enabled(&self, value: bool);
    fn get_rule_enabled(&self) -> bool;
    fn set_rule_order(&self, value: slint::SharedString);
    fn get_rule_order(&self) -> slint::SharedString;
    fn on_open_rules<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_rules(&self, arg0: i32);
    fn on_close_rules<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_rules(&self);
    fn on_select_rule_kind<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_select_rule_kind(&self, arg0: i32);
    fn on_new_rule<F: Fn() + 'static>(&self, callback: F);
    fn invoke_new_rule(&self);
    fn on_edit_rule<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_edit_rule(&self, arg0: i32);
    fn on_delete_rule<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_delete_rule(&self, arg0: i32);
    fn on_toggle_rule<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_toggle_rule(&self, arg0: i32);
    fn on_save_rule<F: Fn() + 'static>(&self, callback: F);
    fn invoke_save_rule(&self);
    fn on_cancel_rule_edit<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cancel_rule_edit(&self);
    fn on_toggle_rule_regex<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_rule_regex(&self);
    fn on_toggle_rule_scope_title<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_rule_scope_title(&self);
    fn on_toggle_rule_scope_content<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_rule_scope_content(&self);
    fn on_toggle_rule_enabled<F: Fn() + 'static>(&self, callback: F);
    fn invoke_toggle_rule_enabled(&self);
    fn set_maintenance_cache_message(&self, value: slint::SharedString);
    fn get_maintenance_cache_message(&self) -> slint::SharedString;
    fn set_maintenance_backup_message(&self, value: slint::SharedString);
    fn get_maintenance_backup_message(&self) -> slint::SharedString;
    fn set_maintenance_diagnostics_message(&self, value: slint::SharedString);
    fn get_maintenance_diagnostics_message(&self) -> slint::SharedString;
    fn set_maintenance_latest_backup(&self, value: slint::SharedString);
    fn get_maintenance_latest_backup(&self) -> slint::SharedString;
    fn set_maintenance_entry_notice(&self, value: slint::SharedString);
    fn get_maintenance_entry_notice(&self) -> slint::SharedString;
    fn set_maintenance_error(&self, value: slint::SharedString);
    fn get_maintenance_error(&self) -> slint::SharedString;
    fn set_maintenance_restore_confirming(&self, value: bool);
    fn get_maintenance_restore_confirming(&self) -> bool;
    fn set_maintenance_cache_rows(&self, value: slint::ModelRc<crate::CacheKindRow>);
    fn get_maintenance_cache_rows(&self) -> slint::ModelRc<crate::CacheKindRow>;
    fn set_maintenance_cache_summary(&self, value: slint::SharedString);
    fn get_maintenance_cache_summary(&self) -> slint::SharedString;
    fn set_maintenance_cache_error(&self, value: slint::SharedString);
    fn get_maintenance_cache_error(&self) -> slint::SharedString;
    fn set_maintenance_cache_has_overview(&self, value: bool);
    fn get_maintenance_cache_has_overview(&self) -> bool;
    fn set_maintenance_cache_empty(&self, value: bool);
    fn get_maintenance_cache_empty(&self) -> bool;
    fn on_open_maintenance<F: Fn() + 'static>(&self, callback: F);
    fn invoke_open_maintenance(&self);
    fn on_close_maintenance<F: Fn() + 'static>(&self, callback: F);
    fn invoke_close_maintenance(&self);
    fn on_refresh_cache<F: Fn() + 'static>(&self, callback: F);
    fn invoke_refresh_cache(&self);
    fn on_request_clear_cache<F: Fn(slint::SharedString) + 'static>(&self, callback: F);
    fn invoke_request_clear_cache(&self, arg0: slint::SharedString);
    fn on_request_clear_all_cache<F: Fn() + 'static>(&self, callback: F);
    fn invoke_request_clear_all_cache(&self);
    fn on_clear_chapter_cache<F: Fn() + 'static>(&self, callback: F);
    fn invoke_clear_chapter_cache(&self);
    fn on_export_backup<F: Fn() + 'static>(&self, callback: F);
    fn invoke_export_backup(&self);
    fn on_export_diagnostics<F: Fn() + 'static>(&self, callback: F);
    fn invoke_export_diagnostics(&self);
    fn on_restore_backup<F: Fn() + 'static>(&self, callback: F);
    fn invoke_restore_backup(&self);
    fn on_cancel_restore<F: Fn() + 'static>(&self, callback: F);
    fn invoke_cancel_restore(&self);
    fn on_open_maintenance_entry<F: Fn(i32) + 'static>(&self, callback: F);
    fn invoke_open_maintenance_entry(&self, arg0: i32);
    fn set_confirm_visible(&self, value: bool);
    fn get_confirm_visible(&self) -> bool;
    fn set_confirm_title(&self, value: slint::SharedString);
    fn get_confirm_title(&self) -> slint::SharedString;
    fn set_confirm_message(&self, value: slint::SharedString);
    fn get_confirm_message(&self) -> slint::SharedString;
    fn set_confirm_label(&self, value: slint::SharedString);
    fn get_confirm_label(&self) -> slint::SharedString;
    fn set_confirm_cancel_label(&self, value: slint::SharedString);
    fn get_confirm_cancel_label(&self) -> slint::SharedString;
    fn set_confirm_danger(&self, value: bool);
    fn get_confirm_danger(&self) -> bool;
    fn on_confirm_accept<F: Fn() + 'static>(&self, callback: F);
    fn invoke_confirm_accept(&self);
    fn on_confirm_cancel<F: Fn() + 'static>(&self, callback: F);
    fn invoke_confirm_cancel(&self);
    fn set_reader_page_image(&self, value: slint::Image);
    fn set_reader_cells(&self, value: slint::ModelRc<crate::ReaderCharCell>);
    fn set_reader_selection_active(&self, value: bool);
    fn get_reader_selection_active(&self) -> bool;
    fn set_reader_selection_start(&self, value: i32);
    fn set_reader_selection_end(&self, value: i32);
    fn set_reader_selection_text(&self, value: slint::SharedString);
    fn set_reader_selection_rect_x(&self, value: f32);
    fn set_reader_selection_rect_y(&self, value: f32);
    fn set_reader_selection_rect_w(&self, value: f32);
    fn set_reader_selection_rect_h(&self, value: f32);
    fn set_reader_dictionary_open(&self, value: bool);
    fn get_reader_dictionary_open(&self) -> bool;
    fn set_dictionary_query(&self, value: slint::SharedString);
    fn set_dictionary_status(&self, value: slint::SharedString);
    fn set_dictionary_title(&self, value: slint::SharedString);
    fn set_dictionary_definition(&self, value: slint::SharedString);
    fn set_dictionary_rule_name(&self, value: slint::SharedString);
    fn set_dictionary_source(&self, value: slint::SharedString);
    fn set_dictionary_error_text(&self, value: slint::SharedString);
    fn set_dictionary_attempted_text(&self, value: slint::SharedString);
    fn on_reader_long_press<F: Fn(f32, f32) + 'static>(&self, callback: F);
    fn invoke_reader_long_press(&self, arg0: f32, arg1: f32);
    fn on_reader_select_extend<F: Fn(f32, f32) + 'static>(&self, callback: F);
    fn invoke_reader_select_extend(&self, arg0: f32, arg1: f32);
    fn on_reader_clear_selection<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_clear_selection(&self);
    fn on_reader_copy_done<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_copy_done(&self);
    fn on_reader_lookup_selection<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_lookup_selection(&self);
    fn on_reader_dictionary_close<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_dictionary_close(&self);
    fn on_reader_dictionary_retry<F: Fn() + 'static>(&self, callback: F);
    fn invoke_reader_dictionary_retry(&self);
}

impl WindowUiExt for crate::ReaderSliceWindow {
    fn set_books(&self, value: slint::ModelRc<crate::ShelfBookItem>) {
        self.global::<crate::ShelfUi>().set_books(value);
    }
    fn get_books(&self) -> slint::ModelRc<crate::ShelfBookItem> {
        self.global::<crate::ShelfUi>().get_books()
    }
    fn set_shelf_error(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_error(value);
    }
    fn get_shelf_error(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_error()
    }
    fn set_shelf_focus_tick(&self, value: i32) {
        self.global::<crate::ShelfUi>().set_shelf_focus_tick(value);
    }
    fn get_shelf_focus_tick(&self) -> i32 {
        self.global::<crate::ShelfUi>().get_shelf_focus_tick()
    }
    fn set_groups(&self, value: slint::ModelRc<crate::GroupItem>) {
        self.global::<crate::ShelfUi>().set_groups(value);
    }
    fn get_groups(&self) -> slint::ModelRc<crate::GroupItem> {
        self.global::<crate::ShelfUi>().get_groups()
    }
    fn set_active_group_label(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_active_group_label(value);
    }
    fn get_active_group_label(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_active_group_label()
    }
    fn set_shelf_message(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_message(value);
    }
    fn get_shelf_message(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_message()
    }
    fn set_shelf_confirm_delete_index(&self, value: i32) {
        self.global::<crate::ShelfUi>()
            .set_shelf_confirm_delete_index(value);
    }
    fn get_shelf_confirm_delete_index(&self) -> i32 {
        self.global::<crate::ShelfUi>()
            .get_shelf_confirm_delete_index()
    }
    fn set_shelf_query(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_query(value);
    }
    fn get_shelf_query(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_query()
    }
    fn set_shelf_group_chips(&self, value: slint::ModelRc<crate::ShelfGroupChipItem>) {
        self.global::<crate::ShelfUi>().set_shelf_group_chips(value);
    }
    fn get_shelf_group_chips(&self) -> slint::ModelRc<crate::ShelfGroupChipItem> {
        self.global::<crate::ShelfUi>().get_shelf_group_chips()
    }
    fn set_shelf_selection_mode(&self, value: bool) {
        self.global::<crate::ShelfUi>()
            .set_shelf_selection_mode(value);
    }
    fn get_shelf_selection_mode(&self) -> bool {
        self.global::<crate::ShelfUi>().get_shelf_selection_mode()
    }
    fn set_shelf_selected_count(&self, value: i32) {
        self.global::<crate::ShelfUi>()
            .set_shelf_selected_count(value);
    }
    fn get_shelf_selected_count(&self) -> i32 {
        self.global::<crate::ShelfUi>().get_shelf_selected_count()
    }
    fn set_shelf_can_drag(&self, value: bool) {
        self.global::<crate::ShelfUi>().set_shelf_can_drag(value);
    }
    fn get_shelf_can_drag(&self) -> bool {
        self.global::<crate::ShelfUi>().get_shelf_can_drag()
    }
    fn set_shelf_active_code(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_active_code(value);
    }
    fn get_shelf_active_code(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_active_code()
    }
    fn set_shelf_move_options(&self, value: slint::ModelRc<crate::ShelfMoveOptionItem>) {
        self.global::<crate::ShelfUi>()
            .set_shelf_move_options(value);
    }
    fn get_shelf_move_options(&self) -> slint::ModelRc<crate::ShelfMoveOptionItem> {
        self.global::<crate::ShelfUi>().get_shelf_move_options()
    }
    fn set_shelf_move_menu_open(&self, value: bool) {
        self.global::<crate::ShelfUi>()
            .set_shelf_move_menu_open(value);
    }
    fn get_shelf_move_menu_open(&self) -> bool {
        self.global::<crate::ShelfUi>().get_shelf_move_menu_open()
    }
    fn set_shelf_info_visible(&self, value: bool) {
        self.global::<crate::ShelfUi>()
            .set_shelf_info_visible(value);
    }
    fn get_shelf_info_visible(&self) -> bool {
        self.global::<crate::ShelfUi>().get_shelf_info_visible()
    }
    fn set_shelf_info_title(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_info_title(value);
    }
    fn get_shelf_info_title(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_title()
    }
    fn set_shelf_info_author(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_info_author(value);
    }
    fn get_shelf_info_author(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_author()
    }
    fn set_shelf_info_source(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_info_source(value);
    }
    fn get_shelf_info_source(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_source()
    }
    fn set_shelf_info_chapters(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_shelf_info_chapters(value);
    }
    fn get_shelf_info_chapters(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_chapters()
    }
    fn set_shelf_info_progress(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_shelf_info_progress(value);
    }
    fn get_shelf_info_progress(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_progress()
    }
    fn set_shelf_info_added(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_shelf_info_added(value);
    }
    fn get_shelf_info_added(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_info_added()
    }
    fn set_shelf_switch_open(&self, value: bool) {
        self.global::<crate::ShelfUi>().set_shelf_switch_open(value);
    }
    fn get_shelf_switch_open(&self) -> bool {
        self.global::<crate::ShelfUi>().get_shelf_switch_open()
    }
    fn set_shelf_switch_candidates(&self, value: slint::ModelRc<crate::ShelfSwitchCandidateItem>) {
        self.global::<crate::ShelfUi>()
            .set_shelf_switch_candidates(value);
    }
    fn get_shelf_switch_candidates(&self) -> slint::ModelRc<crate::ShelfSwitchCandidateItem> {
        self.global::<crate::ShelfUi>()
            .get_shelf_switch_candidates()
    }
    fn set_shelf_switch_message(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_shelf_switch_message(value);
    }
    fn get_shelf_switch_message(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_switch_message()
    }
    fn set_shelf_switch_error(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_shelf_switch_error(value);
    }
    fn get_shelf_switch_error(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_shelf_switch_error()
    }
    fn set_book_group_items(&self, value: slint::ModelRc<crate::ManageGroupItem>) {
        self.global::<crate::ShelfUi>().set_book_group_items(value);
    }
    fn get_book_group_items(&self) -> slint::ModelRc<crate::ManageGroupItem> {
        self.global::<crate::ShelfUi>().get_book_group_items()
    }
    fn set_book_groups_message(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_book_groups_message(value);
    }
    fn get_book_groups_message(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_book_groups_message()
    }
    fn set_book_groups_error(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>().set_book_groups_error(value);
    }
    fn get_book_groups_error(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_book_groups_error()
    }
    fn set_book_groups_new_name(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_book_groups_new_name(value);
    }
    fn get_book_groups_new_name(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>().get_book_groups_new_name()
    }
    fn set_book_groups_renaming_id(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_book_groups_renaming_id(value);
    }
    fn get_book_groups_renaming_id(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>()
            .get_book_groups_renaming_id()
    }
    fn set_book_groups_rename_name(&self, value: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .set_book_groups_rename_name(value);
    }
    fn get_book_groups_rename_name(&self) -> slint::SharedString {
        self.global::<crate::ShelfUi>()
            .get_book_groups_rename_name()
    }
    fn on_open_book<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_open_book(callback);
    }
    fn invoke_open_book(&self, arg0: i32) {
        self.global::<crate::ShelfUi>().invoke_open_book(arg0);
    }
    fn on_open_shelf_detail<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_open_shelf_detail(callback);
    }
    fn invoke_open_shelf_detail(&self, arg0: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_open_shelf_detail(arg0);
    }
    fn on_pin_book<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_pin_book(callback);
    }
    fn invoke_pin_book(&self, arg0: i32) {
        self.global::<crate::ShelfUi>().invoke_pin_book(arg0);
    }
    fn on_delete_shelf_book<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_delete_shelf_book(callback);
    }
    fn invoke_delete_shelf_book(&self, arg0: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_delete_shelf_book(arg0);
    }
    fn on_back_to_shelf<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_back_to_shelf(callback);
    }
    fn invoke_back_to_shelf(&self) {
        self.global::<crate::ShelfUi>().invoke_back_to_shelf();
    }
    fn on_filter_shelf<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_filter_shelf(callback);
    }
    fn invoke_filter_shelf(&self) {
        self.global::<crate::ShelfUi>().invoke_filter_shelf();
    }
    fn on_filter_group<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_filter_group(callback);
    }
    fn invoke_filter_group(&self, arg0: i32) {
        self.global::<crate::ShelfUi>().invoke_filter_group(arg0);
    }
    fn on_filter_group_code<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_filter_group_code(callback);
    }
    fn invoke_filter_group_code(&self, arg0: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_filter_group_code(arg0);
    }
    fn on_enter_shelf_selection<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_enter_shelf_selection(callback);
    }
    fn invoke_enter_shelf_selection(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_enter_shelf_selection();
    }
    fn on_exit_shelf_selection<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_exit_shelf_selection(callback);
    }
    fn invoke_exit_shelf_selection(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_exit_shelf_selection();
    }
    fn on_toggle_shelf_select<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_toggle_shelf_select(callback);
    }
    fn invoke_toggle_shelf_select(&self, arg0: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_toggle_shelf_select(arg0);
    }
    fn on_shelf_select_all<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_select_all(callback);
    }
    fn invoke_shelf_select_all(&self) {
        self.global::<crate::ShelfUi>().invoke_shelf_select_all();
    }
    fn on_shelf_clear_selection<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_clear_selection(callback);
    }
    fn invoke_shelf_clear_selection(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_shelf_clear_selection();
    }
    fn on_open_shelf_move_menu<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_open_shelf_move_menu(callback);
    }
    fn invoke_open_shelf_move_menu(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_open_shelf_move_menu();
    }
    fn on_close_shelf_move_menu<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_close_shelf_move_menu(callback);
    }
    fn invoke_close_shelf_move_menu(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_close_shelf_move_menu();
    }
    fn on_shelf_move_selected<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_move_selected(callback);
    }
    fn invoke_shelf_move_selected(&self, arg0: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_shelf_move_selected(arg0);
    }
    fn on_shelf_delete_selected<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_delete_selected(callback);
    }
    fn invoke_shelf_delete_selected(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_shelf_delete_selected();
    }
    fn on_open_book_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_open_book_groups(callback);
    }
    fn invoke_open_book_groups(&self) {
        self.global::<crate::ShelfUi>().invoke_open_book_groups();
    }
    fn on_back_to_book_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_back_to_book_groups(callback);
    }
    fn invoke_back_to_book_groups(&self) {
        self.global::<crate::ShelfUi>().invoke_back_to_book_groups();
    }
    fn on_create_book_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_create_book_group(callback);
    }
    fn invoke_create_book_group(&self, arg0: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_create_book_group(arg0);
    }
    fn on_start_rename_book_group<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    ) {
        self.global::<crate::ShelfUi>()
            .on_start_rename_book_group(callback);
    }
    fn invoke_start_rename_book_group(&self, arg0: slint::SharedString, arg1: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_start_rename_book_group(arg0, arg1);
    }
    fn on_save_rename_book_group<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    ) {
        self.global::<crate::ShelfUi>()
            .on_save_rename_book_group(callback);
    }
    fn invoke_save_rename_book_group(&self, arg0: slint::SharedString, arg1: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_save_rename_book_group(arg0, arg1);
    }
    fn on_cancel_rename_book_group<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_cancel_rename_book_group(callback);
    }
    fn invoke_cancel_rename_book_group(&self) {
        self.global::<crate::ShelfUi>()
            .invoke_cancel_rename_book_group();
    }
    fn on_move_book_group<F: Fn(slint::SharedString, i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_move_book_group(callback);
    }
    fn invoke_move_book_group(&self, arg0: slint::SharedString, arg1: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_move_book_group(arg0, arg1);
    }
    fn on_delete_book_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_delete_book_group(callback);
    }
    fn invoke_delete_book_group(&self, arg0: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_delete_book_group(arg0);
    }
    fn on_open_book_group_from_manage<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_open_book_group_from_manage(callback);
    }
    fn invoke_open_book_group_from_manage(&self, arg0: slint::SharedString) {
        self.global::<crate::ShelfUi>()
            .invoke_open_book_group_from_manage(arg0);
    }
    fn on_shelf_drag_reorder<F: Fn(i32, i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_drag_reorder(callback);
    }
    fn invoke_shelf_drag_reorder(&self, arg0: i32, arg1: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_shelf_drag_reorder(arg0, arg1);
    }
    fn on_open_shelf_info<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>().on_open_shelf_info(callback);
    }
    fn invoke_open_shelf_info(&self, arg0: i32) {
        self.global::<crate::ShelfUi>().invoke_open_shelf_info(arg0);
    }
    fn on_close_shelf_info<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_close_shelf_info(callback);
    }
    fn invoke_close_shelf_info(&self) {
        self.global::<crate::ShelfUi>().invoke_close_shelf_info();
    }
    fn on_open_shelf_switch<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_open_shelf_switch(callback);
    }
    fn invoke_open_shelf_switch(&self) {
        self.global::<crate::ShelfUi>().invoke_open_shelf_switch();
    }
    fn on_close_shelf_switch<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_close_shelf_switch(callback);
    }
    fn invoke_close_shelf_switch(&self) {
        self.global::<crate::ShelfUi>().invoke_close_shelf_switch();
    }
    fn on_select_shelf_switch<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_select_shelf_switch(callback);
    }
    fn invoke_select_shelf_switch(&self, arg0: i32) {
        self.global::<crate::ShelfUi>()
            .invoke_select_shelf_switch(arg0);
    }
    fn on_shelf_drag_transfer<F: Fn() -> slint::DataTransfer + 'static>(&self, callback: F) {
        self.global::<crate::ShelfUi>()
            .on_shelf_drag_transfer(callback);
    }
    fn invoke_shelf_drag_transfer(&self) -> slint::DataTransfer {
        self.global::<crate::ShelfUi>().invoke_shelf_drag_transfer()
    }
    fn set_sources(&self, value: slint::ModelRc<crate::SourceItem>) {
        self.global::<crate::SearchUi>().set_sources(value);
    }
    fn get_sources(&self) -> slint::ModelRc<crate::SourceItem> {
        self.global::<crate::SearchUi>().get_sources()
    }
    fn set_search_results(&self, value: slint::ModelRc<crate::SearchResultItem>) {
        self.global::<crate::SearchUi>().set_search_results(value);
    }
    fn get_search_results(&self) -> slint::ModelRc<crate::SearchResultItem> {
        self.global::<crate::SearchUi>().get_search_results()
    }
    fn set_import_message(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_import_message(value);
    }
    fn get_import_message(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_import_message()
    }
    fn set_import_error(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_import_error(value);
    }
    fn get_import_error(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_import_error()
    }
    fn set_import_txt_path(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_import_txt_path(value);
    }
    fn get_import_txt_path(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_import_txt_path()
    }
    fn set_import_book_url(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_import_book_url(value);
    }
    fn get_import_book_url(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_import_book_url()
    }
    fn set_search_query(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_search_query(value);
    }
    fn get_search_query(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_search_query()
    }
    fn set_search_message(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_search_message(value);
    }
    fn get_search_message(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_search_message()
    }
    fn set_detail_back_label(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>()
            .set_detail_back_label(value);
    }
    fn get_detail_back_label(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_back_label()
    }
    fn set_detail_title(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_title(value);
    }
    fn get_detail_title(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_title()
    }
    fn set_detail_subtitle(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_subtitle(value);
    }
    fn get_detail_subtitle(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_subtitle()
    }
    fn set_detail_intro(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_intro(value);
    }
    fn get_detail_intro(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_intro()
    }
    fn set_detail_chapters(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_chapters(value);
    }
    fn get_detail_chapters(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_chapters()
    }
    fn set_detail_message(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_message(value);
    }
    fn get_detail_message(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_message()
    }
    fn set_detail_failed(&self, value: bool) {
        self.global::<crate::SearchUi>().set_detail_failed(value);
    }
    fn get_detail_failed(&self) -> bool {
        self.global::<crate::SearchUi>().get_detail_failed()
    }
    fn set_detail_error_text(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>()
            .set_detail_error_text(value);
    }
    fn get_detail_error_text(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_error_text()
    }
    fn set_detail_added(&self, value: bool) {
        self.global::<crate::SearchUi>().set_detail_added(value);
    }
    fn get_detail_added(&self) -> bool {
        self.global::<crate::SearchUi>().get_detail_added()
    }
    fn set_detail_group(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_detail_group(value);
    }
    fn get_detail_group(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_detail_group()
    }
    fn set_import_json(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_import_json(value);
    }
    fn get_import_json(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_import_json()
    }
    fn set_source_summary(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_source_summary(value);
    }
    fn get_source_summary(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_source_summary()
    }
    fn set_source_error(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_source_error(value);
    }
    fn get_source_error(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_source_error()
    }
    fn set_source_query(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_source_query(value);
    }
    fn get_source_query(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_source_query()
    }
    fn set_source_filter(&self, value: i32) {
        self.global::<crate::SearchUi>().set_source_filter(value);
    }
    fn get_source_filter(&self) -> i32 {
        self.global::<crate::SearchUi>().get_source_filter()
    }
    fn set_source_all_count(&self, value: i32) {
        self.global::<crate::SearchUi>().set_source_all_count(value);
    }
    fn get_source_all_count(&self) -> i32 {
        self.global::<crate::SearchUi>().get_source_all_count()
    }
    fn set_source_enabled_count(&self, value: i32) {
        self.global::<crate::SearchUi>()
            .set_source_enabled_count(value);
    }
    fn get_source_enabled_count(&self) -> i32 {
        self.global::<crate::SearchUi>().get_source_enabled_count()
    }
    fn set_source_disabled_count(&self, value: i32) {
        self.global::<crate::SearchUi>()
            .set_source_disabled_count(value);
    }
    fn get_source_disabled_count(&self) -> i32 {
        self.global::<crate::SearchUi>().get_source_disabled_count()
    }
    fn set_source_selected(&self, value: crate::SourceItem) {
        self.global::<crate::SearchUi>().set_source_selected(value);
    }
    fn get_source_selected(&self) -> crate::SourceItem {
        self.global::<crate::SearchUi>().get_source_selected()
    }
    fn set_source_message(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_source_message(value);
    }
    fn get_source_message(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_source_message()
    }
    fn set_source_import_open(&self, value: bool) {
        self.global::<crate::SearchUi>()
            .set_source_import_open(value);
    }
    fn get_source_import_open(&self) -> bool {
        self.global::<crate::SearchUi>().get_source_import_open()
    }
    fn set_search_focus_tick(&self, value: i32) {
        self.global::<crate::SearchUi>()
            .set_search_focus_tick(value);
    }
    fn get_search_focus_tick(&self) -> i32 {
        self.global::<crate::SearchUi>().get_search_focus_tick()
    }
    fn set_show_source_editor(&self, value: bool) {
        self.global::<crate::SearchUi>()
            .set_show_source_editor(value);
    }
    fn get_show_source_editor(&self) -> bool {
        self.global::<crate::SearchUi>().get_show_source_editor()
    }
    fn set_editing_index(&self, value: i32) {
        self.global::<crate::SearchUi>().set_editing_index(value);
    }
    fn get_editing_index(&self) -> i32 {
        self.global::<crate::SearchUi>().get_editing_index()
    }
    fn set_edit_name(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_edit_name(value);
    }
    fn get_edit_name(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_edit_name()
    }
    fn set_edit_url(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_edit_url(value);
    }
    fn get_edit_url(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_edit_url()
    }
    fn set_edit_comment(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_edit_comment(value);
    }
    fn get_edit_comment(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_edit_comment()
    }
    fn set_edit_groups(&self, value: slint::SharedString) {
        self.global::<crate::SearchUi>().set_edit_groups(value);
    }
    fn get_edit_groups(&self) -> slint::SharedString {
        self.global::<crate::SearchUi>().get_edit_groups()
    }
    fn set_edit_enabled(&self, value: bool) {
        self.global::<crate::SearchUi>().set_edit_enabled(value);
    }
    fn get_edit_enabled(&self) -> bool {
        self.global::<crate::SearchUi>().get_edit_enabled()
    }
    fn set_edit_explore(&self, value: bool) {
        self.global::<crate::SearchUi>().set_edit_explore(value);
    }
    fn get_edit_explore(&self) -> bool {
        self.global::<crate::SearchUi>().get_edit_explore()
    }
    fn on_read_detail_book<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_read_detail_book(callback);
    }
    fn invoke_read_detail_book(&self) {
        self.global::<crate::SearchUi>().invoke_read_detail_book();
    }
    fn on_open_sources<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_open_sources(callback);
    }
    fn invoke_open_sources(&self) {
        self.global::<crate::SearchUi>().invoke_open_sources();
    }
    fn on_close_sources<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_close_sources(callback);
    }
    fn invoke_close_sources(&self) {
        self.global::<crate::SearchUi>().invoke_close_sources();
    }
    fn on_open_import<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_open_import(callback);
    }
    fn invoke_open_import(&self) {
        self.global::<crate::SearchUi>().invoke_open_import();
    }
    fn on_close_import<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_close_import(callback);
    }
    fn invoke_close_import(&self) {
        self.global::<crate::SearchUi>().invoke_close_import();
    }
    fn on_import_local_txt<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_import_local_txt(callback);
    }
    fn invoke_import_local_txt(&self) {
        self.global::<crate::SearchUi>().invoke_import_local_txt();
    }
    fn on_add_book_url<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_add_book_url(callback);
    }
    fn invoke_add_book_url(&self) {
        self.global::<crate::SearchUi>().invoke_add_book_url();
    }
    fn on_open_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_open_search(callback);
    }
    fn invoke_open_search(&self) {
        self.global::<crate::SearchUi>().invoke_open_search();
    }
    fn on_close_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_close_search(callback);
    }
    fn invoke_close_search(&self) {
        self.global::<crate::SearchUi>().invoke_close_search();
    }
    fn on_run_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_run_search(callback);
    }
    fn invoke_run_search(&self) {
        self.global::<crate::SearchUi>().invoke_run_search();
    }
    fn on_select_search_result<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_select_search_result(callback);
    }
    fn invoke_select_search_result(&self, arg0: i32) {
        self.global::<crate::SearchUi>()
            .invoke_select_search_result(arg0);
    }
    fn on_close_detail<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_close_detail(callback);
    }
    fn invoke_close_detail(&self) {
        self.global::<crate::SearchUi>().invoke_close_detail();
    }
    fn on_retry_detail<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_retry_detail(callback);
    }
    fn invoke_retry_detail(&self) {
        self.global::<crate::SearchUi>().invoke_retry_detail();
    }
    fn on_add_to_shelf<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_add_to_shelf(callback);
    }
    fn invoke_add_to_shelf(&self) {
        self.global::<crate::SearchUi>().invoke_add_to_shelf();
    }
    fn on_update_catalog<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_update_catalog(callback);
    }
    fn invoke_update_catalog(&self) {
        self.global::<crate::SearchUi>().invoke_update_catalog();
    }
    fn on_import_sources<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_import_sources(callback);
    }
    fn invoke_import_sources(&self) {
        self.global::<crate::SearchUi>().invoke_import_sources();
    }
    fn on_select_source<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_select_source(callback);
    }
    fn invoke_select_source(&self, arg0: i32) {
        self.global::<crate::SearchUi>().invoke_select_source(arg0);
    }
    fn on_toggle_edit_enabled<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_toggle_edit_enabled(callback);
    }
    fn invoke_toggle_edit_enabled(&self) {
        self.global::<crate::SearchUi>()
            .invoke_toggle_edit_enabled();
    }
    fn on_toggle_edit_explore<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_toggle_edit_explore(callback);
    }
    fn invoke_toggle_edit_explore(&self) {
        self.global::<crate::SearchUi>()
            .invoke_toggle_edit_explore();
    }
    fn on_save_source<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_save_source(callback);
    }
    fn invoke_save_source(&self) {
        self.global::<crate::SearchUi>().invoke_save_source();
    }
    fn on_cancel_source_edit<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_cancel_source_edit(callback);
    }
    fn invoke_cancel_source_edit(&self) {
        self.global::<crate::SearchUi>().invoke_cancel_source_edit();
    }
    fn on_set_source_query<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_set_source_query(callback);
    }
    fn invoke_set_source_query(&self, arg0: slint::SharedString) {
        self.global::<crate::SearchUi>()
            .invoke_set_source_query(arg0);
    }
    fn on_set_source_filter<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_set_source_filter(callback);
    }
    fn invoke_set_source_filter(&self, arg0: i32) {
        self.global::<crate::SearchUi>()
            .invoke_set_source_filter(arg0);
    }
    fn on_toggle_source_enabled<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_toggle_source_enabled(callback);
    }
    fn invoke_toggle_source_enabled(&self, arg0: i32) {
        self.global::<crate::SearchUi>()
            .invoke_toggle_source_enabled(arg0);
    }
    fn on_open_source_import<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_open_source_import(callback);
    }
    fn invoke_open_source_import(&self) {
        self.global::<crate::SearchUi>().invoke_open_source_import();
    }
    fn on_close_source_import<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_close_source_import(callback);
    }
    fn invoke_close_source_import(&self) {
        self.global::<crate::SearchUi>()
            .invoke_close_source_import();
    }
    fn on_recheck_source<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>().on_recheck_source(callback);
    }
    fn invoke_recheck_source(&self) {
        self.global::<crate::SearchUi>().invoke_recheck_source();
    }
    fn on_reset_source_form<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_reset_source_form(callback);
    }
    fn invoke_reset_source_form(&self) {
        self.global::<crate::SearchUi>().invoke_reset_source_form();
    }
    fn on_source_more_hint<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_source_more_hint(callback);
    }
    fn invoke_source_more_hint(&self) {
        self.global::<crate::SearchUi>().invoke_source_more_hint();
    }
    fn on_dismiss_source_message<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SearchUi>()
            .on_dismiss_source_message(callback);
    }
    fn invoke_dismiss_source_message(&self) {
        self.global::<crate::SearchUi>()
            .invoke_dismiss_source_message();
    }
    fn set_reader_chrome_visible(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_chrome_visible(value);
    }
    fn get_reader_chrome_visible(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_chrome_visible()
    }
    fn set_reader_toc_open(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_reader_toc_open(value);
    }
    fn get_reader_toc_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_toc_open()
    }
    fn set_reader_more_open(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_reader_more_open(value);
    }
    fn get_reader_more_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_more_open()
    }
    fn set_reader_settings_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_settings_open(value);
    }
    fn get_reader_settings_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_settings_open()
    }
    fn set_reader_settings_page(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_settings_page(value);
    }
    fn get_reader_settings_page(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_reader_settings_page()
    }
    fn set_reader_font_open(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_reader_font_open(value);
    }
    fn get_reader_font_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_font_open()
    }
    fn set_reader_cache_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_open(value);
    }
    fn get_reader_cache_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_cache_open()
    }
    fn set_reader_cache_subtitle(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_subtitle(value);
    }
    fn set_reader_cache_pill(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_pill(value);
    }
    fn set_reader_cache_current_title(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_current_title(value);
    }
    fn set_reader_cache_current_state(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_current_state(value);
    }
    fn set_reader_cache_current_cached(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_current_cached(value);
    }
    fn set_reader_cache_total_line(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_total_line(value);
    }
    fn set_reader_cache_error(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_error(value);
    }
    fn set_reader_cache_can_clear(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_cache_can_clear(value);
    }
    fn set_reader_search_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_search_open(value);
    }
    fn set_reader_search_query(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_search_query(value);
    }
    fn set_reader_search_results(&self, value: slint::ModelRc<crate::ReaderSearchItem>) {
        self.global::<crate::ReaderUi>()
            .set_reader_search_results(value);
    }
    fn set_reader_search_count_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_search_count_text(value);
    }
    fn set_reader_log_open(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_reader_log_open(value);
    }
    fn set_reader_log_items(&self, value: slint::ModelRc<crate::ReaderLogItem>) {
        self.global::<crate::ReaderUi>().set_reader_log_items(value);
    }
    fn set_reader_log_meta_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_log_meta_text(value);
    }
    fn set_reader_switch_menu_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_switch_menu_open(value);
    }
    fn get_reader_switch_menu_open(&self) -> bool {
        self.global::<crate::ReaderUi>()
            .get_reader_switch_menu_open()
    }
    fn set_reader_overlay_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_overlay_open(value);
    }
    fn get_reader_overlay_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_overlay_open()
    }
    fn set_reader_source_name(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_source_name(value);
    }
    fn get_reader_source_name(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_reader_source_name()
    }
    fn set_reader_chapter_url(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_chapter_url(value);
    }
    fn get_reader_chapter_url(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_reader_chapter_url()
    }
    fn set_reader_page(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_reader_page(value);
    }
    fn get_reader_page(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_reader_page()
    }
    fn set_reader_page_count(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_page_count(value);
    }
    fn get_reader_page_count(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_reader_page_count()
    }
    fn set_reader_progress_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_progress_text(value);
    }
    fn get_reader_progress_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_reader_progress_text()
    }
    fn set_reader_progress_ratio(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_progress_ratio(value);
    }
    fn get_reader_progress_ratio(&self) -> f32 {
        self.global::<crate::ReaderUi>().get_reader_progress_ratio()
    }
    fn set_reader_scroll_ratio(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_scroll_ratio(value);
    }
    fn get_reader_scroll_ratio(&self) -> f32 {
        self.global::<crate::ReaderUi>().get_reader_scroll_ratio()
    }
    fn set_reader_scroll_thumb_ratio(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_scroll_thumb_ratio(value);
    }
    fn get_reader_scroll_thumb_ratio(&self) -> f32 {
        self.global::<crate::ReaderUi>()
            .get_reader_scroll_thumb_ratio()
    }
    fn set_reader_scrollable(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_scrollable(value);
    }
    fn get_reader_scrollable(&self) -> bool {
        self.global::<crate::ReaderUi>().get_reader_scrollable()
    }
    fn set_reader_chapters(&self, value: slint::ModelRc<crate::ReaderChapterItem>) {
        self.global::<crate::ReaderUi>().set_reader_chapters(value);
    }
    fn get_reader_chapters(&self) -> slint::ModelRc<crate::ReaderChapterItem> {
        self.global::<crate::ReaderUi>().get_reader_chapters()
    }
    fn set_reader_bookmarks(&self, value: slint::ModelRc<crate::ReaderBookmarkItem>) {
        self.global::<crate::ReaderUi>().set_reader_bookmarks(value);
    }
    fn get_reader_bookmarks(&self) -> slint::ModelRc<crate::ReaderBookmarkItem> {
        self.global::<crate::ReaderUi>().get_reader_bookmarks()
    }
    fn set_reader_chapter_count(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_chapter_count(value);
    }
    fn get_reader_chapter_count(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_reader_chapter_count()
    }
    fn set_reader_chapter_summary(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_chapter_summary(value);
    }
    fn get_reader_chapter_summary(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>()
            .get_reader_chapter_summary()
    }
    fn set_reader_bookmark_count(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_bookmark_count(value);
    }
    fn get_reader_bookmark_count(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_reader_bookmark_count()
    }
    fn set_reader_bookmark_summary(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_bookmark_summary(value);
    }
    fn get_reader_bookmark_summary(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>()
            .get_reader_bookmark_summary()
    }
    fn set_reader_bookmark_tab_label(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_bookmark_tab_label(value);
    }
    fn get_reader_bookmark_tab_label(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>()
            .get_reader_bookmark_tab_label()
    }
    fn set_reader_toast(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_reader_toast(value);
    }
    fn get_reader_toast(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_reader_toast()
    }
    fn set_book_switch_open(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_book_switch_open(value);
    }
    fn get_book_switch_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_book_switch_open()
    }
    fn set_switch_query(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_switch_query(value);
    }
    fn get_switch_query(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_switch_query()
    }
    fn set_switch_candidates(&self, value: slint::ModelRc<crate::SwitchCandidateItem>) {
        self.global::<crate::ReaderUi>()
            .set_switch_candidates(value);
    }
    fn get_switch_candidates(&self) -> slint::ModelRc<crate::SwitchCandidateItem> {
        self.global::<crate::ReaderUi>().get_switch_candidates()
    }
    fn set_switch_book_title(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_switch_book_title(value);
    }
    fn get_switch_book_title(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_switch_book_title()
    }
    fn set_switch_message(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_switch_message(value);
    }
    fn get_switch_message(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_switch_message()
    }
    fn set_switch_error(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_switch_error(value);
    }
    fn get_switch_error(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_switch_error()
    }
    fn set_switch_menu_options(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_switch_menu_options(value);
    }
    fn get_switch_menu_options(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_menu_options()
    }
    fn set_switch_options_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_switch_options_open(value);
    }
    fn get_switch_options_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_switch_options_open()
    }
    fn set_switch_options(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_switch_options(value);
    }
    fn get_switch_options(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_options()
    }
    fn set_switch_groups_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_switch_groups_open(value);
    }
    fn get_switch_groups_open(&self) -> bool {
        self.global::<crate::ReaderUi>().get_switch_groups_open()
    }
    fn set_switch_group_items(&self, value: slint::ModelRc<crate::SourceGroupFilterItem>) {
        self.global::<crate::ReaderUi>()
            .set_switch_group_items(value);
    }
    fn get_switch_group_items(&self) -> slint::ModelRc<crate::SourceGroupFilterItem> {
        self.global::<crate::ReaderUi>().get_switch_group_items()
    }
    fn set_switch_source_items(&self, value: slint::ModelRc<crate::SourceFilterSourceItem>) {
        self.global::<crate::ReaderUi>()
            .set_switch_source_items(value);
    }
    fn get_switch_source_items(&self) -> slint::ModelRc<crate::SourceFilterSourceItem> {
        self.global::<crate::ReaderUi>().get_switch_source_items()
    }
    fn set_switch_group_all(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_switch_group_all(value);
    }
    fn get_switch_group_all(&self) -> bool {
        self.global::<crate::ReaderUi>().get_switch_group_all()
    }
    fn set_switch_group_total(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_switch_group_total(value);
    }
    fn get_switch_group_total(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_group_total()
    }
    fn set_switch_group_tab(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_switch_group_tab(value);
    }
    fn get_switch_group_tab(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_group_tab()
    }
    fn set_switch_group_query(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_switch_group_query(value);
    }
    fn get_switch_group_query(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_switch_group_query()
    }
    fn set_switch_group_active(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_switch_group_active(value);
    }
    fn get_switch_group_active(&self) -> bool {
        self.global::<crate::ReaderUi>().get_switch_group_active()
    }
    fn set_switch_verify_running(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_switch_verify_running(value);
    }
    fn get_switch_verify_running(&self) -> bool {
        self.global::<crate::ReaderUi>().get_switch_verify_running()
    }
    fn set_switch_verify_done(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_switch_verify_done(value);
    }
    fn get_switch_verify_done(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_verify_done()
    }
    fn set_switch_verify_total(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_switch_verify_total(value);
    }
    fn get_switch_verify_total(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_verify_total()
    }
    fn set_switch_verify_ok(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_switch_verify_ok(value);
    }
    fn get_switch_verify_ok(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_switch_verify_ok()
    }
    fn set_show_settings(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_show_settings(value);
    }
    fn get_show_settings(&self) -> bool {
        self.global::<crate::ReaderUi>().get_show_settings()
    }
    fn set_book_title(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_book_title(value);
    }
    fn get_book_title(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_book_title()
    }
    fn set_chapter_title(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_chapter_title(value);
    }
    fn get_chapter_title(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_chapter_title()
    }
    fn set_page_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_page_text(value);
    }
    fn get_page_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_page_text()
    }
    fn set_status_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_status_text(value);
    }
    fn get_status_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_status_text()
    }
    fn set_error_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_error_text(value);
    }
    fn get_error_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_error_text()
    }
    fn set_can_prev_page(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_can_prev_page(value);
    }
    fn get_can_prev_page(&self) -> bool {
        self.global::<crate::ReaderUi>().get_can_prev_page()
    }
    fn set_can_next_page(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_can_next_page(value);
    }
    fn get_can_next_page(&self) -> bool {
        self.global::<crate::ReaderUi>().get_can_next_page()
    }
    fn set_can_prev_chapter(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_can_prev_chapter(value);
    }
    fn get_can_prev_chapter(&self) -> bool {
        self.global::<crate::ReaderUi>().get_can_prev_chapter()
    }
    fn set_can_next_chapter(&self, value: bool) {
        self.global::<crate::ReaderUi>().set_can_next_chapter(value);
    }
    fn get_can_next_chapter(&self) -> bool {
        self.global::<crate::ReaderUi>().get_can_next_chapter()
    }
    fn set_page_font_size(&self, value: f32) {
        self.global::<crate::ReaderUi>().set_page_font_size(value);
    }
    fn get_page_font_size(&self) -> f32 {
        self.global::<crate::ReaderUi>().get_page_font_size()
    }
    fn set_font_size_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_font_size_text(value);
    }
    fn get_font_size_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_font_size_text()
    }
    fn set_line_height_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_line_height_text(value);
    }
    fn get_line_height_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_line_height_text()
    }
    fn set_paragraph_spacing_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_paragraph_spacing_text(value);
    }
    fn get_paragraph_spacing_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>()
            .get_paragraph_spacing_text()
    }
    fn set_indent_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_indent_text(value);
    }
    fn get_indent_text(&self) -> slint::SharedString {
        self.global::<crate::ReaderUi>().get_indent_text()
    }
    fn set_theme_index(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_theme_index(value);
    }
    fn get_theme_index(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_theme_index()
    }
    fn set_turn_mode_index(&self, value: i32) {
        self.global::<crate::ReaderUi>().set_turn_mode_index(value);
    }
    fn get_turn_mode_index(&self) -> i32 {
        self.global::<crate::ReaderUi>().get_turn_mode_index()
    }
    fn on_reader_back<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_reader_back(callback);
    }
    fn invoke_reader_back(&self) {
        self.global::<crate::ReaderUi>().invoke_reader_back();
    }
    fn on_reader_dismiss_overlay<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_dismiss_overlay(callback);
    }
    fn invoke_reader_dismiss_overlay(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_dismiss_overlay();
    }
    fn on_toggle_reader_chrome<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_reader_chrome(callback);
    }
    fn invoke_toggle_reader_chrome(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_toggle_reader_chrome();
    }
    fn on_toggle_reader_more<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_reader_more(callback);
    }
    fn invoke_toggle_reader_more(&self) {
        self.global::<crate::ReaderUi>().invoke_toggle_reader_more();
    }
    fn on_open_reader_settings<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_settings(callback);
    }
    fn invoke_open_reader_settings(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_open_reader_settings();
    }
    fn on_set_reader_settings_page<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_set_reader_settings_page(callback);
    }
    fn invoke_set_reader_settings_page(&self, page: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_set_reader_settings_page(page);
    }
    fn on_open_reader_font<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_font(callback);
    }
    fn invoke_open_reader_font(&self) {
        self.global::<crate::ReaderUi>().invoke_open_reader_font();
    }
    fn on_close_reader_font<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_close_reader_font(callback);
    }
    fn invoke_close_reader_font(&self) {
        self.global::<crate::ReaderUi>().invoke_close_reader_font();
    }
    fn on_open_reader_cache<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_cache(callback);
    }
    fn invoke_open_reader_cache(&self) {
        self.global::<crate::ReaderUi>().invoke_open_reader_cache();
    }
    fn on_open_reader_search<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_search(callback);
    }
    fn on_reader_search_requested<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_search_requested(callback);
    }
    fn on_reader_search_jump<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_search_jump(callback);
    }
    fn on_open_reader_log<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_log(callback);
    }
    fn on_clear_reader_log<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_clear_reader_log(callback);
    }
    fn on_toggle_switch_menu<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_switch_menu(callback);
    }
    fn invoke_toggle_switch_menu(&self) {
        self.global::<crate::ReaderUi>().invoke_toggle_switch_menu();
    }
    fn on_prev_page<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_prev_page(callback);
    }
    fn invoke_prev_page(&self) {
        self.global::<crate::ReaderUi>().invoke_prev_page();
    }
    fn on_next_page<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_next_page(callback);
    }
    fn invoke_next_page(&self) {
        self.global::<crate::ReaderUi>().invoke_next_page();
    }
    fn on_scroll_reader_by<F: Fn(f32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_scroll_reader_by(callback);
    }
    fn invoke_scroll_reader_by(&self, arg0: f32) {
        self.global::<crate::ReaderUi>()
            .invoke_scroll_reader_by(arg0);
    }
    fn on_scroll_reader_to<F: Fn(f32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_scroll_reader_to(callback);
    }
    fn invoke_scroll_reader_to(&self, arg0: f32) {
        self.global::<crate::ReaderUi>()
            .invoke_scroll_reader_to(arg0);
    }
    fn on_scroll_reader_line<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_scroll_reader_line(callback);
    }
    fn invoke_scroll_reader_line(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_scroll_reader_line(arg0);
    }
    fn on_scroll_reader_end<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_scroll_reader_end(callback);
    }
    fn invoke_scroll_reader_end(&self) {
        self.global::<crate::ReaderUi>().invoke_scroll_reader_end();
    }
    fn on_prev_chapter<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_prev_chapter(callback);
    }
    fn invoke_prev_chapter(&self) {
        self.global::<crate::ReaderUi>().invoke_prev_chapter();
    }
    fn on_next_chapter<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_next_chapter(callback);
    }
    fn invoke_next_chapter(&self) {
        self.global::<crate::ReaderUi>().invoke_next_chapter();
    }
    fn on_save_now<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_save_now(callback);
    }
    fn invoke_save_now(&self) {
        self.global::<crate::ReaderUi>().invoke_save_now();
    }
    fn on_decrease_font_size<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_decrease_font_size(callback);
    }
    fn invoke_decrease_font_size(&self) {
        self.global::<crate::ReaderUi>().invoke_decrease_font_size();
    }
    fn on_increase_font_size<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_increase_font_size(callback);
    }
    fn invoke_increase_font_size(&self) {
        self.global::<crate::ReaderUi>().invoke_increase_font_size();
    }
    fn on_cycle_line_height<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_cycle_line_height(callback);
    }
    fn invoke_cycle_line_height(&self) {
        self.global::<crate::ReaderUi>().invoke_cycle_line_height();
    }
    fn on_cycle_paragraph_spacing<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_cycle_paragraph_spacing(callback);
    }
    fn invoke_cycle_paragraph_spacing(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_cycle_paragraph_spacing();
    }
    fn on_toggle_first_line_indent<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_first_line_indent(callback);
    }
    fn invoke_toggle_first_line_indent(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_toggle_first_line_indent();
    }
    fn on_set_reading_theme<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_set_reading_theme(callback);
    }
    fn invoke_set_reading_theme(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_set_reading_theme(arg0);
    }
    fn on_set_page_turn_mode<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_set_page_turn_mode(callback);
    }
    fn invoke_set_page_turn_mode(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_set_page_turn_mode(arg0);
    }
    fn on_reset_settings<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_reset_settings(callback);
    }
    fn invoke_reset_settings(&self) {
        self.global::<crate::ReaderUi>().invoke_reset_settings();
    }
    fn on_open_book_switch<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_book_switch(callback);
    }
    fn invoke_open_book_switch(&self) {
        self.global::<crate::ReaderUi>().invoke_open_book_switch();
    }
    fn on_close_book_switch<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_close_book_switch(callback);
    }
    fn invoke_close_book_switch(&self) {
        self.global::<crate::ReaderUi>().invoke_close_book_switch();
    }
    fn on_select_switch_candidate<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_select_switch_candidate(callback);
    }
    fn invoke_select_switch_candidate(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_select_switch_candidate(arg0);
    }
    fn on_open_reader_toc<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_toc(callback);
    }
    fn invoke_open_reader_toc(&self) {
        self.global::<crate::ReaderUi>().invoke_open_reader_toc();
    }
    fn on_toggle_chapters_order<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_chapters_order(callback);
    }
    fn invoke_toggle_chapters_order(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_toggle_chapters_order();
    }
    fn on_open_reader_chapter<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_chapter(callback);
    }
    fn invoke_open_reader_chapter(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_open_reader_chapter(arg0);
    }
    fn on_open_reader_bookmark<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_reader_bookmark(callback);
    }
    fn invoke_open_reader_bookmark(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_open_reader_bookmark(arg0);
    }
    fn on_remove_reader_bookmark<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_remove_reader_bookmark(callback);
    }
    fn invoke_remove_reader_bookmark(&self, arg0: i32) {
        self.global::<crate::ReaderUi>()
            .invoke_remove_reader_bookmark(arg0);
    }
    fn on_refresh_current_chapter<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_refresh_current_chapter(callback);
    }
    fn invoke_refresh_current_chapter(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_refresh_current_chapter();
    }
    fn on_reader_notice<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>().on_reader_notice(callback);
    }
    fn invoke_reader_notice(&self, arg0: slint::SharedString) {
        self.global::<crate::ReaderUi>().invoke_reader_notice(arg0);
    }
    fn on_dismiss_reader_toast<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_dismiss_reader_toast(callback);
    }
    fn invoke_dismiss_reader_toast(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_dismiss_reader_toast();
    }
    fn on_filter_switch_candidates<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_filter_switch_candidates(callback);
    }
    fn on_toggle_switch_menu_option<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_switch_menu_option(callback);
    }
    fn on_open_switch_options<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_switch_options(callback);
    }
    fn on_close_switch_options<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_close_switch_options(callback);
    }
    fn on_confirm_switch_options<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_confirm_switch_options(callback);
    }
    fn on_open_switch_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_open_switch_groups(callback);
    }
    fn on_close_switch_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_close_switch_groups(callback);
    }
    fn on_confirm_switch_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_confirm_switch_groups(callback);
    }
    fn on_select_all_switch_groups<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_select_all_switch_groups(callback);
    }
    fn on_toggle_switch_group<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_switch_group(callback);
    }
    fn on_toggle_switch_source<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_switch_source(callback);
    }
    fn on_set_switch_group_tab<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_set_switch_group_tab(callback);
    }
    fn on_filter_switch_groups<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_filter_switch_groups(callback);
    }
    fn on_toggle_switch_verify<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_toggle_switch_verify(callback);
    }
    fn on_switch_verify_tick<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_switch_verify_tick(callback);
    }

    fn invoke_filter_switch_candidates(&self, arg0: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .invoke_filter_switch_candidates(arg0);
    }
    fn set_subscription_sources(&self, value: slint::ModelRc<crate::SubscriptionSourceItem>) {
        self.global::<crate::SubscriptionUi>()
            .set_subscription_sources(value);
    }
    fn get_subscription_sources(&self) -> slint::ModelRc<crate::SubscriptionSourceItem> {
        self.global::<crate::SubscriptionUi>()
            .get_subscription_sources()
    }
    fn set_sub_message(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_message(value);
    }
    fn get_sub_message(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_message()
    }
    fn set_sub_active_source(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_active_source(value);
    }
    fn get_sub_active_source(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>()
            .get_sub_active_source()
    }
    fn set_sub_reader_title(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_title(value);
    }
    fn get_sub_reader_title(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>()
            .get_sub_reader_title()
    }
    fn set_sub_reader_subtitle(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_subtitle(value);
    }
    fn get_sub_reader_subtitle(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>()
            .get_sub_reader_subtitle()
    }
    fn set_sub_reader_text(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_text(value);
    }
    fn get_sub_reader_text(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_reader_text()
    }
    fn set_sub_reader_status(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_status(value);
    }
    fn get_sub_reader_status(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>()
            .get_sub_reader_status()
    }
    fn set_sub_reader_is_media(&self, value: bool) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_is_media(value);
    }
    fn get_sub_reader_is_media(&self) -> bool {
        self.global::<crate::SubscriptionUi>()
            .get_sub_reader_is_media()
    }
    fn set_sub_reader_step(&self, value: i32) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_reader_step(value);
    }
    fn get_sub_reader_step(&self) -> i32 {
        self.global::<crate::SubscriptionUi>().get_sub_reader_step()
    }
    fn set_sub_url(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>().set_sub_url(value);
    }
    fn get_sub_url(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_url()
    }
    fn set_sub_name(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>().set_sub_name(value);
    }
    fn get_sub_name(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_name()
    }
    fn set_sub_group(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>().set_sub_group(value);
    }
    fn get_sub_group(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_group()
    }
    fn set_sub_kind_label(&self, value: slint::SharedString) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_kind_label(value);
    }
    fn get_sub_kind_label(&self) -> slint::SharedString {
        self.global::<crate::SubscriptionUi>().get_sub_kind_label()
    }
    fn set_sub_kind_index(&self, value: i32) {
        self.global::<crate::SubscriptionUi>()
            .set_sub_kind_index(value);
    }
    fn get_sub_kind_index(&self) -> i32 {
        self.global::<crate::SubscriptionUi>().get_sub_kind_index()
    }
    fn on_open_subscriptions<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_open_subscriptions(callback);
    }
    fn invoke_open_subscriptions(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_open_subscriptions();
    }
    fn on_close_subscriptions<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_close_subscriptions(callback);
    }
    fn invoke_close_subscriptions(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_close_subscriptions();
    }
    fn on_cycle_sub_kind<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_cycle_sub_kind(callback);
    }
    fn invoke_cycle_sub_kind(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_cycle_sub_kind();
    }
    fn on_add_subscription<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_add_subscription(callback);
    }
    fn invoke_add_subscription(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_add_subscription();
    }
    fn on_select_subscription_source<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_select_subscription_source(callback);
    }
    fn invoke_select_subscription_source(&self, arg0: i32) {
        self.global::<crate::SubscriptionUi>()
            .invoke_select_subscription_source(arg0);
    }
    fn on_refresh_subscription_source<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_refresh_subscription_source(callback);
    }
    fn invoke_refresh_subscription_source(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_refresh_subscription_source();
    }
    fn on_back_to_subscriptions<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_back_to_subscriptions(callback);
    }
    fn invoke_back_to_subscriptions(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_back_to_subscriptions();
    }
    fn on_open_subscription_article<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_open_subscription_article(callback);
    }
    fn invoke_open_subscription_article(&self, arg0: i32) {
        self.global::<crate::SubscriptionUi>()
            .invoke_open_subscription_article(arg0);
    }
    fn on_close_subscription_reader<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_close_subscription_reader(callback);
    }
    fn invoke_close_subscription_reader(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_close_subscription_reader();
    }
    fn on_sub_reader_prev<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_sub_reader_prev(callback);
    }
    fn invoke_sub_reader_prev(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_sub_reader_prev();
    }
    fn on_sub_reader_next<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_sub_reader_next(callback);
    }
    fn invoke_sub_reader_next(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_sub_reader_next();
    }
    fn on_sub_reader_save<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_sub_reader_save(callback);
    }
    fn invoke_sub_reader_save(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_sub_reader_save();
    }
    fn on_sub_reader_mark_read<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::SubscriptionUi>()
            .on_sub_reader_mark_read(callback);
    }
    fn invoke_sub_reader_mark_read(&self) {
        self.global::<crate::SubscriptionUi>()
            .invoke_sub_reader_mark_read();
    }
    fn set_home_stats(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_stats(value);
    }
    fn get_home_stats(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_stats()
    }
    fn set_home_error(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_error(value);
    }
    fn get_home_error(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_error()
    }
    fn set_home_recommendations(&self, value: slint::ModelRc<crate::HomeRecommendItem>) {
        self.global::<crate::HomeUi>()
            .set_home_recommendations(value);
    }
    fn get_home_recommendations(&self) -> slint::ModelRc<crate::HomeRecommendItem> {
        self.global::<crate::HomeUi>().get_home_recommendations()
    }
    fn set_home_source_label(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_source_label(value);
    }
    fn get_home_source_label(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_source_label()
    }
    fn set_home_recent(&self, value: slint::ModelRc<crate::HomeRecentItem>) {
        self.global::<crate::HomeUi>().set_home_recent(value);
    }
    fn get_home_recent(&self) -> slint::ModelRc<crate::HomeRecentItem> {
        self.global::<crate::HomeUi>().get_home_recent()
    }
    fn set_home_records(&self, value: slint::ModelRc<crate::HomeRecordItem>) {
        self.global::<crate::HomeUi>().set_home_records(value);
    }
    fn get_home_records(&self) -> slint::ModelRc<crate::HomeRecordItem> {
        self.global::<crate::HomeUi>().get_home_records()
    }
    fn on_open_home<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_open_home(callback);
    }
    fn invoke_open_home(&self) {
        self.global::<crate::HomeUi>().invoke_open_home();
    }
    fn on_close_home<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_close_home(callback);
    }
    fn invoke_close_home(&self) {
        self.global::<crate::HomeUi>().invoke_close_home();
    }
    fn on_open_home_book<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_open_home_book(callback);
    }
    fn invoke_open_home_book(&self, arg0: i32) {
        self.global::<crate::HomeUi>().invoke_open_home_book(arg0);
    }
    fn on_open_home_book_detail<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>()
            .on_open_home_book_detail(callback);
    }
    fn invoke_open_home_book_detail(&self, arg0: i32) {
        self.global::<crate::HomeUi>()
            .invoke_open_home_book_detail(arg0);
    }
    fn on_open_home_detail<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_open_home_detail(callback);
    }
    fn invoke_open_home_detail(&self, arg0: i32) {
        self.global::<crate::HomeUi>().invoke_open_home_detail(arg0);
    }
    fn on_refresh_home<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_refresh_home(callback);
    }
    fn invoke_refresh_home(&self) {
        self.global::<crate::HomeUi>().invoke_refresh_home();
    }
    fn on_cycle_home_source<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>()
            .on_cycle_home_source(callback);
    }
    fn invoke_cycle_home_source(&self) {
        self.global::<crate::HomeUi>().invoke_cycle_home_source();
    }
    fn set_home_stale(&self, value: bool) {
        self.global::<crate::HomeUi>().set_home_stale(value);
    }
    fn get_home_stale(&self) -> bool {
        self.global::<crate::HomeUi>().get_home_stale()
    }
    fn set_home_today(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_today(value);
    }
    fn get_home_today(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_today()
    }
    fn set_home_goal_summary(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_goal_summary(value);
    }
    fn get_home_goal_summary(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_goal_summary()
    }
    fn set_home_goal_progress(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>().set_home_goal_progress(value);
    }
    fn get_home_goal_progress(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_goal_progress()
    }
    fn set_home_goal_editing(&self, value: bool) {
        self.global::<crate::HomeUi>().set_home_goal_editing(value);
    }
    fn get_home_goal_editing(&self) -> bool {
        self.global::<crate::HomeUi>().get_home_goal_editing()
    }
    fn set_home_goal_input_minutes(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>()
            .set_home_goal_input_minutes(value);
    }
    fn get_home_goal_input_minutes(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_goal_input_minutes()
    }
    fn set_home_goal_input_words(&self, value: slint::SharedString) {
        self.global::<crate::HomeUi>()
            .set_home_goal_input_words(value);
    }
    fn get_home_goal_input_words(&self) -> slint::SharedString {
        self.global::<crate::HomeUi>().get_home_goal_input_words()
    }
    fn on_open_home_goal_editor<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>()
            .on_open_home_goal_editor(callback);
    }
    fn invoke_open_home_goal_editor(&self) {
        self.global::<crate::HomeUi>()
            .invoke_open_home_goal_editor();
    }
    fn on_cancel_home_goal_editor<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>()
            .on_cancel_home_goal_editor(callback);
    }
    fn invoke_cancel_home_goal_editor(&self) {
        self.global::<crate::HomeUi>()
            .invoke_cancel_home_goal_editor();
    }
    fn on_save_home_goal<F: Fn(slint::SharedString, slint::SharedString) + 'static>(
        &self,
        callback: F,
    ) {
        self.global::<crate::HomeUi>().on_save_home_goal(callback);
    }
    fn invoke_save_home_goal(&self, arg0: slint::SharedString, arg1: slint::SharedString) {
        self.global::<crate::HomeUi>()
            .invoke_save_home_goal(arg0, arg1);
    }
    fn on_clear_home_goal<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::HomeUi>().on_clear_home_goal(callback);
    }
    fn invoke_clear_home_goal(&self) {
        self.global::<crate::HomeUi>().invoke_clear_home_goal();
    }
    fn set_bookmark_items(&self, value: slint::ModelRc<crate::BookmarkItem>) {
        self.global::<crate::BookmarkUi>().set_bookmark_items(value);
    }
    fn get_bookmark_items(&self) -> slint::ModelRc<crate::BookmarkItem> {
        self.global::<crate::BookmarkUi>().get_bookmark_items()
    }
    fn set_bookmark_message(&self, value: slint::SharedString) {
        self.global::<crate::BookmarkUi>()
            .set_bookmark_message(value);
    }
    fn get_bookmark_message(&self) -> slint::SharedString {
        self.global::<crate::BookmarkUi>().get_bookmark_message()
    }
    fn set_bookmark_error(&self, value: slint::SharedString) {
        self.global::<crate::BookmarkUi>().set_bookmark_error(value);
    }
    fn get_bookmark_error(&self) -> slint::SharedString {
        self.global::<crate::BookmarkUi>().get_bookmark_error()
    }
    fn set_bookmarked_current(&self, value: bool) {
        self.global::<crate::BookmarkUi>()
            .set_bookmarked_current(value);
    }
    fn get_bookmarked_current(&self) -> bool {
        self.global::<crate::BookmarkUi>().get_bookmarked_current()
    }
    fn on_open_bookmarks<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::BookmarkUi>()
            .on_open_bookmarks(callback);
    }
    fn invoke_open_bookmarks(&self) {
        self.global::<crate::BookmarkUi>().invoke_open_bookmarks();
    }
    fn on_close_bookmarks<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::BookmarkUi>()
            .on_close_bookmarks(callback);
    }
    fn invoke_close_bookmarks(&self) {
        self.global::<crate::BookmarkUi>().invoke_close_bookmarks();
    }
    fn on_open_bookmark<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::BookmarkUi>()
            .on_open_bookmark(callback);
    }
    fn invoke_open_bookmark(&self, arg0: i32) {
        self.global::<crate::BookmarkUi>()
            .invoke_open_bookmark(arg0);
    }
    fn on_remove_bookmark<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::BookmarkUi>()
            .on_remove_bookmark(callback);
    }
    fn invoke_remove_bookmark(&self, arg0: i32) {
        self.global::<crate::BookmarkUi>()
            .invoke_remove_bookmark(arg0);
    }
    fn on_toggle_bookmark<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::BookmarkUi>()
            .on_toggle_bookmark(callback);
    }
    fn invoke_toggle_bookmark(&self) {
        self.global::<crate::BookmarkUi>().invoke_toggle_bookmark();
    }
    fn set_rule_items(&self, value: slint::ModelRc<crate::RuleItem>) {
        self.global::<crate::RuleUi>().set_rule_items(value);
    }
    fn get_rule_items(&self) -> slint::ModelRc<crate::RuleItem> {
        self.global::<crate::RuleUi>().get_rule_items()
    }
    fn set_rule_kind(&self, value: i32) {
        self.global::<crate::RuleUi>().set_rule_kind(value);
    }
    fn get_rule_kind(&self) -> i32 {
        self.global::<crate::RuleUi>().get_rule_kind()
    }
    fn set_rule_message(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_message(value);
    }
    fn get_rule_message(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_message()
    }
    fn set_rule_error(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_error(value);
    }
    fn get_rule_error(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_error()
    }
    fn set_show_rule_editor(&self, value: bool) {
        self.global::<crate::RuleUi>().set_show_rule_editor(value);
    }
    fn get_show_rule_editor(&self) -> bool {
        self.global::<crate::RuleUi>().get_show_rule_editor()
    }
    fn set_editing_rule_index(&self, value: i32) {
        self.global::<crate::RuleUi>().set_editing_rule_index(value);
    }
    fn get_editing_rule_index(&self) -> i32 {
        self.global::<crate::RuleUi>().get_editing_rule_index()
    }
    fn set_rule_name(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_name(value);
    }
    fn get_rule_name(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_name()
    }
    fn set_rule_group(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_group(value);
    }
    fn get_rule_group(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_group()
    }
    fn set_rule_pattern(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_pattern(value);
    }
    fn get_rule_pattern(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_pattern()
    }
    fn set_rule_replacement(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_replacement(value);
    }
    fn get_rule_replacement(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_replacement()
    }
    fn set_rule_is_regex(&self, value: bool) {
        self.global::<crate::RuleUi>().set_rule_is_regex(value);
    }
    fn get_rule_is_regex(&self) -> bool {
        self.global::<crate::RuleUi>().get_rule_is_regex()
    }
    fn set_rule_scope_title(&self, value: bool) {
        self.global::<crate::RuleUi>().set_rule_scope_title(value);
    }
    fn get_rule_scope_title(&self) -> bool {
        self.global::<crate::RuleUi>().get_rule_scope_title()
    }
    fn set_rule_scope_content(&self, value: bool) {
        self.global::<crate::RuleUi>().set_rule_scope_content(value);
    }
    fn get_rule_scope_content(&self) -> bool {
        self.global::<crate::RuleUi>().get_rule_scope_content()
    }
    fn set_rule_scope(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_scope(value);
    }
    fn get_rule_scope(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_scope()
    }
    fn set_rule_exclude_scope(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_exclude_scope(value);
    }
    fn get_rule_exclude_scope(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_exclude_scope()
    }
    fn set_rule_timeout(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_timeout(value);
    }
    fn get_rule_timeout(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_timeout()
    }
    fn set_rule_chapter(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_chapter(value);
    }
    fn get_rule_chapter(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_chapter()
    }
    fn set_rule_volume(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_volume(value);
    }
    fn get_rule_volume(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_volume()
    }
    fn set_rule_example(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_example(value);
    }
    fn get_rule_example(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_example()
    }
    fn set_rule_url(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_url(value);
    }
    fn get_rule_url(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_url()
    }
    fn set_rule_show(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_show(value);
    }
    fn get_rule_show(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_show()
    }
    fn set_rule_enabled(&self, value: bool) {
        self.global::<crate::RuleUi>().set_rule_enabled(value);
    }
    fn get_rule_enabled(&self) -> bool {
        self.global::<crate::RuleUi>().get_rule_enabled()
    }
    fn set_rule_order(&self, value: slint::SharedString) {
        self.global::<crate::RuleUi>().set_rule_order(value);
    }
    fn get_rule_order(&self) -> slint::SharedString {
        self.global::<crate::RuleUi>().get_rule_order()
    }
    fn on_open_rules<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_open_rules(callback);
    }
    fn invoke_open_rules(&self, arg0: i32) {
        self.global::<crate::RuleUi>().invoke_open_rules(arg0);
    }
    fn on_close_rules<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_close_rules(callback);
    }
    fn invoke_close_rules(&self) {
        self.global::<crate::RuleUi>().invoke_close_rules();
    }
    fn on_select_rule_kind<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_select_rule_kind(callback);
    }
    fn invoke_select_rule_kind(&self, arg0: i32) {
        self.global::<crate::RuleUi>().invoke_select_rule_kind(arg0);
    }
    fn on_new_rule<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_new_rule(callback);
    }
    fn invoke_new_rule(&self) {
        self.global::<crate::RuleUi>().invoke_new_rule();
    }
    fn on_edit_rule<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_edit_rule(callback);
    }
    fn invoke_edit_rule(&self, arg0: i32) {
        self.global::<crate::RuleUi>().invoke_edit_rule(arg0);
    }
    fn on_delete_rule<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_delete_rule(callback);
    }
    fn invoke_delete_rule(&self, arg0: i32) {
        self.global::<crate::RuleUi>().invoke_delete_rule(arg0);
    }
    fn on_toggle_rule<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_toggle_rule(callback);
    }
    fn invoke_toggle_rule(&self, arg0: i32) {
        self.global::<crate::RuleUi>().invoke_toggle_rule(arg0);
    }
    fn on_save_rule<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_save_rule(callback);
    }
    fn invoke_save_rule(&self) {
        self.global::<crate::RuleUi>().invoke_save_rule();
    }
    fn on_cancel_rule_edit<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>().on_cancel_rule_edit(callback);
    }
    fn invoke_cancel_rule_edit(&self) {
        self.global::<crate::RuleUi>().invoke_cancel_rule_edit();
    }
    fn on_toggle_rule_regex<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>()
            .on_toggle_rule_regex(callback);
    }
    fn invoke_toggle_rule_regex(&self) {
        self.global::<crate::RuleUi>().invoke_toggle_rule_regex();
    }
    fn on_toggle_rule_scope_title<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>()
            .on_toggle_rule_scope_title(callback);
    }
    fn invoke_toggle_rule_scope_title(&self) {
        self.global::<crate::RuleUi>()
            .invoke_toggle_rule_scope_title();
    }
    fn on_toggle_rule_scope_content<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>()
            .on_toggle_rule_scope_content(callback);
    }
    fn invoke_toggle_rule_scope_content(&self) {
        self.global::<crate::RuleUi>()
            .invoke_toggle_rule_scope_content();
    }
    fn on_toggle_rule_enabled<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::RuleUi>()
            .on_toggle_rule_enabled(callback);
    }
    fn invoke_toggle_rule_enabled(&self) {
        self.global::<crate::RuleUi>().invoke_toggle_rule_enabled();
    }
    fn set_maintenance_cache_message(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_message(value);
    }
    fn get_maintenance_cache_message(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_message()
    }
    fn set_maintenance_backup_message(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_backup_message(value);
    }
    fn get_maintenance_backup_message(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_backup_message()
    }
    fn set_maintenance_diagnostics_message(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_diagnostics_message(value);
    }
    fn get_maintenance_diagnostics_message(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_diagnostics_message()
    }
    fn set_maintenance_latest_backup(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_latest_backup(value);
    }
    fn get_maintenance_latest_backup(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_latest_backup()
    }
    fn set_maintenance_entry_notice(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_entry_notice(value);
    }
    fn get_maintenance_entry_notice(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_entry_notice()
    }
    fn set_maintenance_error(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_error(value);
    }
    fn get_maintenance_error(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_error()
    }
    fn set_maintenance_restore_confirming(&self, value: bool) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_restore_confirming(value);
    }
    fn get_maintenance_restore_confirming(&self) -> bool {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_restore_confirming()
    }
    fn set_maintenance_cache_rows(&self, value: slint::ModelRc<crate::CacheKindRow>) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_rows(value);
    }
    fn get_maintenance_cache_rows(&self) -> slint::ModelRc<crate::CacheKindRow> {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_rows()
    }
    fn set_maintenance_cache_summary(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_summary(value);
    }
    fn get_maintenance_cache_summary(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_summary()
    }
    fn set_maintenance_cache_error(&self, value: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_error(value);
    }
    fn get_maintenance_cache_error(&self) -> slint::SharedString {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_error()
    }
    fn set_maintenance_cache_has_overview(&self, value: bool) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_has_overview(value);
    }
    fn get_maintenance_cache_has_overview(&self) -> bool {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_has_overview()
    }
    fn set_maintenance_cache_empty(&self, value: bool) {
        self.global::<crate::MaintenanceUi>()
            .set_maintenance_cache_empty(value);
    }
    fn get_maintenance_cache_empty(&self) -> bool {
        self.global::<crate::MaintenanceUi>()
            .get_maintenance_cache_empty()
    }
    fn on_open_maintenance<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_open_maintenance(callback);
    }
    fn invoke_open_maintenance(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_open_maintenance();
    }
    fn on_close_maintenance<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_close_maintenance(callback);
    }
    fn invoke_close_maintenance(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_close_maintenance();
    }
    fn on_refresh_cache<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_refresh_cache(callback);
    }
    fn invoke_refresh_cache(&self) {
        self.global::<crate::MaintenanceUi>().invoke_refresh_cache();
    }
    fn on_request_clear_cache<F: Fn(slint::SharedString) + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_request_clear_cache(callback);
    }
    fn invoke_request_clear_cache(&self, arg0: slint::SharedString) {
        self.global::<crate::MaintenanceUi>()
            .invoke_request_clear_cache(arg0);
    }
    fn on_request_clear_all_cache<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_request_clear_all_cache(callback);
    }
    fn invoke_request_clear_all_cache(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_request_clear_all_cache();
    }
    fn on_clear_chapter_cache<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_clear_chapter_cache(callback);
    }
    fn invoke_clear_chapter_cache(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_clear_chapter_cache();
    }
    fn on_export_backup<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_export_backup(callback);
    }
    fn invoke_export_backup(&self) {
        self.global::<crate::MaintenanceUi>().invoke_export_backup();
    }
    fn on_export_diagnostics<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_export_diagnostics(callback);
    }
    fn invoke_export_diagnostics(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_export_diagnostics();
    }
    fn on_restore_backup<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_restore_backup(callback);
    }
    fn invoke_restore_backup(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_restore_backup();
    }
    fn on_cancel_restore<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_cancel_restore(callback);
    }
    fn invoke_cancel_restore(&self) {
        self.global::<crate::MaintenanceUi>()
            .invoke_cancel_restore();
    }
    fn on_open_maintenance_entry<F: Fn(i32) + 'static>(&self, callback: F) {
        self.global::<crate::MaintenanceUi>()
            .on_open_maintenance_entry(callback);
    }
    fn invoke_open_maintenance_entry(&self, arg0: i32) {
        self.global::<crate::MaintenanceUi>()
            .invoke_open_maintenance_entry(arg0);
    }
    fn set_confirm_visible(&self, value: bool) {
        self.global::<crate::ConfirmUi>().set_confirm_visible(value);
    }
    fn get_confirm_visible(&self) -> bool {
        self.global::<crate::ConfirmUi>().get_confirm_visible()
    }
    fn set_confirm_title(&self, value: slint::SharedString) {
        self.global::<crate::ConfirmUi>().set_confirm_title(value);
    }
    fn get_confirm_title(&self) -> slint::SharedString {
        self.global::<crate::ConfirmUi>().get_confirm_title()
    }
    fn set_confirm_message(&self, value: slint::SharedString) {
        self.global::<crate::ConfirmUi>().set_confirm_message(value);
    }
    fn get_confirm_message(&self) -> slint::SharedString {
        self.global::<crate::ConfirmUi>().get_confirm_message()
    }
    fn set_confirm_label(&self, value: slint::SharedString) {
        self.global::<crate::ConfirmUi>().set_confirm_label(value);
    }
    fn get_confirm_label(&self) -> slint::SharedString {
        self.global::<crate::ConfirmUi>().get_confirm_label()
    }
    fn set_confirm_cancel_label(&self, value: slint::SharedString) {
        self.global::<crate::ConfirmUi>()
            .set_confirm_cancel_label(value);
    }
    fn get_confirm_cancel_label(&self) -> slint::SharedString {
        self.global::<crate::ConfirmUi>().get_confirm_cancel_label()
    }
    fn set_confirm_danger(&self, value: bool) {
        self.global::<crate::ConfirmUi>().set_confirm_danger(value);
    }
    fn get_confirm_danger(&self) -> bool {
        self.global::<crate::ConfirmUi>().get_confirm_danger()
    }
    fn on_confirm_accept<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ConfirmUi>()
            .on_confirm_accept(callback);
    }
    fn invoke_confirm_accept(&self) {
        self.global::<crate::ConfirmUi>().invoke_confirm_accept();
    }
    fn on_confirm_cancel<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ConfirmUi>()
            .on_confirm_cancel(callback);
    }
    fn invoke_confirm_cancel(&self) {
        self.global::<crate::ConfirmUi>().invoke_confirm_cancel();
    }
    fn set_reader_page_image(&self, value: slint::Image) {
        self.global::<crate::ReaderUi>()
            .set_reader_page_image(value);
    }
    fn set_reader_cells(&self, value: slint::ModelRc<crate::ReaderCharCell>) {
        self.global::<crate::ReaderUi>().set_reader_cells(value);
    }
    fn set_reader_selection_active(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_active(value);
    }
    fn get_reader_selection_active(&self) -> bool {
        self.global::<crate::ReaderUi>()
            .get_reader_selection_active()
    }
    fn set_reader_selection_start(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_start(value);
    }
    fn set_reader_selection_end(&self, value: i32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_end(value);
    }
    fn set_reader_selection_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_text(value);
    }
    fn set_reader_selection_rect_x(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_rect_x(value);
    }
    fn set_reader_selection_rect_y(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_rect_y(value);
    }
    fn set_reader_selection_rect_w(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_rect_w(value);
    }
    fn set_reader_selection_rect_h(&self, value: f32) {
        self.global::<crate::ReaderUi>()
            .set_reader_selection_rect_h(value);
    }
    fn set_reader_dictionary_open(&self, value: bool) {
        self.global::<crate::ReaderUi>()
            .set_reader_dictionary_open(value);
    }
    fn get_reader_dictionary_open(&self) -> bool {
        self.global::<crate::ReaderUi>()
            .get_reader_dictionary_open()
    }
    fn set_dictionary_query(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_dictionary_query(value);
    }
    fn set_dictionary_status(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_status(value);
    }
    fn set_dictionary_title(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>().set_dictionary_title(value);
    }
    fn set_dictionary_definition(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_definition(value);
    }
    fn set_dictionary_rule_name(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_rule_name(value);
    }
    fn set_dictionary_source(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_source(value);
    }
    fn set_dictionary_error_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_error_text(value);
    }
    fn set_dictionary_attempted_text(&self, value: slint::SharedString) {
        self.global::<crate::ReaderUi>()
            .set_dictionary_attempted_text(value);
    }
    fn on_reader_long_press<F: Fn(f32, f32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_long_press(callback);
    }
    fn invoke_reader_long_press(&self, arg0: f32, arg1: f32) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_long_press(arg0, arg1);
    }
    fn on_reader_select_extend<F: Fn(f32, f32) + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_select_extend(callback);
    }
    fn invoke_reader_select_extend(&self, arg0: f32, arg1: f32) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_select_extend(arg0, arg1);
    }
    fn on_reader_clear_selection<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_clear_selection(callback);
    }
    fn invoke_reader_clear_selection(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_clear_selection();
    }
    fn on_reader_copy_done<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_copy_done(callback);
    }
    fn invoke_reader_copy_done(&self) {
        self.global::<crate::ReaderUi>().invoke_reader_copy_done();
    }
    fn on_reader_lookup_selection<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_lookup_selection(callback);
    }
    fn invoke_reader_lookup_selection(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_lookup_selection();
    }
    fn on_reader_dictionary_close<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_dictionary_close(callback);
    }
    fn invoke_reader_dictionary_close(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_dictionary_close();
    }
    fn on_reader_dictionary_retry<F: Fn() + 'static>(&self, callback: F) {
        self.global::<crate::ReaderUi>()
            .on_reader_dictionary_retry(callback);
    }
    fn invoke_reader_dictionary_retry(&self) {
        self.global::<crate::ReaderUi>()
            .invoke_reader_dictionary_retry();
    }
}
