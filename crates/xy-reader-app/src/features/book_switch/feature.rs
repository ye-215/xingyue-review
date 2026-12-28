use crate::{
    FindBookSourceCandidates, ReadingError, SourceSwitchCandidate, SwitchBookSource,
    SwitchBookSourceResult, VerifiedSourceCandidate, VerifyBookSourceCandidate,
    DEFAULT_SWITCH_OPTIONS,
};

use super::state::BookSwitchState;

/// 后台换源候选任务：搜索并补齐候选目录信息。
pub struct BookSwitchCandidatesTask {
    find_candidates: FindBookSourceCandidates,
    book_id: String,
}

impl BookSwitchCandidatesTask {
    pub fn book_id(&self) -> &str {
        &self.book_id
    }

    pub fn run(self) -> Result<Vec<SourceSwitchCandidate>, ReadingError> {
        self.find_candidates.execute(&self.book_id)
    }
}

/// 后台单候选校验任务（GAP-037）：真实拉取目标详情/目录验证可读章节。
pub struct BookSwitchVerifyTask {
    verify: VerifyBookSourceCandidate,
    detail_key: String,
}

impl BookSwitchVerifyTask {
    pub fn run(self) -> Result<VerifiedSourceCandidate, ReadingError> {
        self.verify.execute(&self.detail_key)
    }
}

/// 后台换源确认任务：抓取目标详情/目录并在事务内替换来源与重定位进度。
pub struct BookSwitchConfirmTask {
    switch_source: SwitchBookSource,
    book_id: String,
    detail_key: String,
    options: i32,
    now_ms: i64,
}

impl BookSwitchConfirmTask {
    pub fn run(self) -> Result<SwitchBookSourceResult, ReadingError> {
        self.switch_source.execute_with_options(
            &self.book_id,
            &self.detail_key,
            self.options,
            self.now_ms,
        )
    }
}

/// 换源状态机：加载候选书源、执行换源并保留 book_id/进度，失败保留旧来源。
pub struct BookSwitchFeature {
    find_candidates: FindBookSourceCandidates,
    switch_source: SwitchBookSource,
    verify_candidate: VerifyBookSourceCandidate,
    book_id: Option<String>,
    candidates: Vec<SourceSwitchCandidate>,
    message: Option<String>,
    last_error: Option<String>,
}

impl BookSwitchFeature {
    pub fn new(
        find_candidates: FindBookSourceCandidates,
        switch_source: SwitchBookSource,
        verify_candidate: VerifyBookSourceCandidate,
    ) -> Self {
        Self {
            find_candidates,
            switch_source,
            verify_candidate,
            book_id: None,
            candidates: Vec::new(),
            message: None,
            last_error: None,
        }
    }

    pub fn book_id(&self) -> Option<&str> {
        self.book_id.as_deref()
    }

    pub fn candidates(&self) -> &[SourceSwitchCandidate] {
        &self.candidates
    }

    pub fn prepare_load_candidates(&mut self, book_id: &str) -> BookSwitchCandidatesTask {
        self.book_id = Some(book_id.to_string());
        self.candidates.clear();
        self.message = Some("正在加载候选书源…".into());
        self.last_error = None;
        BookSwitchCandidatesTask {
            find_candidates: self.find_candidates.clone(),
            book_id: book_id.to_string(),
        }
    }

    pub fn apply_load_candidates_result(
        &mut self,
        book_id: &str,
        result: Result<Vec<SourceSwitchCandidate>, ReadingError>,
    ) -> BookSwitchState {
        if self.book_id.as_deref() != Some(book_id) {
            return self.snapshot();
        }
        match result {
            Ok(candidates) => {
                self.candidates = candidates;
                self.message = if self.candidates.is_empty() {
                    Some("暂无其他可用书源".into())
                } else {
                    None
                };
            }
            Err(error) => {
                self.candidates.clear();
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "加载换源候选失败，请稍后重试",
                ));
            }
        }
        self.snapshot()
    }

    pub fn load_candidates(&mut self, book_id: &str) -> BookSwitchState {
        let task = self.prepare_load_candidates(book_id);
        let result = task.run();
        self.apply_load_candidates_result(book_id, result)
    }

    pub fn prepare_verify_candidate(&self, detail_key: &str) -> BookSwitchVerifyTask {
        BookSwitchVerifyTask {
            verify: self.verify_candidate.clone(),
            detail_key: detail_key.to_string(),
        }
    }

    pub fn prepare_switch(
        &mut self,
        detail_key: &str,
        now_ms: i64,
    ) -> Result<BookSwitchConfirmTask, ReadingError> {
        self.prepare_switch_with_options(detail_key, DEFAULT_SWITCH_OPTIONS, now_ms)
    }

    pub fn prepare_switch_with_options(
        &mut self,
        detail_key: &str,
        options: i32,
        now_ms: i64,
    ) -> Result<BookSwitchConfirmTask, ReadingError> {
        let Some(book_id) = self.book_id.clone() else {
            return Err(ReadingError::InvalidInput("请先打开换源列表".into()));
        };
        self.message = Some("正在切换书源…".into());
        self.last_error = None;
        Ok(BookSwitchConfirmTask {
            switch_source: self.switch_source.clone(),
            book_id,
            detail_key: detail_key.to_string(),
            options,
            now_ms,
        })
    }

    pub fn apply_switch_result(
        &mut self,
        result: Result<SwitchBookSourceResult, ReadingError>,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        match &result {
            Ok(result) => {
                self.message = Some(format!(
                    "已切换至书源「{}」，共 {} 章，进度已保留",
                    result.source_name, result.chapter_count
                ));
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(crate::safe_error_text(&error, "切换书源失败，请稍后重试"));
            }
        }
        result
    }

    pub fn switch_to(
        &mut self,
        detail_key: &str,
        now_ms: i64,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        let task = self.prepare_switch(detail_key, now_ms)?;
        let result = task.run();
        self.apply_switch_result(result)
    }

    pub fn switch_to_with_options(
        &mut self,
        detail_key: &str,
        options: i32,
        now_ms: i64,
    ) -> Result<SwitchBookSourceResult, ReadingError> {
        let task = self.prepare_switch_with_options(detail_key, options, now_ms)?;
        let result = task.run();
        self.apply_switch_result(result)
    }

    pub fn snapshot(&self) -> BookSwitchState {
        BookSwitchState {
            loaded: true,
            book_id: self.book_id.clone(),
            candidates: self.candidates.clone(),
            message: self.message.clone(),
            error: self.last_error.clone(),
        }
    }
}
