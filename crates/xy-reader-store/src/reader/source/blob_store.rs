use crate::DataError;

/// 正文文件存储端口；`relative_path` 由 Data 层生成，不允许逃逸缓存根目录。
pub trait BlobStore: Send + Sync {
    fn read(&self, relative_path: &str) -> Result<Option<String>, DataError>;
    fn write(&self, relative_path: &str, content: &str) -> Result<(), DataError>;
    fn remove(&self, relative_path: &str) -> Result<(), DataError>;

    /// 列出缓存根下可对账的正文/源原文文件（相对路径）；不支持列目录的实现返回空列表。
    fn list_paths(&self) -> Result<Vec<String>, DataError> {
        Ok(Vec::new())
    }
}
