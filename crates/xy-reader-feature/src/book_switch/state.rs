use xy_reader_core::SourceSwitchCandidate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSwitchState {
    pub loaded: bool,
    pub book_id: Option<String>,
    pub candidates: Vec<SourceSwitchCandidate>,
    pub message: Option<String>,
    pub error: Option<String>,
}
