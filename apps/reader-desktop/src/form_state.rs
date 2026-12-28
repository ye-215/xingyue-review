//! 编辑表单基线与待确认动作（W1-R1 `R1-05`）。
//!
//! 表单字段由 Slint 双向绑定维护；Binder 在打开编辑时记录基线，通过比较判断脏状态。
//! 确认框只记录待执行动作，用户确认后由 Binder 继续执行。

use xy_reader_app::CacheKind;

/// 书源六页签规则表单草稿（WIN-009）：随打开书源从已持久化内容载入，切页签不丢。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SourceRuleDraft {
    pub book_url_pattern: String,
    pub header_json: String,
    pub variable_comment: String,
    pub concurrent_rate: String,
    pub js_lib: String,
    pub search_url: String,
    pub explore_url: String,
    pub rule_search_json: String,
    pub rule_explore_json: String,
    pub rule_toc_json: String,
    pub rule_content_json: String,
    pub rule_book_info_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceFormBaseline {
    pub name: String,
    pub url: String,
    pub comment: String,
    pub groups: String,
    pub enabled: bool,
    pub explore: bool,
    pub rules: SourceRuleDraft,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExploreFormBaseline {
    pub name: String,
    pub comment: String,
    pub groups: String,
    pub explore: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuleFormBaseline {
    pub kind_index: i32,
    pub name: String,
    pub group: String,
    pub pattern: String,
    pub replacement: String,
    pub is_regex: bool,
    pub scope_title: bool,
    pub scope_content: bool,
    pub scope: String,
    pub exclude_scope: String,
    pub timeout: String,
    pub chapter: String,
    pub volume: String,
    pub example: String,
    pub url: String,
    pub dict_show: String,
    pub enabled: bool,
    pub order: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleNavAction {
    Close,
    CancelEdit,
    SelectKind(i32),
    Edit(usize),
    New,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExploreExitAction {
    CancelEdit,
    OpenSources,
    CloseDiscover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceNavAction {
    Close,
    Select(usize),
    CancelEdit,
    ToggleEnabled(usize),
    OpenImport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingConfirm {
    DiscardRule(RuleNavAction),
    DiscardSource(SourceNavAction),
    DeleteRule(usize),
    DeleteBookmark(usize),
    DiscardExploreSource(ExploreExitAction),
    DeleteSelectedBooks,
    DeleteBookGroup(String),
    ClearCache { kind: Option<CacheKind> },
}

impl PendingConfirm {
    pub(crate) fn title(&self) -> &'static str {
        match self {
            Self::DiscardRule(_) | Self::DiscardSource(_) | Self::DiscardExploreSource(_) => {
                "放弃修改？"
            }
            Self::DeleteRule(_)
            | Self::DeleteBookmark(_)
            | Self::DeleteSelectedBooks
            | Self::DeleteBookGroup(_) => "确认删除？",
            Self::ClearCache { .. } => "确认清理缓存？",
        }
    }

    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::DiscardRule(_) => "当前规则修改尚未保存，放弃后将丢失。",
            Self::DiscardSource(_) => "当前书源修改尚未保存，放弃后将丢失。",
            Self::DiscardExploreSource(_) => "当前发现源修改尚未保存，放弃后将丢失。",
            Self::DeleteRule(_) => "删除后该规则不再生效，且不可恢复。",
            Self::DeleteBookmark(_) => "删除后该书签不可恢复。",
            Self::DeleteSelectedBooks => "将删除所选书籍，并清理其目录、进度与书签，操作不可恢复。",
            Self::DeleteBookGroup(_) => {
                "删除分组后书籍仍保留在书架（回「默认」），分组本身不可恢复。"
            }
            Self::ClearCache { kind: Some(_) } => {
                "将清理该类缓存文件与缓存记录，不影响书架、进度、书源、订阅与设置，操作不可恢复。"
            }
            Self::ClearCache { kind: None } => {
                "将清理全部缓存文件与缓存记录，不影响书架、进度、书源、订阅与设置，操作不可恢复。"
            }
        }
    }

    pub(crate) fn confirm_label(&self) -> &'static str {
        match self {
            Self::DiscardRule(_) | Self::DiscardSource(_) | Self::DiscardExploreSource(_) => {
                "放弃修改"
            }
            Self::DeleteRule(_)
            | Self::DeleteBookmark(_)
            | Self::DeleteSelectedBooks
            | Self::DeleteBookGroup(_) => "确认删除",
            Self::ClearCache { .. } => "确认清理",
        }
    }

    pub(crate) fn cancel_label(&self) -> &'static str {
        match self {
            Self::DiscardRule(_) | Self::DiscardSource(_) | Self::DiscardExploreSource(_) => {
                "继续编辑"
            }
            Self::DeleteRule(_)
            | Self::DeleteBookmark(_)
            | Self::DeleteSelectedBooks
            | Self::DeleteBookGroup(_) => "取消",
            Self::ClearCache { .. } => "取消",
        }
    }
}
