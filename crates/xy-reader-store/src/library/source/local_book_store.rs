//! M5-4：`LocalBookStore` 端口已上移 `xy-reader-model`，store 仅重导出以保持存储实现与内部路径。
pub use xy_reader_model::LocalBookStore;
