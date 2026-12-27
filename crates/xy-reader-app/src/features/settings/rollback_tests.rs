use std::sync::{Arc, Mutex};

use super::ReaderSettingsFeature;
use crate::{
    LoadReaderSettings, ReaderSettings, ReaderSettingsRepository, ReadingError, SaveReaderSettings,
};

#[derive(Debug, Default)]
struct MockState {
    saved: ReaderSettings,
    save_calls: usize,
    fail_next_save: bool,
}

#[derive(Clone)]
struct MockRepo {
    state: Arc<Mutex<MockState>>,
}

impl MockRepo {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MockState::default())),
        }
    }

    fn saved(&self) -> ReaderSettings {
        self.state.lock().unwrap().saved.clone()
    }

    fn set_fail_next_save(&self) {
        self.state.lock().unwrap().fail_next_save = true;
    }
}

impl ReaderSettingsRepository for MockRepo {
    fn load(&self) -> Result<ReaderSettings, ReadingError> {
        Ok(self.state.lock().unwrap().saved.clone())
    }

    fn save(&self, settings: &ReaderSettings) -> Result<(), ReadingError> {
        let mut state = self.state.lock().unwrap();
        state.save_calls += 1;
        if state.fail_next_save {
            state.fail_next_save = false;
            return Err(ReadingError::Storage("simulated rollback failure".into()));
        }
        state.saved = settings.clone().sanitized();
        Ok(())
    }
}

fn feature(repo: &MockRepo) -> ReaderSettingsFeature {
    let mut feature = ReaderSettingsFeature::new(
        LoadReaderSettings::new(Arc::new(repo.clone())),
        SaveReaderSettings::new(Arc::new(repo.clone())),
    );
    feature.load().unwrap();
    feature
}

#[test]
fn rollback_restores_current_and_persisted_snapshot() {
    let repo = MockRepo::new();
    let mut settings = feature(&repo);
    let baseline = settings.current().font_size_px;

    let saved = settings.increase_font_size().unwrap();
    assert_eq!(saved.font_size_px, baseline + 1.0);
    assert_eq!(repo.saved().font_size_px, baseline + 1.0);

    settings.rollback_after_failed_apply().unwrap();
    assert_eq!(settings.current().font_size_px, baseline);
    assert_eq!(repo.saved().font_size_px, baseline);
    assert!(settings.last_error().is_none());
}

#[test]
fn mark_applied_advances_snapshot_only_after_success() {
    let repo = MockRepo::new();
    let mut settings = feature(&repo);
    let baseline = settings.current().font_size_px;

    settings.increase_font_size().unwrap();
    settings.mark_applied();

    settings.increase_font_size().unwrap();
    settings.rollback_after_failed_apply().unwrap();
    assert_eq!(settings.current().font_size_px, baseline + 1.0);
    assert_eq!(repo.saved().font_size_px, baseline + 1.0);
}

#[test]
fn rollback_save_failure_keeps_current_and_records_error() {
    let repo = MockRepo::new();
    let mut settings = feature(&repo);
    let baseline = settings.current().font_size_px;

    settings.increase_font_size().unwrap();
    repo.set_fail_next_save();

    let error = settings.rollback_after_failed_apply().unwrap_err();
    assert!(error.user_message().contains("simulated rollback failure"));
    assert_eq!(settings.current().font_size_px, baseline + 1.0);
    assert_eq!(repo.saved().font_size_px, baseline + 1.0);
    let message = settings.last_error().unwrap();
    assert!(message.contains("回滚保存失败"));
    assert!(message.contains("simulated rollback failure"));
}
