//! 阅读页当前章搜索：后台扫描 + 请求代次 + 正文 Arc 缓存（OBS-049）。
//!
//! 只扫描当前章真实正文，不跨章、不落库；输入变化立即作废旧代次结果。
//! 后台线程完成字符匹配与片段截取，UI 线程只做页标签投影与控件回填。

use std::sync::Arc;

use crate::app_state::ReaderSearchHit;
use crate::async_tasks::RequestGenerations;
use crate::*;

fn lower_char(ch: char) -> char {
    ch.to_lowercase().next().unwrap_or(ch)
}

/// 字符层面大小写无关匹配，返回命中总数与最多 `limit` 条（字符偏移 + 上下文片段）。
pub(crate) fn find_text_hits(
    text: &str,
    query: &str,
    limit: usize,
) -> (usize, Vec<(usize, String)>) {
    let hay: Vec<char> = text.chars().collect();
    let needle: Vec<char> = query.chars().map(lower_char).collect();
    if needle.is_empty() {
        return (0, Vec::new());
    }
    let hay_lower: Vec<char> = hay.iter().map(|&ch| lower_char(ch)).collect();
    let mut hits = Vec::new();
    let mut total = 0usize;
    let mut index = 0usize;
    while index + needle.len() <= hay.len() {
        if hay_lower[index..index + needle.len()] == needle[..] {
            total += 1;
            if hits.len() < limit {
                hits.push((index, build_search_snippet(&hay, index, needle.len())));
            }
            index += needle.len();
        } else {
            index += 1;
        }
    }
    (total, hits)
}

fn build_search_snippet(hay: &[char], start: usize, len: usize) -> String {
    let from = start.saturating_sub(24);
    let to = (start + len + 36).min(hay.len());
    let mut snippet = String::new();
    if from > 0 {
        snippet.push('…');
    }
    for &ch in &hay[from..to] {
        let ch = if ch.is_whitespace() { ' ' } else { ch };
        if ch == ' ' && snippet.ends_with(' ') {
            continue;
        }
        snippet.push(ch);
    }
    if to < hay.len() {
        snippet.push('…');
    }
    snippet.trim().to_string()
}

struct SearchJob {
    token: u64,
    book_id: String,
    chapter_id: String,
    chapter_index: i64,
    chapter_title: String,
    text: Arc<str>,
    query: String,
}

fn project_hits(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    job: &SearchJob,
    total: usize,
    raw: Vec<(usize, String)>,
) {
    let hits: Vec<ReaderSearchHit> = {
        let borrowed = state.borrow();
        let page_of = |char_index: usize| {
            borrowed
                .host
                .reader()
                .layout()
                .map(|layout| layout.page_for_offset(char_index as i64))
                .unwrap_or(0)
        };
        raw.into_iter()
            .map(|(char_index, snippet)| ReaderSearchHit {
                chapter_index: job.chapter_index,
                chapter_offset: char_index as i64,
                chapter_title: job.chapter_title.clone(),
                page_label: format!("第 {} 屏", page_of(char_index) + 1),
                snippet,
            })
            .collect()
    };
    let count_text = if total == 0 {
        format!("在当前章未找到「{}」相关内容", job.query)
    } else if total > hits.len() {
        format!("在当前章找到 {total} 条结果 · 仅显示前 {} 条", hits.len())
    } else {
        format!("在当前章找到 {total} 条结果")
    };
    let empty_kind = if total == 0 { "empty" } else { "results" };
    let items: Vec<ReaderSearchItem> = hits
        .iter()
        .enumerate()
        .map(|(index, hit)| ReaderSearchItem {
            index: index as i32,
            chapter_title: hit.chapter_title.clone().into(),
            page_label: hit.page_label.clone().into(),
            snippet: hit.snippet.clone().into(),
        })
        .collect();
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_search_query = job.query.clone();
        borrowed.reader_search_results = hits;
    }
    window.set_reader_search_query(job.query.clone().into());
    window.set_reader_search_results(slint::ModelRc::new(slint::VecModel::from(items)));
    window.set_reader_search_count_text(count_text.into());
    window
        .global::<crate::ReaderUi>()
        .set_reader_search_empty_kind(empty_kind.into());
}

fn project_status(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    query: &str,
    count_text: &str,
    empty_kind: &str,
) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.reader_search_query = query.to_string();
        borrowed.reader_search_results.clear();
    }
    window.set_reader_search_query(query.into());
    window.set_reader_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::<
        ReaderSearchItem,
    >::new())));
    window.set_reader_search_count_text(count_text.into());
    window
        .global::<crate::ReaderUi>()
        .set_reader_search_empty_kind(empty_kind.into());
}

/// 对当前章真实正文异步搜索；空查询/未加载/提交失败均有明确空态。
pub(crate) fn run_reader_search(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    query: &str,
) {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        let mut borrowed = state.borrow_mut();
        RequestGenerations::next(&mut borrowed.generations.reader_search);
        drop(borrowed);
        project_status(state, window, query, "", "idle");
        return;
    }
    let job = {
        let mut borrowed = state.borrow_mut();
        let token = RequestGenerations::next(&mut borrowed.generations.reader_search);
        let reader = borrowed.host.reader();
        let Some(content) = reader.content() else {
            drop(borrowed);
            project_status(
                state,
                window,
                query,
                "当前章节正文尚未加载，暂无法搜索。",
                "no-content",
            );
            return;
        };
        let book_id = reader
            .book()
            .map(|book| book.id.clone())
            .unwrap_or_default();
        let chapter_id = reader
            .chapter()
            .map(|chapter| chapter.id.clone())
            .unwrap_or_default();
        let chapter_index = reader
            .chapter()
            .map(|chapter| chapter.chapter_index)
            .unwrap_or(0);
        let chapter_title = reader
            .chapter()
            .map(|chapter| chapter.title.clone())
            .unwrap_or_default();
        let len = content.text.len();
        let text = match &borrowed.reader_search_text {
            Some((cached_book, cached_chapter, cached_len, text))
                if cached_book == &book_id
                    && cached_chapter == &chapter_id
                    && *cached_len == len =>
            {
                Arc::clone(text)
            }
            _ => {
                let text: Arc<str> = Arc::from(content.text.as_str());
                borrowed.reader_search_text =
                    Some((book_id.clone(), chapter_id.clone(), len, Arc::clone(&text)));
                text
            }
        };
        borrowed.reader_search_query = query.to_string();
        borrowed.reader_search_results.clear();
        SearchJob {
            token,
            book_id,
            chapter_id,
            chapter_index,
            chapter_title,
            text,
            query: trimmed.to_string(),
        }
    };
    window.set_reader_search_query(query.into());
    window.set_reader_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::<
        ReaderSearchItem,
    >::new())));
    window.set_reader_search_count_text("正在搜索当前章…".into());
    window
        .global::<crate::ReaderUi>()
        .set_reader_search_empty_kind("loading".into());
    let token = job.token;
    let expect_book = job.book_id.clone();
    let expect_chapter = job.chapter_id.clone();
    let expect_query = job.query.clone();
    let spawned = state.borrow().tasks.spawn_interactive(
        {
            let text = Arc::clone(&job.text);
            let query = job.query.clone();
            move || find_text_hits(&text, &query, 6)
        },
        move |(total, raw), state, window| {
            {
                let borrowed = state.borrow();
                if borrowed.generations.reader_search != token {
                    return;
                }
                let reader = borrowed.host.reader();
                let same_chapter = reader
                    .book()
                    .map(|book| book.id == expect_book)
                    .unwrap_or(false)
                    && reader
                        .chapter()
                        .map(|chapter| chapter.id == expect_chapter)
                        .unwrap_or(false);
                if !same_chapter {
                    return;
                }
            }
            project_hits(state, window, &job, total, raw);
        },
    );
    if !spawned {
        let current = {
            let borrowed = state.borrow();
            borrowed.generations.reader_search == token
        };
        if current {
            project_status(
                state,
                window,
                &expect_query,
                "搜索暂时不可用，请稍后重试",
                "error",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_text_hits_is_case_insensitive_and_limits_results() {
        let text = "Alpha beta ALPHA alpha";
        let (total, hits) = find_text_hits(text, "alpha", 2);
        assert_eq!(total, 3);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].0, 0);
        // 第二处命中为大小写不敏感的 "ALPHA"（字符偏移 11），而非末尾小写 "alpha"（17）。
        assert_eq!(hits[1].0, 11);
    }
}
