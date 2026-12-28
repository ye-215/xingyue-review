/// 首页本地聚合结果，由 UI 线程执行，随推荐任务一起回填。
#[derive(Debug, Clone)]
pub struct HomeRefreshContext {
    errors: Vec<String>,
    any_ok: bool,
    had_local: bool,
}

/// 后台首页推荐任务：只执行发现源推荐搜索。
pub struct HomeRecommendationTask {
    search: SearchBooks,
}

impl HomeRecommendationTask {
    pub fn run(self) -> Result<Vec<BookSearchResult>, String> {
        match self.search.execute("") {
            Ok(result) if result.items.is_empty() && !result.failures.is_empty() => Err(result
                .failures
                .iter()
                .map(|failure| failure.user_message())
                .collect::<Vec<_>>()
                .join("；")),
            Ok(result) => Ok(result.items),
            Err(error) => Err(crate::safe_error_text(
                &error,
                "加载推荐内容失败，请稍后重试",
            )),
        }
    }
}

use crate::reader::{DailyReadingTotals, HOME_RECENT_LIMIT};
use crate::{BookSearchResult, LoadReadingHome, ReadingGoal, SaveReadingGoal, SearchBooks};

use super::state::{HomeSourceOption, HomeState};

/// 遗留/空 `source_key` 的展示兜底键前缀：只按 `source_name` 聚合，不与真实 key 合并。
const LEGACY_NAME_PREFIX: &str = "legacy-name:";

fn source_option_key(item: &BookSearchResult) -> Option<String> {
    let key = item.source_key.trim();
    if !key.is_empty() {
        return Some(key.to_string());
    }
    let name = item.source_name.trim();
    if name.is_empty() {
        None
    } else {
        Some(format!("{LEGACY_NAME_PREFIX}{name}"))
    }
}

/// P1 首页状态机：消费只读统计/最近阅读读模型、推荐入口与今日目标，不自行写权威数据。
pub struct HomeFeature {
    load: LoadReadingHome,
    search: SearchBooks,
    save_goal: SaveReadingGoal,
    device_id: String,
    state: HomeState,
    all_recommendations: Vec<BookSearchResult>,
}

impl HomeFeature {
    pub fn new(
        load: LoadReadingHome,
        search: SearchBooks,
        save_goal: SaveReadingGoal,
        device_id: impl Into<String>,
    ) -> Self {
        Self {
            load,
            search,
            save_goal,
            device_id: device_id.into(),
            state: HomeState::default(),
            all_recommendations: Vec::new(),
        }
    }

    /// 测试替换推荐发现端口（Host 集成测试注入失败/同名源夹具）。
    #[doc(hidden)]
    pub fn replace_search(&mut self, search: SearchBooks) {
        self.search = search;
    }

    /// 首次加载 / 刷新：重新读取统计、今日目标与发现源推荐内容。
    pub fn load(&mut self) -> HomeState {
        self.refresh()
    }

    /// 在 UI 线程读取本地聚合（统计/最近/目标），并返回后台推荐任务与回填上下文。
    pub fn prepare_refresh(&mut self) -> (HomeRefreshContext, HomeRecommendationTask) {
        let mut errors: Vec<String> = Vec::new();
        let mut any_ok = false;
        let had_local = self.state.loaded;

        match self.load.execute(&self.device_id, HOME_RECENT_LIMIT, 20) {
            Ok(view) => {
                any_ok = true;
                self.state.loaded = true;
                self.state.overview = view.overview;
                self.state.today_read_ms = view.today.read_ms;
                self.state.today_read_words = view.today.read_words;
                self.state.goal_minutes = view.goal.as_ref().and_then(|goal| goal.daily_minutes);
                self.state.goal_words = view.goal.as_ref().and_then(|goal| goal.daily_words);
                self.state.goal_progress = view.goal_progress;
                self.state.recent = view.recent;
                self.state.records = view.records;
                self.state.record_book_ids = view.record_book_ids;
                if view.goal_error.is_some() {
                    // 目标 JSON 解析细节可能含英文诊断串，不回显给 UI（GAP-019/021）。
                    errors.push("读取每日阅读目标失败，已忽略损坏的设置".into());
                }
            }
            Err(error) => errors.push(crate::safe_error_text(
                &error,
                "加载首页数据失败，请稍后重试",
            )),
        }

        (
            HomeRefreshContext {
                errors,
                any_ok,
                had_local,
            },
            HomeRecommendationTask {
                search: self.search.clone(),
            },
        )
    }

    pub fn apply_refresh_result(
        &mut self,
        context: HomeRefreshContext,
        recommendations: Result<Vec<BookSearchResult>, String>,
    ) -> HomeState {
        let mut errors = context.errors;
        let local_ok = context.any_ok;
        let had_local = context.had_local;
        let rec_ok = recommendations.is_ok();
        match recommendations {
            Ok(recommendations) => {
                self.all_recommendations = recommendations;
                let sources = Self::collect_sources(&self.all_recommendations);
                if let Some(active) = self.state.active_source_key.as_deref() {
                    if !sources.iter().any(|option| option.source_key == active) {
                        self.state.active_source_key = None;
                    }
                }
                self.state.sources = sources.clone();
                self.state.recommendations = self.filtered_recommendations();
                self.state.last_success_sources = sources;
                self.state.last_success_recommendations = self.all_recommendations.clone();
            }
            Err(error) => {
                errors.push(error);
                // 刷新失败保留上一次成功的推荐、源与选中 key；仅标记 stale（首次失败保持空态）。
                if !self.state.recommendations.is_empty() || !self.state.sources.is_empty() {
                    self.state.stale = true;
                }
            }
        }

        if local_ok {
            self.state.loaded = true;
            if rec_ok {
                self.state.stale = false;
            }
        } else {
            let has_old_rec = !rec_ok
                && (!self.state.recommendations.is_empty() || !self.state.sources.is_empty());
            if had_local || has_old_rec {
                self.state.stale = true;
            }
        }
        self.state.error = if errors.is_empty() {
            None
        } else {
            Some(errors.join("；"))
        };
        self.snapshot()
    }

    pub fn refresh(&mut self) -> HomeState {
        let (context, task) = self.prepare_refresh();
        let result = task.run();
        self.apply_refresh_result(context, result)
    }

    fn collect_sources(recommendations: &[BookSearchResult]) -> Vec<HomeSourceOption> {
        let mut sources: Vec<HomeSourceOption> = Vec::new();
        for item in recommendations {
            let Some(source_key) = source_option_key(item) else {
                continue;
            };
            let source_name = {
                let name = item.source_name.trim();
                if name.is_empty() {
                    item.source_key.trim().to_string()
                } else {
                    name.to_string()
                }
            };
            if !sources.iter().any(|option| option.source_key == source_key) {
                sources.push(HomeSourceOption {
                    source_key,
                    source_name,
                });
            }
        }
        sources
    }

    /// 切换首页推荐源：全部 → 各书源（按 `source_key`）→ 全部。
    pub fn cycle_source(&mut self) -> HomeState {
        let mut options: Vec<Option<String>> = vec![None];
        options.extend(
            self.state
                .sources
                .iter()
                .map(|option| Some(option.source_key.clone())),
        );
        let current = self
            .state
            .active_source_key
            .as_deref()
            .and_then(|active| {
                options
                    .iter()
                    .position(|item| item.as_deref() == Some(active))
            })
            .unwrap_or(0);
        let next = (current + 1) % options.len();
        self.state.active_source_key = options.swap_remove(next);
        self.state.recommendations = self.filtered_recommendations();
        self.snapshot()
    }

    fn filtered_recommendations(&self) -> Vec<BookSearchResult> {
        match self.state.active_source_key.as_deref() {
            Some(active) => self
                .all_recommendations
                .iter()
                .filter(|item| Self::matches_source(item, active))
                .cloned()
                .collect(),
            None => self.all_recommendations.clone(),
        }
    }

    fn matches_source(item: &BookSearchResult, active_key: &str) -> bool {
        if let Some(legacy_name) = active_key.strip_prefix(LEGACY_NAME_PREFIX) {
            return item.source_key.trim().is_empty() && item.source_name.trim() == legacy_name;
        }
        item.source_key.trim() == active_key
    }

    /// 展开目标编辑表单，并用当前目标预填输入框。
    pub fn open_goal_editor(&mut self) -> HomeState {
        self.state.goal_editing = true;
        self.state.goal_input_minutes = self
            .state
            .goal_minutes
            .map(|value| value.to_string())
            .unwrap_or_default();
        self.state.goal_input_words = self
            .state
            .goal_words
            .map(|value| value.to_string())
            .unwrap_or_default();
        self.snapshot()
    }

    pub fn cancel_goal_editor(&mut self) -> HomeState {
        self.state.goal_editing = false;
        // OBS-015：取消编辑同时清掉上次校验错误，避免重新打开表单残留旧提示。
        self.state.error = None;
        self.snapshot()
    }

    /// OBS-016：本地日期汇总刷新失败时把安全中文提示投影到首页，不覆盖已有推荐结果。
    pub fn set_local_summary_error(&mut self, message: &str) -> HomeState {
        self.state.error = Some(message.to_string());
        self.snapshot()
    }

    /// 校验并保存每日目标（分钟/字数字符串，留空表示不设该项）；两项均留空不在此处清除。
    pub fn save_reading_goal(&mut self, minutes_input: &str, words_input: &str) -> HomeState {
        let minutes = match parse_goal_field(minutes_input, "每日阅读时长") {
            Ok(value) => value,
            Err(message) => {
                self.state.goal_input_minutes = minutes_input.to_string();
                self.state.goal_input_words = words_input.to_string();
                self.state.error = Some(message);
                return self.snapshot();
            }
        };
        let words = match parse_goal_field(words_input, "每日阅读字数") {
            Ok(value) => value,
            Err(message) => {
                self.state.goal_input_minutes = minutes_input.to_string();
                self.state.goal_input_words = words_input.to_string();
                self.state.error = Some(message);
                return self.snapshot();
            }
        };
        if minutes.is_none() && words.is_none() {
            self.state.error =
                Some("请至少填写每日阅读时长或字数；如需移除目标请点击清除。".into());
            return self.snapshot();
        }
        let goal = ReadingGoal::new(minutes, words);
        match self.save_goal.execute(goal) {
            Ok(saved) => {
                self.apply_goal(saved);
                self.state.goal_editing = false;
                self.state.goal_input_minutes.clear();
                self.state.goal_input_words.clear();
                self.state.error = None;
            }
            Err(error) => {
                self.state.error = Some(crate::safe_error_text(
                    &error,
                    "保存每日目标失败，请稍后重试",
                ))
            }
        }
        self.snapshot()
    }

    /// 清除每日阅读目标；失败保留原目标与错误提示。
    pub fn clear_reading_goal(&mut self) -> HomeState {
        match self.save_goal.execute(ReadingGoal::new(None, None)) {
            Ok(_) => {
                self.apply_goal(None);
                self.state.goal_editing = false;
                self.state.goal_input_minutes.clear();
                self.state.goal_input_words.clear();
                self.state.error = None;
            }
            Err(error) => {
                self.state.error = Some(crate::safe_error_text(
                    &error,
                    "清除每日目标失败，请稍后重试",
                ))
            }
        }
        self.snapshot()
    }

    fn apply_goal(&mut self, goal: Option<ReadingGoal>) {
        self.state.goal_minutes = goal.as_ref().and_then(|goal| goal.daily_minutes);
        self.state.goal_words = goal.as_ref().and_then(|goal| goal.daily_words);
        let today = DailyReadingTotals {
            stat_date: String::new(),
            read_ms: self.state.today_read_ms,
            read_words: self.state.today_read_words,
            book_count: 0,
        };
        self.state.goal_progress = goal.as_ref().map(|goal| goal.progress(&today));
    }

    pub fn snapshot(&self) -> HomeState {
        self.state.clone()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.state.error.as_deref()
    }
}

fn parse_goal_field(input: &str, label: &str) -> Result<Option<u32>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<u32>()
        .map(Some)
        .map_err(|_| format!("{label}请输入 1～上限范围内的整数"))
}
