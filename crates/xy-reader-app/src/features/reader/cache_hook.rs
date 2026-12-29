use super::ReaderFeature;

impl ReaderFeature {
    /// 阅读阈值触发自动预取：只入队，不阻塞当前页/翻页主线程。
    pub(super) fn trigger_auto_cache(&self) {
        let (Some(service), Some(book), Some(chapter), Some(content)) = (
            self.cache_service.as_ref(),
            self.book.as_ref(),
            self.chapter.as_ref(),
            self.content.as_ref(),
        ) else {
            return;
        };
        service.on_reading_progress(
            book,
            chapter,
            &self.chapters,
            self.offset,
            content.char_len(),
        );
    }
}
