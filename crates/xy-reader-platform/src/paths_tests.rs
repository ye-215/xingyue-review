
#[test]
fn storage_location_change_support_matches_windows_target() {
    assert_eq!(
        super::storage_location_change_supported(),
        cfg!(target_os = "windows")
    );
}
