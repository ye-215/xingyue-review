//! M5-3 过渡端口适配：原 `xy-reader-platform` 的排版与本地 TXT 适配暂寄存于此，
//! 由 `compat-ports` feature 显式启用；M5-4 迁入 `xy-reader-text` / `xy-reader-local` 后删除。
//! XY-PLAN-015 Phase 8 起排版仅保留 Parley 单一链路，旧兼容布局引擎已删除。

mod local_txt;
mod parley_adapter;
mod text_layout;

pub use local_txt::{LocalTxtFileSource, LocalTxtParser};
pub use parley_adapter::{FixedFontStackProvider, FontStackProvider, ParleyChapterAdapter};
pub use text_layout::{PageRenderSnapshot, TextChapterLayout};
pub use xy_text::{
    EdgeInsets, FontFace, FontSource, FontStack, LayoutOptions, SYSTEM_DEFAULT_FONT_ID,
};
