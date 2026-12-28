//! OBS-036：发现源写操作成功后的列表重载反馈封装，避免把已写库操作谎报失败并控制旧文件行数。
use crate::ReadingError;

use super::ExploreFeature;

impl ExploreFeature {
    pub(super) fn finish_write_reload(
        &mut self,
        success: impl FnOnce() -> String,
        failure: &str,
    ) -> Result<(), ReadingError> {
        if let Err(error) = self.reload_entries_after_write() {
            self.state.error = Some(crate::safe_error_text(&error, failure));
            self.state.stale = true;
        } else {
            self.state.message = Some(success());
            self.state.error = None;
        }
        Ok(())
    }
}
