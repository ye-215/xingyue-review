//! 搜索会话的生命周期操作（提交、手动暂停、继续、停止与替换清理）。
//! 拆分自 `session.rs`，保持单文件行数在 engine_gate G5 上限内。

use super::{SearchSession, SearchSessionTask};
use crate::{ReadingError, SearchEvent, SearchState};

fn safe_error_text(error: &ReadingError, fallback: &str) -> String {
    let text = error.to_string();
    if text.trim().is_empty() {
        fallback.to_string()
    } else {
        text
    }
}

impl super::BookSearchFeature {
    /// 新建会话式搜索：取消并替换旧会话，返回提交给搜索 lane 的任务。
    pub fn prepare_search_session(&mut self, query: &str) -> SearchSessionTask {
        if let Some(mut old) = self.session.take() {
            old.cancel_for_replace();
        }
        let session = SearchSession::new(query);
        let task = session.start_task(self.search_books.clone());
        self.state = session.project_state();
        self.session = Some(session);
        task
    }

    /// 手动暂停（P6-03 §4）：仅运行/收尾中的会话可触发一次；UI 立即投影 Draining（暂停中…）。
    pub fn pause_search(&mut self) -> bool {
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        if !session.pause() {
            return false;
        }
        self.state = session.project_state();
        true
    }

    /// 仅 Paused 会话可继续；调用后立即进入 Running，重复点击返回 None。
    pub fn continue_search(&mut self) -> Option<SearchSessionTask> {
        let session = self.session.as_mut()?;
        let task = session.begin_continue(self.search_books.clone())?;
        self.state = session.project_state();
        Some(task)
    }

    /// 应用搜索 lane 上报的单个事件，并同步为只读快照状态。
    pub fn apply_search_event(&mut self, event: SearchEvent) {
        if let Some(session) = self.session.as_mut() {
            session.apply_event(event);
            self.state = session.project_state();
        }
    }

    /// 搜索 lane 返回适配器错误：会话进入不可继续错误态。
    pub fn apply_search_error(&mut self, error: ReadingError) {
        if let Some(mut session) = self.session.take() {
            session.cancel_for_replace();
        }
        self.state = SearchState::Error(format!(
            "搜索失败：{}",
            safe_error_text(&error, "请稍后重试")
        ));
    }

    /// 停止当前会话：立即取消令牌并投影为 Stopped，不等待后台 join。
    pub fn stop_search(&mut self) -> bool {
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        if !session.stop() {
            return false;
        }
        self.state = session.project_state();
        true
    }

    /// 关闭/清空搜索页或新搜索替换时注销当前会话令牌。
    pub fn cancel_search_session(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.cancel_for_replace();
        }
    }

    pub fn session(&self) -> Option<&SearchSession> {
        self.session.as_ref()
    }

    /// 当前暂停是否由用户主动点击（用于投影“手动暂停/已到本轮时间上限”文案）。
    pub fn paused_by_user(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.paused_by_user())
    }
}
