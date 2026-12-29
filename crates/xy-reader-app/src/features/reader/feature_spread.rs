use super::ReaderFeature;

impl ReaderFeature {
    /// 双页视图翻屏：以跨页为单位向后步进 2 页（左页 2k → 2k+2）。
    pub fn next_spread(&mut self) -> bool {
        let Some(layout) = self.layout.as_ref() else {
            return false;
        };
        let next = (self.page / 2 + 1) * 2;
        let Some(span) = layout.page_span(next) else {
            return false;
        };
        self.page = next;
        self.offset = span.start_offset;
        self.trigger_auto_cache();
        true
    }

    /// 双页视图翻屏：以跨页为单位向前步进 2 页（当前跨页 2k → 2k-2）。
    pub fn previous_spread(&mut self) -> bool {
        let spread = self.page / 2;
        if spread == 0 {
            return false;
        }
        let Some(layout) = self.layout.as_ref() else {
            return false;
        };
        let previous = (spread - 1) * 2;
        let Some(span) = layout.page_span(previous) else {
            return false;
        };
        self.page = previous;
        self.offset = span.start_offset;
        self.trigger_auto_cache();
        true
    }
}
