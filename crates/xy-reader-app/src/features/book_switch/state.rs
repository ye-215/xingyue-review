use crate::SourceSwitchCandidate;

use super::BookSwitchProgress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSwitchState {
    pub loaded: bool,
    pub book_id: Option<String>,
    pub candidates: Vec<SourceSwitchCandidate>,
    pub message: Option<String>,
    pub error: Option<String>,
    /// 会话式换源进度（旧同步路径为 `None`）。
    pub progress: Option<BookSwitchProgress>,
}
