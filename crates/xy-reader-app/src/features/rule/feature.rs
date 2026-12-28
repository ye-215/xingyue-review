use crate::{
    DeleteRule, DictRuleInput, ListRules, ReadingError, ReplaceRuleInput, Rule, RuleKind,
    RuleSaveRequest, SaveRule, SetRuleEnabled, TxtTocRuleInput,
};

use super::state::RuleState;

/// 规则管理状态机：三张规则表共享当前分类、列表、编辑态、提示与错误。
pub struct RuleFeature {
    list: ListRules,
    save: SaveRule,
    delete: DeleteRule,
    set_enabled: SetRuleEnabled,
    kind: RuleKind,
    items: Vec<Rule>,
    editing: Option<Rule>,
    editor_open: bool,
    message: Option<String>,
    last_error: Option<String>,
}

impl RuleFeature {
    pub fn new(
        list: ListRules,
        save: SaveRule,
        delete: DeleteRule,
        set_enabled: SetRuleEnabled,
    ) -> Self {
        Self {
            list,
            save,
            delete,
            set_enabled,
            kind: RuleKind::Replace,
            items: Vec::new(),
            editing: None,
            editor_open: false,
            message: None,
            last_error: None,
        }
    }

    pub fn kind(&self) -> RuleKind {
        self.kind
    }

    pub fn items(&self) -> &[Rule] {
        &self.items
    }

    pub fn editing(&self) -> Option<&Rule> {
        self.editing.as_ref()
    }

    pub fn select_kind(&mut self, kind: RuleKind) -> RuleState {
        self.kind = kind;
        self.editing = None;
        self.editor_open = false;
        self.message = None;
        self.reload();
        self.snapshot()
    }

    pub fn load(&mut self) -> RuleState {
        self.reload();
        self.snapshot()
    }

    pub fn begin_create(&mut self) -> RuleState {
        self.editing = None;
        self.editor_open = true;
        self.snapshot()
    }

    pub fn begin_edit(&mut self, index: usize) -> RuleState {
        self.editing = self.items.get(index).cloned();
        self.editor_open = self.editing.is_some();
        self.snapshot()
    }

    pub fn cancel_edit(&mut self) -> RuleState {
        self.editing = None;
        self.editor_open = false;
        self.snapshot()
    }

    pub fn save_replace(
        &mut self,
        input: ReplaceRuleInput,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        self.save_rule(RuleSaveRequest::Replace(input), now_ms, "替换净化")
    }

    pub fn save_txt(&mut self, input: TxtTocRuleInput, now_ms: i64) -> Result<(), ReadingError> {
        self.save_rule(RuleSaveRequest::Txt(input), now_ms, "TXT 目录规则")
    }

    pub fn save_dict(&mut self, input: DictRuleInput, now_ms: i64) -> Result<(), ReadingError> {
        self.save_rule(RuleSaveRequest::Dict(input), now_ms, "词典规则")
    }

    pub fn delete(&mut self, index: usize, _now_ms: i64) -> Result<bool, ReadingError> {
        let Some(rule) = self.items.get(index) else {
            return Err(ReadingError::InvalidInput("规则不存在".into()));
        };
        let kind = rule.kind();
        let rule_id = rule.id().to_string();
        let name = rule.name().to_string();
        match self.delete.execute(kind, &rule_id) {
            Ok(removed) => {
                if self.editing.as_ref().map(|rule| rule.id()) == Some(rule_id.as_str()) {
                    self.editing = None;
                    self.editor_open = false;
                }
                self.message = Some(if removed {
                    format!("已删除规则「{name}」")
                } else {
                    "规则不存在或已删除".into()
                });
                self.last_error = None;
                self.reload();
                Ok(removed)
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(&error, "删除规则失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn toggle_enabled(&mut self, index: usize, now_ms: i64) -> Result<(), ReadingError> {
        let Some(rule) = self.items.get(index).cloned() else {
            return Err(ReadingError::InvalidInput("规则不存在".into()));
        };
        let target = !rule.is_enabled();
        match self
            .set_enabled
            .execute(rule.kind(), rule.id(), target, now_ms)
        {
            Ok(_) => {
                self.message = Some(format!(
                    "已{}规则「{}」",
                    if target { "启用" } else { "停用" },
                    rule.name()
                ));
                self.last_error = None;
                self.reload();
                Ok(())
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "更新规则状态失败，请稍后重试",
                ));
                Err(error)
            }
        }
    }

    fn save_rule(
        &mut self,
        request: RuleSaveRequest,
        now_ms: i64,
        label: &str,
    ) -> Result<(), ReadingError> {
        match self.save.execute(&request, now_ms) {
            Ok(_) => {
                self.message = Some(format!("已保存{label}规则"));
                self.last_error = None;
                self.editing = None;
                self.editor_open = false;
                self.reload();
                Ok(())
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    &format!("保存{}规则失败，请稍后重试", label),
                ));
                Err(error)
            }
        }
    }

    fn reload(&mut self) {
        match self.list.execute(self.kind) {
            Ok(items) => {
                self.items = items;
                self.last_error = None;
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(&error, "加载规则失败，请稍后重试"));
            }
        }
    }

    pub fn snapshot(&self) -> RuleState {
        RuleState {
            loaded: true,
            kind: self.kind,
            items: self.items.clone(),
            editing: self.editing.clone(),
            editor_open: self.editor_open,
            message: self.message.clone(),
            error: self.last_error.clone(),
        }
    }
}
