use thiserror::Error;

#[derive(Debug, Error)]
pub enum HostError {
    #[error(transparent)]
    Data(#[from] crate::DataError),
    #[error(transparent)]
    Reading(#[from] crate::ReadingError),
    #[error("layout initialization failed: {0}")]
    Layout(String),
    #[error("source initialization failed: {0}")]
    Source(String),
    #[error("settings error: {0}")]
    Settings(String),
}
