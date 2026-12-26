/// 一页渲染结果（RGBA/BGRA 缓冲；GPU 句柄留待 Phase 3）。
#[derive(Debug, Clone)]
pub struct PageFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 阅读画面输出抽象（xy-reader-render 实现，Slint 只负责显示）。
pub trait ReaderSurface {
    fn resize(&mut self, width_px: u32, height_px: u32, scale: f32);
    fn present(&mut self, frame: &PageFrame);
    fn clear(&mut self);
}
