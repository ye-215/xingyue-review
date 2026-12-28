use super::*;
use xy_reader_app::RuleKind;

pub(crate) fn reset_rule_form(window: &ReaderSliceWindow, kind: RuleKind) {
    window.set_rule_name("".into());
    window.set_rule_group("".into());
    window.set_rule_pattern("".into());
    window.set_rule_replacement("".into());
    window.set_rule_is_regex(true);
    window.set_rule_scope_title(false);
    window.set_rule_scope_content(true);
    window.set_rule_scope("".into());
    window.set_rule_exclude_scope("".into());
    window.set_rule_timeout("3000".into());
    window.set_rule_chapter("".into());
    window.set_rule_volume("".into());
    window.set_rule_example("".into());
    window.set_rule_url("".into());
    window.set_rule_show("".into());
    window.set_rule_enabled(true);
    window.set_rule_order("0".into());
    window.set_editing_rule_index(-1);
    window.set_rule_kind(match kind {
        RuleKind::Replace => 0,
        RuleKind::Txt => 1,
        RuleKind::Dict => 2,
    });
    window.set_show_rule_editor(false);
}
