use std::cell::RefCell;
use std::rc::Rc;

use crate::app_state::AppState;
use crate::bindings::{
    apply_book_switch_snapshot, fill_switch_enrichment, refresh_search_projection,
};
use crate::search_lane::{SearchLaneEvent, SearchLaneKind};
use crate::*;

pub(crate) fn apply_search_lane_events(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    batch: Vec<(SearchLaneKind, u64, SearchLaneEvent)>,
) {
    let mut borrowed = state.borrow_mut();
    let search_gen = borrowed.generations.search;
    let switch_gen = borrowed.generations.switch_candidates;
    let mut search_changed = false;
    let mut switch_changed = false;
    for (kind, generation, event) in batch {
        match kind {
            SearchLaneKind::Search => {
                if generation != search_gen {
                    continue;
                }
                match event {
                    SearchLaneEvent::Event(event) => {
                        borrowed.host.search_mut().apply_search_event(event);
                        search_changed = true;
                    }
                    SearchLaneEvent::Failed(error) => {
                        borrowed.host.search_mut().apply_search_error(error);
                        borrowed.search_started_at = None;
                        search_changed = true;
                    }
                    SearchLaneEvent::SwitchEvent(_) => {}
                }
            }
            SearchLaneKind::Switch => {
                if generation != switch_gen {
                    continue;
                }
                match event {
                    SearchLaneEvent::SwitchEvent(event) => {
                        borrowed
                            .host
                            .book_switch_mut()
                            .apply_switch_search_event(event);
                        switch_changed = true;
                    }
                    SearchLaneEvent::Failed(error) => {
                        borrowed
                            .host
                            .book_switch_mut()
                            .apply_switch_search_error(error);
                        switch_changed = true;
                    }
                    SearchLaneEvent::Event(_) => {}
                }
            }
        }
    }
    if search_changed {
        refresh_search_projection(&mut borrowed, window);
    }
    if switch_changed {
        let query = window.get_switch_query().to_string();
        let snapshot = borrowed.host.book_switch().snapshot();
        apply_book_switch_snapshot(state, window, &snapshot, &query);
    }
    drop(borrowed);
    if search_changed {
        sync_route_projection(state, window);
    }
    if switch_changed {
        fill_switch_enrichment(state);
    }
}
