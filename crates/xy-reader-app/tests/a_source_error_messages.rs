mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::*;

fn base_edit(source_id: &str, url: &str) -> BookSourceEdit {
    BookSourceEdit {
        source_id: source_id.into(),
        name: "书源甲".into(),
        source_url: url.into(),
        comment: String::new(),
        is_enabled: true,
        is_explore_enabled: false,
        group_names: Vec::new(),
    }
}

#[test]
fn save_errors_are_localized_and_cleared_without_internal_details() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "source-errors").unwrap();
    let json = r#"[
        {"bookSourceName":"书源甲","bookSourceUrl":"https://a.test","ruleContent":"//p"},
        {"bookSourceName":"书源乙","bookSourceUrl":"https://b.test","ruleContent":"//p"}
    ]"#;
    host.sources_mut().import_json(json, 100).unwrap();
    let (a_id, b_id) = {
        let items = host.sources().items();
        let a = items
            .iter()
            .find(|item| item.source.source_url == "https://a.test")
            .unwrap()
            .source
            .id
            .clone();
        let b = items
            .iter()
            .find(|item| item.source.source_url == "https://b.test")
            .unwrap()
            .source
            .id
            .clone();
        (a, b)
    };

    // 空名称：只保留中文领域原因，不再带 `invalid input:` 前缀。
    let mut edit = base_edit(&a_id, "https://a.test");
    edit.name = "   ".into();
    let error = host.sources_mut().update_source(&edit, 200).unwrap_err();
    assert_eq!(error, ReadingError::InvalidInput("书源名称不能为空".into()));
    assert_eq!(host.sources().last_error(), Some("书源名称不能为空"));
    assert_eq!(
        host.sources().snapshot().error.as_deref(),
        Some("书源名称不能为空")
    );
    assert!(!host
        .sources()
        .last_error()
        .unwrap()
        .contains("invalid input:"));

    // 唯一键冲突：存储边界翻译成中文原因，不暴露 SQLite 表列/英文前缀。
    let duplicate = base_edit(&b_id, "https://a.test");
    let error = host
        .sources_mut()
        .update_source(&duplicate, 250)
        .unwrap_err();
    assert_eq!(
        error,
        ReadingError::InvalidInput("书源地址已存在，请更换后重试".into())
    );
    assert_eq!(
        host.sources().last_error(),
        Some("书源地址已存在，请更换后重试")
    );
    assert_eq!(
        host.sources().snapshot().error.as_deref(),
        Some("书源地址已存在，请更换后重试")
    );
    for forbidden in [
        "storage error:",
        "UNIQUE constraint",
        "book_sources",
        "invalid input:",
    ] {
        assert!(!host.sources().last_error().unwrap().contains(forbidden));
    }
    let unchanged = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.id == b_id)
        .unwrap();
    assert_eq!(unchanged.source.source_url, "https://b.test");
    assert_eq!(unchanged.source.name, "书源乙");

    // 不存在的 source_id：安全中文原因，不透传内部 id/英文 not found。
    let missing = base_edit("missing-source-id", "https://missing.test");
    let error = host.sources_mut().update_source(&missing, 300).unwrap_err();
    assert_eq!(
        error,
        ReadingError::InvalidInput("书源不存在或已被删除，请刷新后重试".into())
    );
    assert_eq!(
        host.sources().last_error(),
        Some("书源不存在或已被删除，请刷新后重试")
    );
    assert!(!host
        .sources()
        .last_error()
        .unwrap()
        .contains("missing-source-id"));
    assert!(!host.sources().last_error().unwrap().contains("not found"));

    // 清错后快照不再残留旧错误，状态回到 Ready。
    host.sources_mut().clear_error();
    assert_eq!(host.sources().last_error(), None);
    let snapshot = host.sources().snapshot();
    assert_eq!(snapshot.error, None);
    assert_eq!(snapshot.status, BookSourceStatus::Ready);

    // 非法 JSON：固定中文提示，不暴露 serde 行列细节或内部前缀。
    assert!(host.sources_mut().import_json("not-json", 400).is_err());
    assert_eq!(
        host.sources().last_error(),
        Some("JSON 解析失败，请检查书源 JSON 格式")
    );
    assert!(!host
        .sources()
        .last_error()
        .unwrap()
        .contains("invalid input:"));
}

struct FailingRepo {
    list_message: Option<String>,
    update_message: String,
}

impl BookSourceRepository for FailingRepo {
    fn list_sources(&self) -> Result<Vec<BookSourceListItem>, ReadingError> {
        match &self.list_message {
            Some(message) => Err(ReadingError::Storage(message.clone())),
            None => Ok(Vec::new()),
        }
    }

    fn get_source(&self, _source_id: &str) -> Result<Option<BookSource>, ReadingError> {
        Ok(None)
    }

    fn upsert_import_draft(
        &self,
        _draft: &BookSourceDraft,
        _now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, ReadingError> {
        Err(ReadingError::Storage(self.update_message.clone()))
    }

    fn update_source(&self, _edit: &BookSourceEdit, _now_ms: i64) -> Result<(), ReadingError> {
        Err(ReadingError::Storage(self.update_message.clone()))
    }

    fn set_manual_order(&self, _source_id: &str, _manual_order: i64) -> Result<(), ReadingError> {
        Err(ReadingError::Storage(self.update_message.clone()))
    }

    fn set_source_pinned(&self, _source_id: &str, _pinned: bool) -> Result<i64, ReadingError> {
        Err(ReadingError::Storage(self.update_message.clone()))
    }
}

struct EmptyImport;

impl BookSourceImportPort for EmptyImport {
    fn parse_legado_json(&self, _json: &str) -> Result<BookSourceImportBatch, ReadingError> {
        Ok(BookSourceImportBatch {
            drafts: Vec::new(),
            issues: Vec::new(),
        })
    }
}

#[test]
fn feature_masks_storage_and_load_details_behind_safe_messages() {
    let secret = "SQLITE_BUSY: no such table: book_sources.secret_column";
    let repo = Arc::new(FailingRepo {
        list_message: None,
        update_message: secret.into(),
    });
    let mut feature = BookSourceFeature::new(
        ListBookSources::new(repo.clone()),
        ImportBookSources::new(Arc::new(EmptyImport), repo.clone()),
        UpdateBookSource::new(repo.clone()),
    );

    let edit = base_edit("id-1", "https://a.test");
    let error = feature.update_source(&edit, 100).unwrap_err();
    assert!(matches!(error, ReadingError::Storage(_)));
    assert_eq!(feature.last_error(), Some("保存书源失败，请稍后重试"));
    assert_eq!(
        feature.snapshot().error.as_deref(),
        Some("保存书源失败，请稍后重试")
    );
    assert!(!feature.last_error().unwrap().contains("SQLITE"));
    assert!(!feature.last_error().unwrap().contains("storage error:"));

    // 清错后投影为空。
    feature.clear_error();
    assert_eq!(feature.snapshot().error, None);

    // 加载失败同样只给安全中文提示。
    let failing_list = Arc::new(FailingRepo {
        list_message: Some("SQLITE_CORRUPT: secret table text".into()),
        update_message: secret.into(),
    });
    let mut load_feature = BookSourceFeature::new(
        ListBookSources::new(failing_list.clone()),
        ImportBookSources::new(Arc::new(EmptyImport), failing_list.clone()),
        UpdateBookSource::new(failing_list),
    );
    let state = load_feature.load();
    assert_eq!(state.error.as_deref(), Some("加载书源失败，请稍后重试"));
    assert!(!state.error.unwrap().contains("SQLITE"));
}
