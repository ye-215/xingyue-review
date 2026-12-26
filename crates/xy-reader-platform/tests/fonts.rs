//! XY-PLAN-015 Phase 3：平台字体注册表、系统默认字体解析、下载校验与导入管理。

use std::collections::HashMap;
use std::fs;
use std::sync::Mutex;

use tempfile::TempDir;
use xy_reader_platform::fonts::{
    official_builtin_specs, resolve_system_default_font, BuiltinFontSpec, FontDownloadTransport,
    FontError, FontManager, FontStatus,
};
use xy_reader_text::{font_sha256, FontFace, FontSource, SYSTEM_DEFAULT_FONT_ID};

const SANS: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");
const SERIF: &[u8] = include_bytes!("../../../assets/fonts/XingYueSerif.otf");
const DEVICE: &[u8] = include_bytes!("../../../assets/fonts/XingYueDeviceSans.otf");

fn system_face() -> FontFace {
    FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        SANS.to_vec(),
        0,
    )
    .unwrap()
}

fn test_spec() -> BuiltinFontSpec {
    BuiltinFontSpec {
        logical_id: "builtin:test-font".into(),
        display_name: "测试内置字体".into(),
        family_name: "XingYue Serif".into(),
        version: "1.0".into(),
        filename: "TestFont.otf".into(),
        size_bytes: SERIF.len() as u64,
        sha256: font_sha256(SERIF),
        download_url: "https://font.test/primary".into(),
        license_url: "https://font.test/ofl".into(),
        license_name: "SIL OFL 1.1".into(),
        style: "Regular 400".into(),
        coverage: "GB 18030-2022 实现级别 2".into(),
        mirrors: vec!["https://font.test/mirror".into()],
    }
}

struct FakeTransport {
    responses: Mutex<HashMap<String, Result<Vec<u8>, String>>>,
    calls: Mutex<Vec<String>>,
}

impl FakeTransport {
    fn new(entries: Vec<(&str, Result<Vec<u8>, String>)>) -> Self {
        Self {
            responses: Mutex::new(
                entries
                    .into_iter()
                    .map(|(url, result)| (url.to_string(), result))
                    .collect(),
            ),
            calls: Mutex::new(Vec::new()),
        }
    }
}

impl FontDownloadTransport for FakeTransport {
    fn fetch(&self, url: &str) -> Result<Vec<u8>, String> {
        self.calls.lock().unwrap().push(url.to_string());
        self.responses
            .lock()
            .unwrap()
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err(format!("unexpected url {url}")))
    }
}

fn manager(temp: &TempDir, system: Option<FontFace>) -> FontManager {
    FontManager::open_with_injected(temp.path(), system, vec![test_spec()])
}

#[test]
fn official_catalog_matches_plan_metadata() {
    let specs = official_builtin_specs();
    assert_eq!(specs.len(), 3);
    assert_eq!(specs[0].logical_id, "builtin:source-han-serif-cn");
    assert_eq!(specs[0].size_bytes, 11_626_108);
    assert_eq!(specs[1].logical_id, "builtin:lxgw-wenkai-gb");
    assert_eq!(specs[2].logical_id, "builtin:lxgw-wenkai-gb-screen");
    for spec in specs {
        assert_eq!(spec.sha256.len(), 64);
        assert!(spec.license_name.contains("OFL"));
        assert!(spec.download_url.starts_with("https://"));
    }
}

#[test]
fn system_default_font_resolves_on_this_platform() {
    let face = resolve_system_default_font().expect("Linux host should resolve Noto CJK SC");
    assert_eq!(face.logical_id, SYSTEM_DEFAULT_FONT_ID);
    assert!(!face.family_name.is_empty());
    assert!(!face.bytes.is_empty());
    assert_eq!(face.sha256.len(), 64);
}

#[test]
fn download_validates_size_hash_atomic_license_and_persists() {
    let temp = TempDir::new().unwrap();
    let mut mgr = manager(&temp, Some(system_face()));
    let initial = mgr.catalog();
    assert!(matches!(initial[1].status, FontStatus::NotDownloaded));

    let transport = FakeTransport::new(vec![
        ("https://font.test/primary", Err("primary timeout".into())),
        ("https://font.test/mirror", Ok(SERIF.to_vec())),
        (
            "https://font.test/ofl",
            Ok(b"SIL OFL 1.1\nLicensed test".to_vec()),
        ),
    ]);
    let mut progress = Vec::new();
    mgr.download_builtin_with_progress("builtin:test-font", &transport, |done, total| {
        progress.push((done, total));
    })
    .unwrap();
    assert_eq!(progress.first(), Some(&(0, SERIF.len() as u64)));
    assert_eq!(
        progress.last(),
        Some(&(SERIF.len() as u64, SERIF.len() as u64))
    );
    assert!(transport
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|u| u.contains("mirror")));

    let data_dir = temp.path();
    let font_path = data_dir.join("fonts/builtin/test-font/1.0/TestFont.otf");
    let license_path = data_dir.join("fonts/builtin/test-font/1.0/OFL.txt");
    assert_eq!(fs::read(&font_path).unwrap(), SERIF);
    assert_eq!(
        fs::read_to_string(&license_path).unwrap(),
        "SIL OFL 1.1\nLicensed test"
    );
    assert!(!data_dir
        .join("fonts/builtin/test-font/1.0/TestFont.otf.part")
        .exists());
    assert!(data_dir.join("fonts.json").is_file());
    let json = fs::read_to_string(data_dir.join("fonts.json")).unwrap();
    assert!(json.contains("builtin:test-font"));
    assert!(!json.contains("\"bytes\""));

    let entry = mgr
        .catalog()
        .into_iter()
        .find(|e| e.logical_id == "builtin:test-font")
        .unwrap();
    assert_eq!(entry.status, FontStatus::Ready);

    // 重启后仍识别为已安装，字体栈接入选中字体 + 系统默认回退。
    let mut reopened = manager(&temp, Some(system_face()));
    assert!(matches!(
        reopened
            .catalog()
            .into_iter()
            .find(|e| e.logical_id == "builtin:test-font")
            .unwrap()
            .status,
        FontStatus::Ready
    ));
    reopened.set_active("builtin:test-font").unwrap();
    let stack = reopened.font_stack().unwrap();
    assert_eq!(stack.primary().logical_id, "builtin:test-font");
    assert_eq!(stack.fallback_chain().len(), 2);
    assert_eq!(stack.fallback_chain()[1].logical_id, SYSTEM_DEFAULT_FONT_ID);

    // 当前字体不可删除；remove_font 先回退系统默认再删除。
    assert!(matches!(
        reopened.delete_builtin("builtin:test-font"),
        Err(FontError::ActiveFontCannotBeDeleted(_))
    ));
    let new_active = reopened.remove_font("builtin:test-font").unwrap();
    assert_eq!(new_active, SYSTEM_DEFAULT_FONT_ID);
    assert!(!font_path.exists());
    assert!(!license_path.exists());
}

#[test]
fn failed_download_is_not_installed_and_can_retry() {
    let temp = TempDir::new().unwrap();
    let mut mgr = manager(&temp, Some(system_face()));
    let bad = vec![0u8; SERIF.len()];
    let transport = FakeTransport::new(vec![
        ("https://font.test/primary", Ok(bad)),
        ("https://font.test/ofl", Ok(b"OFL".to_vec())),
    ]);
    let err = mgr
        .download_builtin("builtin:test-font", &transport)
        .unwrap_err();
    assert!(matches!(err, FontError::DownloadFailed(_)), "{err:?}");
    let entry = mgr
        .catalog()
        .into_iter()
        .find(|e| e.logical_id == "builtin:test-font")
        .unwrap();
    assert!(matches!(entry.status, FontStatus::Failed { .. }));
    assert!(!temp
        .path()
        .join("fonts/builtin/test-font/1.0/TestFont.otf")
        .exists());
    assert!(mgr.font_stack_for("builtin:test-font").is_err());

    // 重试（成功）后状态恢复 Ready。
    let good = FakeTransport::new(vec![
        ("https://font.test/primary", Ok(SERIF.to_vec())),
        ("https://font.test/ofl", Ok(b"OFL".to_vec())),
    ]);
    mgr.download_builtin("builtin:test-font", &good).unwrap();
    let entry = mgr
        .catalog()
        .into_iter()
        .find(|e| e.logical_id == "builtin:test-font")
        .unwrap();
    assert_eq!(entry.status, FontStatus::Ready);
}

#[test]
fn import_validates_limits_persists_and_deletes() {
    let temp = TempDir::new().unwrap();
    let mut mgr = manager(&temp, Some(system_face()));
    assert!(matches!(
        mgr.import_font("font.woff2", DEVICE),
        Err(FontError::UnsupportedFormat(_))
    ));
    assert!(matches!(
        mgr.import_font("broken.ttf", &[0u8; 128]),
        Err(FontError::InvalidFont(_))
    ));
    let record = mgr.import_font("My Device Sans.otf", DEVICE).unwrap();
    assert!(record.logical_id.starts_with("imported:"));
    assert_eq!(record.size_bytes, DEVICE.len() as u64);
    assert!(record.display_name.contains("My Device Sans"));
    let path = temp.path().join(&record.relative_path);
    assert_eq!(fs::read(&path).unwrap(), DEVICE);
    // 同字节去重。
    let again = mgr.import_font("copy.otf", DEVICE).unwrap();
    assert_eq!(again.logical_id, record.logical_id);
    assert_eq!(
        mgr.catalog()
            .iter()
            .filter(|e| e.source == "imported")
            .count(),
        1
    );

    mgr.set_active(&record.logical_id).unwrap();
    let stack = mgr.font_stack().unwrap();
    assert_eq!(stack.primary().logical_id, record.logical_id);
    assert_eq!(stack.fallback_chain().len(), 2);
    assert!(matches!(
        mgr.delete_imported(&record.logical_id),
        Err(FontError::ActiveFontCannotBeDeleted(_))
    ));

    // 重新打开后导入记录/active 仍在。
    let mut reopened = manager(&temp, Some(system_face()));
    assert_eq!(reopened.active_font(), record.logical_id);
    assert_eq!(
        reopened
            .catalog()
            .iter()
            .filter(|e| e.source == "imported")
            .count(),
        1
    );
    let active = reopened.remove_font(&record.logical_id).unwrap();
    assert_eq!(active, SYSTEM_DEFAULT_FONT_ID);
    assert!(!path.exists());
    assert_eq!(
        reopened.font_stack().unwrap().primary().logical_id,
        SYSTEM_DEFAULT_FONT_ID
    );
}

#[test]
fn missing_system_font_is_diagnostic_not_panic() {
    let temp = TempDir::new().unwrap();
    let mgr = manager(&temp, None);
    assert!(mgr.system_diagnostic().is_some());
    assert!(matches!(
        mgr.font_stack(),
        Err(FontError::SystemDefaultUnavailable(_))
    ));
    let system_entry = &mgr.catalog()[0];
    assert!(matches!(system_entry.status, FontStatus::Failed { .. }));
}

#[test]
fn install_builtin_bytes_validates_hash_persists_and_saves_license() {
    let temp = TempDir::new().unwrap();
    let mut mgr = manager(&temp, Some(system_face()));
    // 非法字节不落盘，状态为可重试失败。
    let err = mgr
        .install_builtin_bytes("builtin:test-font", vec![0u8; 16], "SIL OFL 1.1".into())
        .expect_err("invalid font bytes must be rejected");
    assert!(matches!(err, FontError::DownloadFailed(_)), "{err:?}");
    assert!(matches!(mgr.catalog()[1].status, FontStatus::Failed { .. }));
    // 正确字节 + 许可证原子安装并持久化。
    mgr.install_builtin_bytes(
        "builtin:test-font",
        SERIF.to_vec(),
        "SIL OFL 1.1\nLicensed test".into(),
    )
    .unwrap();
    let entry = &mgr.catalog()[1];
    assert_eq!(entry.status, FontStatus::Ready);
    let dir = temp.path().join("fonts/builtin/test-font/1.0");
    assert_eq!(fs::read(dir.join("TestFont.otf")).unwrap(), SERIF);
    assert!(fs::read_to_string(dir.join("OFL.txt"))
        .unwrap()
        .contains("SIL OFL 1.1"));
    // 重新打开同一数据目录仍识别为已安装。
    let reopened = manager(&temp, Some(system_face()));
    assert_eq!(reopened.catalog()[1].status, FontStatus::Ready);
}

#[test]
fn record_failure_marks_retryable_status_and_success_clears_it() {
    let temp = TempDir::new().unwrap();
    let mut mgr = manager(&temp, Some(system_face()));
    mgr.record_failure("builtin:test-font", "网络中断");
    mgr.record_failure("builtin:unknown", "不应写入");
    match &mgr.catalog()[1].status {
        FontStatus::Failed { message } => assert!(message.contains("网络中断")),
        other => panic!("expected Failed, got {other:?}"),
    }
    mgr.install_builtin_bytes(
        "builtin:test-font",
        SERIF.to_vec(),
        "SIL OFL 1.1\nLicensed test".into(),
    )
    .unwrap();
    assert_eq!(mgr.catalog()[1].status, FontStatus::Ready);
}
