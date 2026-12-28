use serde_json::Value;

use crate::DataError;

/// 备份快照：只包含用户权威数据集，键为逻辑数据集名，值为行记录数组。
#[derive(Debug, Clone)]
pub struct BackupSnapshot {
    pub schema_version: i64,
    pub datasets: serde_json::Map<String, Value>,
}

/// 数据库侧备份能力：导出权威数据；在单事务内原子恢复。
pub trait BackupStore: Send + Sync {
    fn current_schema_version(&self) -> Result<i64, DataError>;

    fn export_snapshot(&self) -> Result<BackupSnapshot, DataError>;

    fn restore_snapshot(&self, payload: &serde_json::Map<String, Value>) -> Result<(), DataError>;
}

/// 备份文件归档能力：由 Platform 提供本地存储，不向 Data/Core 暴露路径。
pub trait BackupArchive: Send + Sync {
    fn write(&self, backup_id: &str, content: &str) -> Result<(), DataError>;

    fn read(&self, backup_id: &str) -> Result<Option<String>, DataError>;

    /// 列出全部备份标识，供上层按 manifest 的 `exported_at` 选出最新可用备份。
    fn list_ids(&self) -> Result<Vec<String>, DataError>;

    /// OBS-014：仅保留最近 `keep` 份备份，返回清理份数；默认实现兼容测试替身。
    fn prune(&self, _keep: usize) -> Result<usize, DataError> {
        Ok(0)
    }

    /// OBS-014：优先返回带缓存的最近备份标识；`None` 表示归档不支持/无法判定，由上层回退扫描。
    fn cached_latest_id(&self) -> Result<Option<String>, DataError> {
        Ok(None)
    }
}
