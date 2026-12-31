use super::*;
use xy_reader_app::SearchState;

fn search_state_code(state: &SearchState) -> &'static str {
    match state {
        SearchState::Idle => "idle",
        SearchState::Loading => "loading",
        SearchState::Streaming { .. } => "streaming",
        SearchState::Draining { .. } => "draining",
        SearchState::Paused { .. } => "paused",
        SearchState::Stopped { .. } => "stopped",
        SearchState::Ready(_) => "ready",
        SearchState::Partial { .. } => "partial",
        SearchState::Empty => "empty",
        SearchState::Error(_) => "error",
    }
}

#[test]
fn normalize_search_query_trims_and_rejects_blank() {
    assert_eq!(normalize_search_query("  "), None);
    assert_eq!(normalize_search_query("\t\n"), None);
    assert_eq!(normalize_search_query("  苍穹  "), Some("苍穹".into()));
}

#[test]
fn search_state_code_maps_all_search_states() {
    assert_eq!(search_state_code(&SearchState::Idle), "idle");
    assert_eq!(search_state_code(&SearchState::Loading), "loading");
    assert_eq!(
        search_state_code(&SearchState::Streaming {
            items: Vec::new(),
            completed_sources: 0,
            total_sources: 2,
        }),
        "streaming"
    );
    assert_eq!(
        search_state_code(&SearchState::Draining {
            items: Vec::new(),
            snapshot: Default::default(),
        }),
        "draining"
    );
    assert_eq!(
        search_state_code(&SearchState::Paused {
            items: Vec::new(),
            snapshot: Default::default(),
        }),
        "paused"
    );
    assert_eq!(
        search_state_code(&SearchState::Stopped {
            items: Vec::new(),
            snapshot: Default::default(),
        }),
        "stopped"
    );
    assert_eq!(search_state_code(&SearchState::Ready(Vec::new())), "ready");
    assert_eq!(
        search_state_code(&SearchState::Partial {
            items: Vec::new(),
            failures: Vec::new(),
        }),
        "partial"
    );
    assert_eq!(search_state_code(&SearchState::Empty), "empty");
    assert_eq!(
        search_state_code(&SearchState::Error("搜索失败：请稍后重试".into())),
        "error"
    );
}
