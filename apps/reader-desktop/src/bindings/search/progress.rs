//! 搜索状态行文案投影：主进度 + 按需展示成功/失败/超时/取消项（§4）。

use xy_reader_app::SearchProgressSnapshot;

/// 状态行计数（§4）：主进度 + 按需展示成功/失败/超时/取消失败项，避免零值刷屏。
pub(super) fn progress_text(snapshot: &SearchProgressSnapshot) -> String {
    let mut text = format!(
        "已扫描 {}/{} · 在途 {} · 待搜索 {}",
        snapshot.scanned, snapshot.total_sources, snapshot.active, snapshot.pending
    );
    if snapshot.success > 0 {
        text.push_str(&format!(" · 成功 {}", snapshot.success));
    }
    if snapshot.failed > 0 {
        text.push_str(&format!(" · 失败 {}", snapshot.failed));
    }
    if snapshot.timeout > 0 {
        text.push_str(&format!(" · 超时 {}", snapshot.timeout));
    }
    if snapshot.cancelled > 0 {
        text.push_str(&format!(" · 取消 {}", snapshot.cancelled));
    }
    if snapshot.deferred > 0 {
        text.push_str(&format!(" · deferred {}", snapshot.deferred));
    }
    if snapshot.round2_total > 0 {
        text.push_str(&format!(
            " · 第二轮 {}/{}",
            snapshot.round2_scanned, snapshot.round2_total
        ));
    }
    text
}
