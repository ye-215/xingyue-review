//! 订阅源添加成功后的选择/筛选/关闭弹窗收尾（GAP-015，从 subscription.rs 拆出控制行数）。
use crate::navigation::Route;
use crate::*;

pub(crate) fn finish_add_subscription(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_url: &str,
    outcome: xy_reader_app::SubscriptionSourceWriteOutcome,
) {
    window.set_sub_url("".into());
    window.set_sub_name("".into());
    window.set_sub_group("".into());
    let ui = super::subscription::sub_ui(window);
    ui.set_sub_add_open(false);
    {
        let mut borrowed = state.borrow_mut();
        borrowed.sub_source_filter = 0;
    }
    let candidate = {
        let borrowed = state.borrow();
        match borrowed.host.subscription().sources_state() {
            SubscriptionSourcesState::Ready(sources) => sources
                .iter()
                .find(|source| source.source_url.trim() == source_url.trim())
                .map(|source| (source.id.clone(), source.name.clone())),
            _ => None,
        }
    };
    if let Some((source_id, source_name)) = candidate {
        let wide = state.borrow().layout_class.code() >= 2;
        {
            let mut borrowed = state.borrow_mut();
            borrowed.host.subscription_mut().load_articles(&source_id);
            borrowed.sub_active_source_name = source_name.clone();
            borrowed.sub_active_category = "全部".to_string();
            borrowed.sub_resource_limit = super::subscription::SUB_PAGE_SIZE;
            borrowed.sub_active_article_id = None;
            borrowed.sub_has_articles = true;
            borrowed.sub_has_reader = false;
            if wide {
                borrowed
                    .routes
                    .replace_all(vec![Route::Shelf, Route::SubscriptionSources]);
            } else if borrowed.routes.current() == Route::SubscriptionSources {
                borrowed.routes.push(Route::SubscriptionArticles);
            } else {
                borrowed.routes.replace_all(vec![
                    Route::Shelf,
                    Route::SubscriptionSources,
                    Route::SubscriptionArticles,
                ]);
            }
        }
        ui.set_sub_active_source(source_name.into());
    }
    super::subscription::refresh_subscription_sources(state, window);
    super::subscription::refresh_subscription_articles(state, window);
    sync_route_projection(state, window);
    window.set_sub_message(
        match outcome {
            xy_reader_app::SubscriptionSourceWriteOutcome::Created => "订阅源已添加",
            xy_reader_app::SubscriptionSourceWriteOutcome::Updated => "订阅源已更新",
        }
        .into(),
    );
}
