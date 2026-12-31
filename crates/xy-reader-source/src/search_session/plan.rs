//! 会话源筛选/输入排序与最终聚合（内部辅助模块）。

use std::collections::{HashMap, HashSet};

use xy_reader_model::{
    BookSource, BookSourceType, SearchBooksResult, SearchResumeState, SearchRound, SourceErrorKind,
    SourceFailure,
};

use crate::scheduler::{priority_order, JobKind};
use crate::search_batch_runner::dedupe_key;
use crate::search_session::worker::SourceJob;
use crate::search_session::RunRecord;

pub(super) fn build_jobs(
    sources: &[BookSource],
    resume: Option<&SearchResumeState>,
    immediate_failures: &mut Vec<(usize, SourceFailure)>,
) -> Vec<SourceJob> {
    if let Some(resume) = resume {
        let mut keys = resume.remaining_source_keys.clone();
        if keys.is_empty() && resume.round == SearchRound::Second {
            keys = resume.deferred_source_keys.clone();
        }
        let mut by_key: HashMap<&str, (usize, &BookSource)> = HashMap::new();
        for (index, source) in sources.iter().enumerate() {
            by_key
                .entry(source.source_url.as_str())
                .or_insert((index, source));
        }
        return keys
            .into_iter()
            .filter_map(|key| {
                by_key.get(key.as_str()).map(|(index, source)| SourceJob {
                    input_index: *index,
                    source: (*source).clone(),
                })
            })
            .collect();
    }
    let mut eligible: Vec<(usize, BookSource)> = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        if !source.is_enabled {
            continue;
        }
        if source.source_type != BookSourceType::Text {
            let failure = SourceFailure::new(
                SourceErrorKind::Unsupported,
                "search",
                &source.source_url,
                &source.name,
                "仅支持文本源",
            )
            .with_field(Some("sourceType".to_string()));
            immediate_failures.push((index, failure));
            continue;
        }
        if source.source_url.starts_with("fixture://") {
            continue;
        }
        eligible.push((index, source.clone()));
    }
    let ordered: Vec<BookSource> = eligible.iter().map(|(_, source)| source.clone()).collect();
    priority_order(&ordered, JobKind::Search)
        .into_iter()
        .map(|slot| {
            let (index, source) = eligible[slot].clone();
            SourceJob {
                input_index: index,
                source,
            }
        })
        .collect()
}

pub(super) fn assemble_result(
    runs: &[RunRecord],
    immediate_failures: &[(usize, SourceFailure)],
    exclude_cancelled: bool,
) -> SearchBooksResult {
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    let mut failures_with_pos: Vec<(usize, SourceFailure)> = immediate_failures.to_vec();
    for record in runs {
        match &record.run.failure {
            Some(failure) => {
                if !exclude_cancelled || failure.kind != SourceErrorKind::Cancelled {
                    failures_with_pos.push((record.input_index, failure.clone()));
                }
            }
            None => {
                for item in &record.run.items {
                    if seen.insert(dedupe_key(item)) {
                        items.push(item.clone());
                    }
                }
            }
        }
    }
    failures_with_pos.sort_by_key(|(pos, _)| *pos);
    SearchBooksResult {
        items,
        failures: failures_with_pos.into_iter().map(|(_, f)| f).collect(),
    }
}
