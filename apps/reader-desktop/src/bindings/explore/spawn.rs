use super::*;

pub(super) fn spawn_categories_load(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: String,
    force_refresh: bool,
) {
    let repo = state.borrow().host.explore().repository();
    let token = {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.explore_categories)
    };
    let src_job = source_id.clone();
    let source_error = source_id.clone();
    let job_repo = repo.clone();
    let spawned = state.borrow().tasks.spawn(
        move || job_repo.load_categories(&src_job, force_refresh),
        move |result: Result<Vec<ExploreCategory>, ReadingError>,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            if state.borrow().generations.explore_categories != token {
                return;
            }
            let auto = {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .host
                    .explore_mut()
                    .finish_categories(&source_id, result)
            };
            if let Some(category_key) = auto {
                spawn_books_load(
                    state,
                    window,
                    source_id.clone(),
                    category_key,
                    1,
                    false,
                    false,
                );
            }
            apply_explore_state(state, window);
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        borrowed.host.explore_mut().finish_categories(
            &source_error,
            Err(ReadingError::InvalidInput(
                "后台任务繁忙，请稍后重试".into(),
            )),
        );
        drop(borrowed);
        apply_explore_state(state, window);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_books_load(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: String,
    category_key: String,
    page: u32,
    append: bool,
    force_refresh: bool,
) {
    let repo = state.borrow().host.explore().repository();
    let token = {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.explore_books)
    };
    let src_job = source_id.clone();
    let cat_job = category_key.clone();
    let source_error = source_id.clone();
    let category_error = category_key.clone();
    let spawned = state.borrow().tasks.spawn(
        move || repo.load_books(&src_job, &cat_job, page, EXPLORE_PAGE_SIZE, force_refresh),
        move |result: Result<ExploreBookPage, ReadingError>,
              state: &Rc<RefCell<AppState>>,
              window: &ReaderSliceWindow| {
            if state.borrow().generations.explore_books != token {
                return;
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed.host.explore_mut().finish_books(
                    &source_id,
                    &category_key,
                    page,
                    append,
                    result,
                );
            }
            apply_explore_state(state, window);
        },
    );
    if !spawned {
        let mut borrowed = state.borrow_mut();
        borrowed.host.explore_mut().finish_books(
            &source_error,
            &category_error,
            page,
            append,
            Err(ReadingError::InvalidInput(
                "后台任务繁忙，请稍后重试".into(),
            )),
        );
        drop(borrowed);
        apply_explore_state(state, window);
    }
}

pub(super) fn begin_source_selection(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    source_id: &str,
) {
    let (need_categories, cached_first) = {
        let mut borrowed = state.borrow_mut();
        // 换源时作废旧书单加载结果，并按契约把发现视图复位为列表（grid-view=false）。
        borrowed.explore_grid_view = false;
        RequestGenerations::next(&mut borrowed.generations.explore_books);
        borrowed.host.explore_mut().begin_select_source(source_id)
    };
    if need_categories {
        spawn_categories_load(state, window, source_id.to_string(), false);
    } else if let Some(category_key) = cached_first {
        spawn_books_load(
            state,
            window,
            source_id.to_string(),
            category_key,
            1,
            false,
            false,
        );
    }
    apply_explore_state(state, window);
}
