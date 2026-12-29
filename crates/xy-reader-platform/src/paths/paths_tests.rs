use super::*;
use std::collections::HashMap;
use tempfile::TempDir;

fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn env_has_priority_and_locks_ui_editing() {
    let temp = TempDir::new().unwrap();
    let env_dir = temp.path().join("env");
    let default_dir = temp.path().join("default");
    let pointer = temp.path().join("config/storage.json");
    let resolved = resolve_with(
        env_of(&[(DATA_DIR_ENV, env_dir.to_str().unwrap())]),
        true,
        Some(&pointer),
        &default_dir,
    )
    .unwrap();
    assert_eq!(resolved.path(), env_dir);
    assert_eq!(resolved.source(), &DataRootSource::Env);
    assert!(resolved.env_locked());
    assert!(env_dir.is_dir());
}

#[test]
fn dev_env_only_applies_when_allowed() {
    let temp = TempDir::new().unwrap();
    let dev_dir = temp.path().join("dev");
    let default_dir = temp.path().join("default");
    let env = env_of(&[(DEV_DATA_DIR_ENV, dev_dir.to_str().unwrap())]);
    let released = resolve_with(&env, false, None, &default_dir).unwrap();
    assert_eq!(released.path(), default_dir);
    assert_eq!(released.source(), &DataRootSource::Default);
    let debug = resolve_with(&env, true, None, &default_dir).unwrap();
    assert_eq!(debug.path(), dev_dir);
    assert_eq!(debug.source(), &DataRootSource::DevEnv(DEV_DATA_DIR_ENV));
}

#[test]
fn pointer_selects_existing_dir_and_corrupt_pointer_does_not_fallback() {
    let temp = TempDir::new().unwrap();
    let selected = temp.path().join("selected");
    fs::create_dir_all(&selected).unwrap();
    let pointer = temp.path().join("config/storage.json");
    write_data_root_pointer_to(&pointer, &selected).unwrap();
    let default_dir = temp.path().join("default");
    let resolved = resolve_with(env_of(&[]), false, Some(&pointer), &default_dir).unwrap();
    assert_eq!(resolved.path(), selected);
    assert_eq!(resolved.source(), &DataRootSource::Pointer);
    assert!(!resolved.env_locked());
    assert!(!default_dir.exists());

    fs::write(&pointer, "{broken").unwrap();
    let error = resolve_with(env_of(&[]), false, Some(&pointer), &default_dir).unwrap_err();
    assert!(matches!(error, StoragePathError::PointerCorrupt(_)));
    assert!(!default_dir.exists());
}

#[test]
fn pointer_target_missing_or_not_dir_is_an_error_without_empty_db_dir() {
    let temp = TempDir::new().unwrap();
    let pointer = temp.path().join("config/storage.json");
    let missing = temp.path().join("missing");
    fs::create_dir_all(pointer.parent().unwrap()).unwrap();
    fs::write(
        &pointer,
        format!(
            "{{\"version\":1,\"data_dir\":\"{}\"}}",
            missing.to_string_lossy()
        ),
    )
    .unwrap();
    let default_dir = temp.path().join("default");
    let error = resolve_with(env_of(&[]), false, Some(&pointer), &default_dir).unwrap_err();
    assert!(matches!(error, StoragePathError::Unavailable(_)));
    assert!(!missing.exists());
    assert!(!default_dir.exists());

    let file = temp.path().join("not-a-dir");
    fs::write(&file, "x").unwrap();
    fs::write(
        &pointer,
        format!(
            "{{\"version\":1,\"data_dir\":\"{}\"}}",
            file.to_string_lossy()
        ),
    )
    .unwrap();
    assert!(matches!(
        resolve_with(env_of(&[]), false, Some(&pointer), &default_dir),
        Err(StoragePathError::Unavailable(_))
    ));
}

#[test]
fn data_dir_lock_is_exclusive_and_released_on_drop() {
    let temp = TempDir::new().unwrap();
    let first = DataDirLock::try_acquire(temp.path()).unwrap();
    assert_eq!(first.lock_path(), &temp.path().join(DATA_LOCK_FILE_NAME));
    let error = DataDirLock::try_acquire(temp.path()).unwrap_err();
    assert!(matches!(error, StoragePathError::Locked(_)));
    drop(first);
    assert!(DataDirLock::try_acquire(temp.path()).is_ok());
}

#[test]
fn pointer_write_rejects_locked_target_and_clear_restores_default() {
    let temp = TempDir::new().unwrap();
    let pointer = temp.path().join("config/storage.json");
    let target = temp.path().join("target");
    fs::create_dir_all(&target).unwrap();
    let lock = DataDirLock::try_acquire(&target).unwrap();
    assert!(matches!(
        write_data_root_pointer_to(&pointer, &target),
        Err(StoragePathError::Locked(_))
    ));
    drop(lock);
    write_data_root_pointer_to(&pointer, &target).unwrap();
    clear_data_root_pointer(&pointer).unwrap();
    clear_data_root_pointer(&pointer).unwrap();
    assert!(!pointer.exists());
}
