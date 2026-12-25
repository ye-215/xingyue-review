//! 发现域：源入口、分类、分类书单与源入口写操作。
//!
//! 本域只表达发现所需模型/端口/用例；缓存与源能力适配由 Data 层完成。

mod explore_book;
mod explore_book_page;
mod explore_category;
mod explore_entry;
mod explore_source_edit;
pub mod ports;
pub mod usecases;

pub use explore_book::ExploreBook;
pub use explore_book_page::ExploreBookPage;
pub use explore_category::ExploreCategory;
pub use explore_entry::ExploreEntry;
pub use explore_source_edit::ExploreSourceEdit;
pub use ports::ExploreRepository;
pub use usecases::{
    LoadExploreBooks, LoadExploreCategories, LoadExploreEntries, SetExploreSourcePinned,
    UpdateExploreSource, SOURCE_PIN_BASE,
};
