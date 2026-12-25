//! 五段管线：search / explore / detail / toc / content。

pub mod content;
pub mod detail;
pub mod eval;
pub mod fetch;
pub mod list;
pub mod request;
pub mod search;

pub use detail::chapter_url_with_options;
pub use list::{decode_detail_key, detail_key_for};
