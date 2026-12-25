use xy_reader_core::{Rule, RuleKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleState {
    pub loaded: bool,
    pub kind: RuleKind,
    pub items: Vec<Rule>,
    pub editing: Option<Rule>,
    pub editor_open: bool,
    pub message: Option<String>,
    pub error: Option<String>,
}
