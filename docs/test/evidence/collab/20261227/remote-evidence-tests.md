# 测试与格式检查证据（remote）

## cargo fmt --check（根与 slice）

复现命令：`cargo fmt --check ; (cd apps/reader-slice && cargo fmt --check)`

```text
(无输出，rc=0)
```

## xy-local 独立测试

复现命令：`cargo test -p xy-local`

```text
    Updating crates.io index
warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://index.crates.io/3/z/zip` (43.139.79.195), got 502
body:

warning: spurious network error (2 tries remaining): failed to get successful HTTP response from `https://index.crates.io/3/z/zip` (43.139.79.195), got 502
body:

warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://index.crates.io/to/we/tower` (43.139.79.195), got 502
body:

warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://index.crates.io/pu/bl/publicsuffix` (43.139.79.195), got 502
body:

warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://index.crates.io/un/ic/unicode-segmentation` (43.139.79.195), got 502
body:

warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://index.crates.io/wi/nd/windows_x86_64_gnullvm` (43.139.79.195), got 502
body:

 Downloading crates ...
  Downloaded cfg-if v1.0.5
  Downloaded sha2 v0.10.9
  Downloaded digest v0.10.7
  Downloaded version_check v0.9.5
  Downloaded generic-array v0.14.7
  Downloaded rustversion v1.0.23
  Downloaded scopeguard v1.2.0
  Downloaded cpufeatures v0.2.17
  Downloaded crypto-common v0.1.7
  Downloaded multiversion_no_op v1.0.0
  Downloaded block-buffer v0.10.4
  Downloaded unicode-ident v1.0.27
  Downloaded serde_derive v1.0.230
  Downloaded zmij v1.0.23
  Downloaded typenum v1.20.1
  Downloaded quote v1.0.47
  Downloaded core_detect v1.0.0
  Downloaded serde_core v1.0.230
  Downloaded regex v1.13.2
  Downloaded memchr v2.8.4
  Downloaded simdutf8 v0.1.5
  Downloaded serde_json v1.0.157
  Downloaded proc-macro2 v1.0.107
  Downloaded serde v1.0.230
  Downloaded syn v3.0.10
  Downloaded encoding_rs v0.8.44
  Downloaded regex-syntax v0.8.12
  Downloaded itoa v1.0.19
  Downloaded aho-corasick v1.1.5
warning: spurious network error (3 tries remaining): failed to get successful HTTP response from `https://static.crates.io/crates/regex-automata/0.4.19/download` (43.139.79.195), got 502
body:

  Downloaded regex-automata v0.4.19
   Compiling proc-macro2 v1.0.107
   Compiling version_check v0.9.5
   Compiling rustversion v1.0.23
   Compiling quote v1.0.47
   Compiling generic-array v0.14.7
   Compiling unicode-ident v1.0.27
   Compiling typenum v1.20.1
   Compiling serde_core v1.0.230
   Compiling memchr v2.8.4
   Compiling encoding_rs v0.8.44
   Compiling aho-corasick v1.1.5
   Compiling syn v3.0.10
   Compiling serde v1.0.230
   Compiling regex-syntax v0.8.12
   Compiling cfg-if v1.0.5
   Compiling zmij v1.0.23
   Compiling regex-automata v0.4.19
   Compiling serde_derive v1.0.230
   Compiling block-buffer v0.10.4
   Compiling crypto-common v0.1.7
   Compiling simdutf8 v0.1.5
   Compiling scopeguard v1.2.0
   Compiling multiversion_no_op v1.0.0
   Compiling serde_json v1.0.157
   Compiling core_detect v1.0.0
   Compiling digest v0.10.7
   Compiling itoa v1.0.19
   Compiling cpufeatures v0.2.17
   Compiling sha2 v0.10.9
   Compiling regex v1.13.2
   Compiling xy-local v0.0.1 (/workspace/xingyue-review/crates/xy-local)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3m 17s
     Running unittests src/lib.rs (target/debug/deps/xy_local-51a90ddac66a85c7)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/local_api.rs (target/debug/deps/local_api-d3e8302d761f1655)

running 6 tests
test epub_parser_keeps_interface_but_is_not_implemented ... ok
test invalid_custom_rule_returns_error_instead_of_panicking ... ok
test unknown_extension_is_unsupported ... ok
test txt_parser_open_and_typed_index ... ok
test streaming_index_reads_same_chapters_as_memory_for_utf8_sample ... ok
test custom_rule_is_applied_and_empty_rule_means_builtin_only ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/streaming_large.rs (target/debug/deps/streaming_large-cbc69d523ff2f282)

running 7 tests
test large_100mb_txt_streaming_index_within_3s_and_on_demand_read ... ok
test read_txt_range_rejects_invalid_or_out_of_bounds_ranges ... ok
test empty_and_single_line_files_are_handled ... ok
test heading_crossing_chunk_boundary_is_detected ... ok
test streaming_small_utf8_bom_offsets_include_bom ... ok
test overlong_line_is_skipped_without_breaking_streaming_index ... ok
test streaming_rejects_non_utf8_large_file ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.51s

     Running tests/txt_golden.rs (target/debug/deps/txt_golden-6518455b2836980e)

running 2 tests
test golden_manifest_large_case_is_present_in_manifest ... ok
test golden_txt_small_decode_hash_and_chapters ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

   Doc-tests xy_local

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## apps/reader-slice 测试

复现命令：`cd apps/reader-slice && cargo test`

- 代理 502 / 限速重试告警条数：11（cargo 自动重试后成功，未影响结果）

```text
running 26 tests
test async_tasks::tests::request_generations_advance_independently_and_skip_zero ... ok
test bindings::book_switch::tests::source_line_shows_live_verify_states ... ok
test bindings::fonts::live_network_tests::live_download_builtin_font_through_net_transport ... ignored, live network: downloads official Source Han Serif (~11 MiB) + OFL license
test layout::tests::breakpoints_match_design_doc ... ok
test bindings::font_catalog::tests::progress_and_imported_font_status_are_projected_from_backend ... ok
test bindings::font_catalog::tests::fallback_catalog_has_fixed_order_and_complete_builtin_metadata ... ok
test layout::tests::reader_viewport_caps_desktop_content_width ... ok
test navigation::tests::discover_explore_books_reconciles_to_wide_pane ... ok
test navigation::tests::page_ids_are_unique_for_existing_routes ... ok
test navigation::tests::search_detail_reconciles_with_origin ... ok
test navigation::tests::stack_forward_preserves_remaining_targets ... ok
test navigation::tests::stack_tracks_reader_and_back_to_shelf ... ok
test navigation::tests::subscription_reconciles_both_directions ... ok
test navigation::tests::top_destination_has_no_unmapped_page ... ok
test reader_render::tests::phase6_page_turn_and_selection_drag_bench ... ignored, P015 Phase 6 性能基准，手动按阶段运行
test reader_page::tests::selection_text_and_rect_cover_range_across_lines ... ok
test reader_page::tests::geometry_uses_real_scene_coordinates_and_skips_synthetic_title ... ok
test shell::overlay::tests::closes_top_overlay_first ... ok
test shell::overlay::tests::confirm_is_highest_priority ... ok
test shell::overlay::tests::dismiss_priority_matches_design_order ... ok
test shell::overlay::tests::pushing_existing_overlay_does_not_duplicate ... ok
test shell::overlay::tests::reader_dictionary_sits_between_settings_and_more ... ok
test shell::overlay::tests::reader_font_closes_before_settings_and_settings_cleans_child ... ok
test async_tasks::tests::worker_runs_job_and_queues_callback_for_ui_drain ... ok
test reader_render::tests::renders_current_page_from_layout_snapshot ... ok
test reader_render::tests::scroll_viewport_renders_tiles_from_continuous_layout ... ok
test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.96s
```
