use thiserror::Error;

#[derive(Debug, Error)]
pub enum HostError {
    #[error(transparent)]
    Data(#[from] xy_reader_data::DataError),
    #[error("layout initialization failed: {0}")]
    Layout(String),
    #[error("source initialization failed: {0}")]
    Source(String),
    #[error("settings error: {0}")]
    Settings(String),
}
