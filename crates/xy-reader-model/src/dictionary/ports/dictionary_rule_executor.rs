use crate::search::SourceCancel;
use crate::{DictRule, DictionaryMatch};

/// 应用层词典窄端口：只负责执行单条词典规则，不接触规则仓储或 Core 用例。
pub trait DictionaryRuleExecutor: Send + Sync {
    /// `Ok(Some(_))` 表示命中；`Ok(None)` 表示规则正常执行但未命中；
    /// `Err(message)` 表示规则执行失败（由仓储收集为 `RuleFailed`）。
    fn execute(&self, rule: &DictRule, query: &str) -> Result<Option<DictionaryMatch>, String>;

    /// 可取消执行（GAP-078）：默认委托 `execute`，真实 HTTP/JS 执行器覆盖以传递取消。
    fn execute_with_cancel(
        &self,
        rule: &DictRule,
        query: &str,
        cancel: &SourceCancel,
    ) -> Result<Option<DictionaryMatch>, String> {
        let _ = cancel;
        self.execute(rule, query)
    }
}
