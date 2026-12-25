#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookImportState {
    pub message: Option<String>,
    pub error: Option<String>,
}
