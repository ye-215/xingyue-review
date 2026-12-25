use std::sync::Arc;

use crate::reader::{ReadingSession, ReadingSessionRepository};
use crate::ReadingError;

pub struct RecordReadingSession {
    sessions: Arc<dyn ReadingSessionRepository>,
}

impl RecordReadingSession {
    pub fn new(sessions: Arc<dyn ReadingSessionRepository>) -> Self {
        Self { sessions }
    }

    pub fn execute(&self, session: &ReadingSession) -> Result<(), ReadingError> {
        self.sessions.insert_session(session)
    }
}
