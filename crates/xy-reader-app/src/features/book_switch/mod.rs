mod enrich;
mod feature;
mod session;
mod state;
mod task;

pub use enrich::{BookSwitchEnrichTask, SwitchCandidateEnrichment};
pub use feature::{
    BookSwitchCandidatesTask, BookSwitchConfirmTask, BookSwitchFeature, BookSwitchVerifyTask,
};
pub use session::BookSwitchSession;
pub use state::BookSwitchState;
pub use task::{BookSwitchEvent, BookSwitchProgress, BookSwitchRunLimits, BookSwitchSearchTask};

#[cfg(test)]
mod tests;
