//! 封面调度与展示面刷新（XY-PLAN-023 CHAIN-02）：从 `shelf_covers.rs` 拆出，
//! 只负责 Pending 调度、完成后回填内存与按当前路由刷新可见封面槽位，不触网重载整页。

use std::rc::Rc;

use slint::Model;

use crate::navigation::Route;
use crate::*;

use super::shelf_covers::{cover_version_key, CoverEntry};
use crate::composition::cover_jobs::{prepare_cover_job, CoverJobResult};

/// 封面后台并发上限（桌面 4 / 低配 2，与 UI 后台工作线程数一致），避免一屏 Pending 一次占满后台池。
fn cover_concurrency_limit() -> usize {
    if crate::async_tasks::low_memory_tier_enabled() {
        2
    } else {
        4
    }
}

/// 把 Pending 封面提交到后台探测/下载；受 cover_inflight 限额控制，完成后回填并继续调度下一批。
pub(crate) fn schedule_pending_covers(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (keys, http, cache_dir, registry, now_ms) = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.host.appearance().show_covers() {
            return;
        }
        let limit = cover_concurrency_limit();
        let available = limit.saturating_sub(borrowed.cover_inflight);
        if available == 0 {
            return;
        }
        let pending = borrowed.cover_cache.take_pending_limited(available);
        if pending.is_empty() {
            return;
        }
        borrowed.cover_inflight += pending.len();
        (
            pending,
            borrowed.cover_http.clone(),
            borrowed.cover_cache_dir.clone(),
            borrowed.host.image_cache_registry(),
            borrowed.host.now_ms(),
        )
    };
    for key in keys {
        let job_key = key.clone();
        let job_http = http.clone();
        let job_dir = cache_dir.clone();
        let job_registry = registry.clone();
        let spawned = state.borrow().tasks.spawn(
            move || prepare_cover_job(&job_http, &job_dir, &job_key, job_registry, now_ms),
            |result, state, window| finish_cover_probe(result, state, window),
        );
        if !spawned {
            finish_cover_probe(
                CoverJobResult {
                    key,
                    abs_path: None,
                    relative_path: None,
                    ok: false,
                    category: "task_unavailable",
                    fingerprint: None,
                    decoded: None,
                },
                state,
                window,
            );
        }
    }
}

fn finish_cover_probe(
    result: CoverJobResult,
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.cover_inflight = borrowed.cover_inflight.saturating_sub(1);
    }
    // 关闭显示封面后不保留结果，下次开启重新探测；不产生无意义解码/缓存。
    let show_covers = state.borrow().host.appearance().show_covers();
    if !show_covers {
        let mut borrowed = state.borrow_mut();
        borrowed.cover_cache.remove(&result.key);
        if let Some(versioned) = borrowed.cover_versions.remove(&result.key) {
            borrowed.cover_cache.remove(&versioned);
        }
        schedule_pending_covers(state, window);
        return;
    }
    let entry = if result.ok {
        match result.decoded.map(slint::Image::from_rgba8) {
            Some(image) => {
                if let Some(fingerprint) = result.fingerprint {
                    let versioned = cover_version_key(&result.key, fingerprint);
                    {
                        let mut borrowed = state.borrow_mut();
                        borrowed.cover_cache.remove(&result.key);
                        borrowed
                            .cover_versions
                            .insert(result.key.clone(), versioned.clone());
                        borrowed
                            .cover_cache
                            .insert(versioned, CoverEntry::Loaded(image));
                    }
                    // 先释放 RefCell 可变借用，再刷新展示面；避免返回表达式期间守卫仍存活导致二次借用 panic。
                    refresh_current_cover_surface(state, window);
                    schedule_pending_covers(state, window);
                    return;
                }
                CoverEntry::Loaded(image)
            }
            None => CoverEntry::Missing(std::time::Instant::now()),
        }
    } else {
        if result.category.starts_with("network")
            || matches!(
                result.category,
                "timeout" | "connect_timeout" | "dns" | "tls" | "challenge" | "http_status"
            )
        {
            let mut state_ref = state.borrow_mut();
            state_ref.record_network_failure(
                "封面下载",
                result.key.split('/').nth(2).unwrap_or("远程封面"),
                result.category,
                0,
            );
        }
        CoverEntry::Missing(std::time::Instant::now())
    };
    {
        let mut borrowed = state.borrow_mut();
        if !matches!(entry, CoverEntry::Loaded(_)) {
            if let Some(versioned) = borrowed.cover_versions.remove(&result.key) {
                borrowed.cover_cache.remove(&versioned);
            }
        }
        borrowed.cover_cache.insert(result.key, entry);
    }
    refresh_current_cover_surface(state, window);
    schedule_pending_covers(state, window);
}

/// 按当前路由刷新可见封面展示面：只重投影内存模型，不重新联网；
/// 新投影产生的 Pending 项继续交给后台队列处理。
pub(crate) fn refresh_current_cover_surface(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let route = state.borrow().routes.current();
    match route {
        Route::Shelf => {
            // XY-SPEC-003 v2.3：书架改为行模型后，封面到达只原位更新对应行内条目的 cover-image，
            // 不重建外层行模型；Slint Image 相等判断按缓冲区指针/缓存键进行，未变化的图不触发行更新。
            let mut borrowed = state.borrow_mut();
            let show_covers = borrowed.host.appearance().show_covers();
            let model = window.global::<ShelfUi>().get_shelf_book_rows();
            let mut fallback = true;
            if let Some(rows) = model
                .as_any()
                .downcast_ref::<slint::VecModel<ShelfBookRow>>()
            {
                fallback = false;
                for row_index in 0..rows.row_count() {
                    let Some(row) = rows.row_data(row_index) else {
                        continue;
                    };
                    let Some(items) = row
                        .items
                        .as_any()
                        .downcast_ref::<slint::VecModel<ShelfBookItem>>()
                    else {
                        fallback = true;
                        break;
                    };
                    for item_index in 0..items.row_count() {
                        let Some(mut item) = items.row_data(item_index) else {
                            continue;
                        };
                        let image = shelf_covers::cover_image(
                            &mut borrowed,
                            item.cover_url.as_str(),
                            show_covers,
                        );
                        if image != item.cover_image {
                            item.cover_image = image;
                            items.set_row_data(item_index, item);
                        }
                    }
                }
            }
            if fallback {
                let query = window.get_shelf_query().to_string();
                drop(borrowed);
                refresh_shelf_view(state, window, &query);
            }
        }
        Route::Discover | Route::ExploreBooks => {
            crate::bindings::explore::apply_explore_state(state, window);
        }
        Route::SubscriptionSources
        | Route::SubscriptionArticles
        | Route::SubscriptionResource
        | Route::SubscriptionStage => {
            crate::bindings::subscription::refresh_subscription_cover_surface(state, window);
        }
        _ => {}
    }
    // 搜索宽屏详情浮层与独立详情页共用 detail-cover-* 属性。
    if !window.get_detail_title().is_empty() {
        let mut borrowed = state.borrow_mut();
        crate::bindings::book_detail::project_detail_cover(&mut borrowed, window);
    }
    schedule_pending_covers(state, window);
}

/// 清理 Image 缓存成功后同步失效内存封面，避免当前页面继续显示旧图。
pub(crate) fn invalidate_cover_memory(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.cover_cache.clear();
        borrowed.cover_versions.clear();
    }
    refresh_current_cover_surface(state, window);
}
