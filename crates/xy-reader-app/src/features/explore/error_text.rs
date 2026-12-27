use crate::ReadingError;

/// 发现动作失败时的安全中文文案入口；保留 Feature 文件行数棘轮并复用共享映射。
pub(super) fn err_text(error: &ReadingError, fallback: &str) -> String {
    crate::safe_error_text(error, fallback)
}
