use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use xy_domain::{JsEvaluator, JsRequest, SourcePhase, XyError};
use xy_js::QuickJsEvaluator;
use xy_net::{HttpRequest, HttpResponse};
use xy_reader_model::{
    Book, BookDiscoveryPort, BookSource, BookSourceDraft, BookSourceEdit, BookSourceListItem,
    BookSourceRepository, BookSourceType, BookSourceWriteOutcome, Chapter, ReadingError,
    SourceErrorKind, SourceRequestContext, LOCAL_TXT_SOURCE_KEY,
};
use xy_reader_store::{ChapterSourceAdapter, DataError};
use xy_source::{HttpFetcher, SourceEngine};

use super::chapter::LegacyChapterSource;
use super::discovery::LegacySourceDiscovery;
use super::mapping::decode_detail_key;

const GOOD_URL: &str = "https://good.test";
const BAD_URL: &str = "https://bad.test";
const OTHER_URL: &str = "https://other.test";

struct MemorySourceRepo {
    sources: Vec<BookSource>,
}

impl MemorySourceRepo {
    fn new(sources: Vec<BookSource>) -> Arc<Self> {
        Arc::new(Self { sources })
    }
}

impl BookSourceRepository for MemorySourceRepo {
    fn list_sources(&self) -> Result<Vec<BookSourceListItem>, ReadingError> {
        Ok(self
            .sources
            .iter()
            .cloned()
            .map(|source| BookSourceListItem {
                source,
                group_names: Vec::new(),
            })
            .collect())
    }

    fn get_source(&self, source_id: &str) -> Result<Option<BookSource>, ReadingError> {
        Ok(self
            .sources
            .iter()
            .find(|source| source.id == source_id)
            .cloned())
    }

    fn upsert_import_draft(
        &self,
        _draft: &BookSourceDraft,
        _now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, ReadingError> {
        Err(ReadingError::InvalidInput("read-only test repo".into()))
    }

    fn update_source(&self, _edit: &BookSourceEdit, _now_ms: i64) -> Result<(), ReadingError> {
        Err(ReadingError::InvalidInput("read-only test repo".into()))
    }

    fn set_manual_order(&self, _source_id: &str, _manual_order: i64) -> Result<(), ReadingError> {
        Err(ReadingError::InvalidInput("read-only test repo".into()))
    }

    fn set_source_pinned(&self, _source_id: &str, _pinned: bool) -> Result<i64, ReadingError> {
        Err(ReadingError::InvalidInput("read-only test repo".into()))
    }
}

struct MockFetcher<F> {
    handler: F,
}

impl<F> HttpFetcher for MockFetcher<F>
where
    F: Fn(&HttpRequest) -> Result<HttpResponse, XyError> + Send + Sync,
{
    fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError> {
        (self.handler)(req)
    }
}

fn engine_with<F>(handler: F) -> SourceEngine
where
    F: Fn(&HttpRequest) -> Result<HttpResponse, XyError> + Send + Sync + 'static,
{
    SourceEngine::with_fetcher(
        Arc::new(MockFetcher { handler }),
        None, // 仅用于无 JS 回归用例
    )
}

fn engine_with_js<F>(handler: F) -> SourceEngine
where
    F: Fn(&HttpRequest) -> Result<HttpResponse, XyError> + Send + Sync + 'static,
{
    xy_js::install_js_hook();
    let js: Arc<dyn JsEvaluator> = Arc::new(QuickJsEvaluator::new());
    SourceEngine::with_fetcher(Arc::new(MockFetcher { handler }), Some(js))
}

fn html_response(url: &str, body: &str) -> HttpResponse {
    HttpResponse {
        status: 200,
        final_url: url.to_string(),
        text: body.to_string(),
        bytes: body.len(),
        charset: "utf-8".to_string(),
        content_type: "text/html; charset=utf-8".to_string(),
        headers: Vec::new(),
    }
}

fn path_of(url: &str) -> &str {
    let without_query = url.split('?').next().unwrap_or(url);
    if let Some(scheme) = without_query.find("://") {
        let rest = &without_query[scheme + 3..];
        return match rest.find('/') {
            Some(index) => &rest[index..],
            None => "/",
        };
    }
    without_query
}

fn search_html() -> &'static str {
    r#"<html><body><div class="book"><h3>剑来</h3><span class="author">烽火戏诸侯</span><a href="/book/1">详情</a></div></body></html>"#
}

fn detail_html() -> &'static str {
    r#"<html><body><h1 class="title">剑来（详情）</h1><span class="author">烽火戏诸侯</span><span class="intro">大千世界，无奇不有。</span><a class="toc" href="/toc/1">目录</a></body></html>"#
}

fn toc_html() -> &'static str {
    r#"<html><body><div class="chapter"><a href="/ch/1">第一章 惊蛰</a></div><div class="chapter"><a href="/ch/opt,{&quot;headers&quot;:{&quot;Referer&quot;:&quot;r&quot;}}">第二章 开门</a></div></body></html>"#
}

fn content_html() -> &'static str {
    r#"<html><body><h1 class="ctitle">第一章 惊蛰</h1><div class="content"><p>这是用于验证正文适配器的第一段内容，确保清洗后的有效正文明显超过五十个字符。</p><p>这是第二段正文内容，继续补充字数并验证段落清洗与拼接后的结果能够稳定返回。</p></div></body></html>"#
}

fn has_options_header(req: &HttpRequest) -> bool {
    req.headers
        .iter()
        .any(|(name, value)| name.eq_ignore_ascii_case("referer") && value.trim() == "r")
}

fn default_handler(req: &HttpRequest) -> Result<HttpResponse, XyError> {
    match path_of(&req.url) {
        "/s" => Ok(html_response(&req.url, search_html())),
        "/book/1" => Ok(html_response(&req.url, detail_html())),
        "/toc/1" => Ok(html_response(&req.url, toc_html())),
        "/ch/1" => Ok(html_response(&req.url, content_html())),
        "/ch/opt" => {
            if has_options_header(req) {
                Ok(html_response(&req.url, content_html()))
            } else {
                Err(XyError::network(
                    &req.url,
                    Some(403),
                    "missing referer header",
                    false,
                ))
            }
        }
        "/fail" => Err(XyError::network(&req.url, Some(500), "mock 500", true)),
        _ => Err(XyError::network(&req.url, Some(404), "not found", false)),
    }
}

fn base_source(id: &str, source_url: &str, name: &str) -> BookSource {
    BookSource {
        id: id.to_string(),
        source_url: source_url.to_string(),
        name: name.to_string(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: false,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: format!("{source_url}/s?q={{{{key}}}}&page={{{{page}}}}"),
        rule_search_json: Some(
            json!({
                "bookList": "class.book",
                "name": "tag.h3@text",
                "author": "class.author@text",
                "bookUrl": "tag.a@href"
            })
            .to_string(),
        ),
        rule_explore_json: None,
        rule_book_info_json: Some(
            json!({
                "name": "class.title@text",
                "author": "class.author@text",
                "intro": "class.intro@text",
                "tocUrl": "class.toc@href"
            })
            .to_string(),
        ),
        rule_toc_json: Some(
            json!({
                "chapterList": "class.chapter",
                "chapterName": "tag.a@text",
                "chapterUrl": "tag.a@href"
            })
            .to_string(),
        ),
        rule_content_json: Some(
            json!({
                "content": "class.content@html",
                "title": "class.ctitle@text"
            })
            .to_string(),
        ),
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: String::new(),
        variable_comment: String::new(),
        created_at: 0,
        updated_at: 0,
    }
}

fn good_source() -> BookSource {
    base_source("good-id", GOOD_URL, "好源")
}

fn bad_source() -> BookSource {
    let mut source = base_source("bad-id", BAD_URL, "坏源");
    source.search_url = format!("{BAD_URL}/fail?q={{{{key}}}}&page={{{{page}}}}");
    source
}

fn default_ctx() -> SourceRequestContext {
    SourceRequestContext::default()
}

#[test]
fn search_aggregates_partial_success_and_all_failed_with_failures() {
    let repo = MemorySourceRepo::new(vec![good_source(), bad_source()]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with(default_handler), 2, 30_000);
    let ctx = default_ctx();
    let result = discovery.search_books("剑来", &ctx).unwrap();
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].name, "剑来");
    assert_eq!(result.items[0].source_key, GOOD_URL);
    assert_eq!(result.items[0].book_type, "text");
    let (source_id, book_url) = decode_detail_key(&result.items[0].detail_key).unwrap();
    assert_eq!(source_id, "good-id");
    assert_eq!(book_url, format!("{GOOD_URL}/book/1"));
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].source_key, BAD_URL);
    assert_eq!(result.failures[0].kind, SourceErrorKind::Network);
    assert!(result.failures[0].retryable);

    let repo = MemorySourceRepo::new(vec![bad_source()]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with(default_handler), 2, 30_000);
    let result = discovery.search_books("剑来", &ctx).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].kind, SourceErrorKind::Network);
}

#[test]
fn search_skips_fixture_and_non_text_sources() {
    let mut fixture = good_source();
    fixture.id = "fixture-id".into();
    fixture.source_url = "fixture://demo".into();
    let mut audio = good_source();
    audio.id = "audio-id".into();
    audio.source_url = "https://audio.test".into();
    audio.source_type = BookSourceType::Audio;

    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_handler = calls.clone();
    let repo = MemorySourceRepo::new(vec![fixture, audio]);
    let discovery = LegacySourceDiscovery::with_engine(
        repo,
        engine_with(move |req| {
            calls_for_handler.fetch_add(1, Ordering::SeqCst);
            default_handler(req)
        }),
        2,
        30_000,
    );
    let result = discovery.search_books("剑来", &default_ctx()).unwrap();
    assert!(result.items.is_empty());
    assert!(result.failures.is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    let err = discovery
        .fetch_chapters(
            "fixture://demo",
            "fixture://demo/book",
            None,
            &default_ctx(),
        )
        .unwrap_err();
    assert!(matches!(err, ReadingError::BookNotFound(_)));
}

#[test]
fn detail_toc_preserves_chapter_options_and_chapter_source_fetches_text() {
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo.clone(), engine_with(default_handler), 2, 30_000);
    let ctx = default_ctx();
    let search = discovery.search_books("剑来", &ctx).unwrap();
    let detail_key = search.items[0].detail_key.clone();
    let detail = discovery.load_book_detail(&detail_key, &ctx).unwrap();
    assert_eq!(detail.source_id.as_deref(), Some("good-id"));
    assert_eq!(detail.source_key, GOOD_URL);
    assert_eq!(detail.source_name, "好源");
    assert_eq!(detail.name, "剑来（详情）");
    assert_eq!(detail.author, "烽火戏诸侯");
    assert_eq!(detail.intro.as_deref(), Some("大千世界，无奇不有。"));
    assert_eq!(detail.book_url, format!("{GOOD_URL}/book/1"));
    assert_eq!(detail.toc_url, format!("{GOOD_URL}/toc/1"));
    assert_eq!(detail.chapters.len(), 2);
    assert_eq!(detail.chapters[0].url, format!("{GOOD_URL}/ch/1"));
    assert!(detail.chapters[1]
        .url
        .starts_with(&format!("{GOOD_URL}/ch/opt,")));
    assert!(detail.chapters[1].url.contains("\"Referer\":\"r\""));

    let chapters = discovery
        .fetch_chapters(GOOD_URL, &detail.book_url, Some(&detail.toc_url), &ctx)
        .unwrap();
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[1].url, detail.chapters[1].url);

    let chapter_source =
        LegacyChapterSource::with_engine(repo.clone(), engine_with(default_handler), 30_000);
    let book = Book::new(
        "剑来（详情）",
        "烽火戏诸侯",
        GOOD_URL,
        "好源",
        &detail.book_url,
        &detail.toc_url,
        0,
    );
    let plain = Chapter::new(book.id.clone(), 0, chapters[0].url.clone(), "第一章 惊蛰");
    let text = chapter_source.fetch_text(&book, &plain).unwrap();
    assert!(text.contains("这是用于验证正文适配器"));

    // 带 options 的章节：若适配器丢了 `,{json}`，mock 会因缺少 Referer 返回 403。
    let with_options = Chapter::new(book.id.clone(), 1, chapters[1].url.clone(), "第二章 开门");
    let text = chapter_source.fetch_text(&book, &with_options).unwrap();
    assert!(text.contains("这是第二段正文内容"));

    // 相同章节去掉 options 后应失败（证明上面的成功确实来自 options 透传）。
    let stripped = Chapter::new(
        book.id.clone(),
        1,
        format!("{GOOD_URL}/ch/opt"),
        "第二章 开门",
    );
    let error = chapter_source.fetch_text(&book, &stripped).unwrap_err();
    assert!(matches!(error, DataError::SourceFailure(f) if f.kind == SourceErrorKind::Network));
}

#[test]
fn invalid_detail_key_and_missing_or_disabled_source_are_explicit_errors() {
    let mut disabled = good_source();
    disabled.id = "disabled-id".into();
    disabled.source_url = "https://disabled.test".into();
    disabled.is_enabled = false;
    let repo = MemorySourceRepo::new(vec![good_source(), disabled]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with(default_handler), 2, 30_000);
    let ctx = default_ctx();
    assert!(matches!(
        discovery.load_book_detail("bad-key", &ctx),
        Err(ReadingError::InvalidInput(_))
    ));
    assert!(matches!(
        discovery.load_book_detail("[\"missing\",\"https://x.test/book\"]", &ctx),
        Err(ReadingError::BookNotFound(_))
    ));
    assert!(matches!(
        discovery.load_book_detail("[\"disabled-id\",\"https://disabled.test/book\"]", &ctx),
        Err(ReadingError::InvalidInput(_))
    ));
}

#[test]
fn toc_rule_failure_keeps_stage_field_and_snippet() {
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let discovery = LegacySourceDiscovery::with_engine(
        repo,
        engine_with(|req| match path_of(&req.url) {
            "/toc/1" => Ok(html_response(
                &req.url,
                "<html><body>empty toc page</body></html>",
            )),
            _ => default_handler(req),
        }),
        2,
        30_000,
    );
    let ctx = default_ctx();
    let search = discovery.search_books("剑来", &ctx).unwrap();
    let error = discovery
        .load_book_detail(&search.items[0].detail_key, &ctx)
        .unwrap_err();
    match error {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Rule);
            assert_eq!(failure.stage, "toc");
            assert_eq!(failure.field.as_deref(), Some("chapterList"));
            assert_eq!(failure.source_key, GOOD_URL);
            assert!(failure.response_snippet.is_some());
            assert!(!failure.retryable);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
}

#[test]
fn resolve_book_url_prefers_pattern_match_then_falls_back_and_rejects_invalid_pattern() {
    let mut matched = good_source();
    matched.book_url_pattern = r"^https://good\.test/book/".into();
    let mut other = base_source("other-id", OTHER_URL, "另一源");
    other.book_url_pattern = r"^https://other\.test/".into();
    let repo = MemorySourceRepo::new(vec![matched, other.clone()]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with(default_handler), 2, 30_000);
    let ctx = default_ctx();

    let detail = discovery
        .resolve_book_url(&format!("{GOOD_URL}/book/1"), &ctx)
        .unwrap();
    assert_eq!(detail.source_key, GOOD_URL);

    // 无匹配 pattern 时按源顺序回退尝试。
    let detail = discovery
        .resolve_book_url("https://unknown.test/book/1", &ctx)
        .unwrap();
    assert_eq!(detail.source_key, GOOD_URL);

    // 仅非法 pattern 源：不静默成功，返回 Rule/bookUrlPattern 失败。
    let mut invalid = base_source("invalid-id", OTHER_URL, "坏规则源");
    invalid.book_url_pattern = "[".into();
    let repo = MemorySourceRepo::new(vec![invalid]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with(default_handler), 2, 30_000);
    match discovery
        .resolve_book_url(&format!("{OTHER_URL}/book/1"), &ctx)
        .unwrap_err()
    {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Rule);
            assert_eq!(failure.stage, "resolve");
            assert_eq!(failure.field.as_deref(), Some("bookUrlPattern"));
            assert_eq!(failure.source_key, OTHER_URL);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
}

#[test]
fn timeout_and_cancel_map_to_structured_failures() {
    let slow_engine = || {
        engine_with(|req| {
            thread::sleep(Duration::from_millis(120));
            default_handler(req)
        })
    };

    // 搜索：单源超时保留在 Ok(...).failures，不拖垮整体。
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let discovery = LegacySourceDiscovery::with_engine(repo, slow_engine(), 2, 30_000);
    let ctx = SourceRequestContext::new(25);
    let started = Instant::now();
    let result = discovery.search_books("剑来", &ctx).unwrap();
    assert!(started.elapsed() < Duration::from_millis(110));
    assert!(result.items.is_empty());
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].kind, SourceErrorKind::Timeout);
    assert!(result.failures[0].timed_out);

    // 直接目录调用：超时返回 SourceFailed(Timeout, timed_out)。
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let discovery = LegacySourceDiscovery::with_engine(repo, slow_engine(), 2, 30_000);
    let started = Instant::now();
    let toc_url = format!("{GOOD_URL}/toc/1");
    let error = discovery
        .fetch_chapters(
            GOOD_URL,
            &format!("{GOOD_URL}/book/1"),
            Some(&toc_url),
            &ctx,
        )
        .unwrap_err();
    assert!(started.elapsed() < Duration::from_millis(110));
    match error {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Timeout);
            assert_eq!(failure.stage, "toc");
            assert!(failure.timed_out);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }

    // 预取消：搜索与目录都返回 Cancelled，不再等待 mock 的 120ms。
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let discovery = LegacySourceDiscovery::with_engine(repo, slow_engine(), 2, 30_000);
    let ctx = SourceRequestContext::default();
    ctx.cancel.cancel();
    let started = Instant::now();
    match discovery.search_books("剑来", &ctx).unwrap_err() {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Cancelled);
            assert!(!failure.retryable);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
    match discovery
        .fetch_chapters(
            GOOD_URL,
            &format!("{GOOD_URL}/book/1"),
            Some(&toc_url),
            &ctx,
        )
        .unwrap_err()
    {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Cancelled);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
    assert!(started.elapsed() < Duration::from_millis(80));
}

#[test]
fn chapter_adapter_rejects_fixture_and_missing_source() {
    let repo = MemorySourceRepo::new(vec![good_source()]);
    let chapter_source =
        LegacyChapterSource::with_engine(repo, engine_with(default_handler), 30_000);
    let fixture_book = Book::new(
        "示例",
        "作者",
        "fixture://demo",
        "星阅示例源",
        "fixture://demo/book",
        "fixture://demo/toc",
        0,
    );
    let chapter = Chapter::new(fixture_book.id.clone(), 0, "fixture://demo/ch/1", "第一章");
    assert!(matches!(
        chapter_source.fetch_text(&fixture_book, &chapter),
        Err(DataError::Invalid(_))
    ));

    let missing_book = Book::new(
        "无源",
        "作者",
        "https://missing.test",
        "不存在",
        "https://missing.test/book",
        "https://missing.test/toc",
        0,
    );
    let chapter = Chapter::new(
        missing_book.id.clone(),
        0,
        "https://missing.test/ch/1",
        "第一章",
    );
    assert!(matches!(
        chapter_source.fetch_text(&missing_book, &chapter),
        Err(DataError::Source(_))
    ));
    // 保持总超时常量与本地键对齐（防止被误当作在线书源）。
    assert!(!LOCAL_TXT_SOURCE_KEY.starts_with("http"));
}

fn js_source() -> BookSource {
    let mut source = base_source("js-id", GOOD_URL, "JS 源");
    source.search_url =
        format!(r#"@js:"{GOOD_URL}/s?q=" + encodeURIComponent(key) + "&page=" + page"#);
    source.rule_search_json = Some(
        json!({
            "bookList": "class.book",
            "name": "class.book@tag.h3@text@js:result + '·JS'",
            "author": "class.author@text@js:'作者:' + result",
            "bookUrl": "tag.a@href"
        })
        .to_string(),
    );
    source.rule_book_info_json = Some(
        json!({
            "name": "class.title@text@js:result + '·JS'",
            "author": "class.author@text",
            "intro": "class.intro@text",
            "tocUrl": "class.toc@href"
        })
        .to_string(),
    );
    source.rule_toc_json = Some(
        json!({
            "chapterList": "class.chapter",
            "chapterName": "tag.a@text@js:result + '·JS'",
            "chapterUrl": "tag.a@href"
        })
        .to_string(),
    );
    source.rule_content_json = Some(
        json!({
            "content": "class.content@html@js:result + '<p>JS正文追加：这一段由内容规则脚本生成，用于验证正文规则脚本链路。</p>'",
            "title": "class.ctitle@text@js:result + '·JS'"
        })
        .to_string(),
    );
    source
}

#[test]
fn js_rules_execute_for_search_url_and_all_rule_stages() {
    let repo = MemorySourceRepo::new(vec![js_source()]);
    let discovery = LegacySourceDiscovery::with_engine(
        repo.clone(),
        engine_with_js(default_handler),
        2,
        30_000,
    );
    let ctx = default_ctx();

    let search = discovery.search_books("剑来", &ctx).unwrap();
    assert!(search.failures.is_empty(), "failures={:?}", search.failures);
    assert_eq!(search.items.len(), 1);
    assert_eq!(search.items[0].name, "剑来·JS");
    assert_eq!(search.items[0].author, "作者:烽火戏诸侯");

    let detail = discovery
        .load_book_detail(&search.items[0].detail_key, &ctx)
        .unwrap();
    assert_eq!(detail.name, "剑来（详情）·JS");
    assert_eq!(detail.chapters.len(), 2);
    assert_eq!(detail.chapters[0].title, "第一章 惊蛰·JS");

    let chapters = discovery
        .fetch_chapters(GOOD_URL, &detail.book_url, Some(&detail.toc_url), &ctx)
        .unwrap();
    assert_eq!(chapters[0].title, "第一章 惊蛰·JS");

    let chapter_source =
        LegacyChapterSource::with_engine(repo, engine_with_js(default_handler), 30_000);
    let book = Book::new(
        "剑来（详情）·JS",
        "烽火戏诸侯",
        GOOD_URL,
        "JS 源",
        &detail.book_url,
        &detail.toc_url,
        0,
    );
    let chapter = Chapter::new(
        book.id.clone(),
        0,
        chapters[0].url.clone(),
        &chapters[0].title,
    );
    let text = chapter_source.fetch_text(&book, &chapter).unwrap();
    assert!(text.contains("JS正文追加"), "text={text}");
}

#[test]
fn js_exceptions_map_to_script_not_rule() {
    // 1) URL 级 @js: 异常（走 JsEvaluator -> XyError::Script）
    let mut url_source = good_source();
    url_source.search_url = "@js:(function(){ throw new Error('url-boom') })()".to_string();
    let repo = MemorySourceRepo::new(vec![url_source]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with_js(default_handler), 2, 30_000);
    let result = discovery.search_books("剑来", &default_ctx()).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.failures.len(), 1);
    let failure = &result.failures[0];
    assert_eq!(failure.kind, SourceErrorKind::Script);
    assert_eq!(failure.stage, "search");
    assert!(
        failure.message.contains("url-boom"),
        "{:?}",
        failure.message
    );
    assert!(failure
        .rule
        .as_deref()
        .is_some_and(|rule| rule.contains("url-boom")));

    // 2) 字段级 @js: 异常（规则钩子返回带前缀错误 -> XyError::rule 转 Script）
    let mut field_source = good_source();
    field_source.rule_search_json = Some(
        json!({
            "bookList": "class.book",
            "name": "class.book@tag.h3@text@js:(function(){ throw new Error('field-boom') })()",
            "author": "class.author@text",
            "bookUrl": "tag.a@href"
        })
        .to_string(),
    );
    let repo = MemorySourceRepo::new(vec![field_source]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with_js(default_handler), 2, 30_000);
    let result = discovery.search_books("剑来", &default_ctx()).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.failures.len(), 1);
    let failure = &result.failures[0];
    assert_eq!(failure.kind, SourceErrorKind::Script);
    assert_eq!(failure.stage, "search");
    assert!(
        failure.message.contains("field-boom"),
        "{:?}",
        failure.message
    );
    assert!(failure
        .rule
        .as_deref()
        .is_some_and(|rule| rule.contains("field-boom")));
}

#[test]
fn js_timeout_and_cancel_are_bounded_with_short_injection() {
    // 1) JS 执行器基线 3s；测试用短 timeout 注入验证超时 -> Script。
    assert_eq!(xy_js::DEFAULT_TIMEOUT_MS, 3_000);
    let evaluator = QuickJsEvaluator::new();
    let mut req = JsRequest::new("while(true){}", SourcePhase::Search, json!({}));
    req.timeout_ms = 50;
    let started = Instant::now();
    let err = evaluator.eval(req).unwrap_err();
    assert!(matches!(err, XyError::Script { .. }), "err={err:?}");
    assert!(started.elapsed() < Duration::from_millis(800));

    // 2) 源任务短超时注入：目录规则死循环由 cancel 令牌中断，适配器按 Timeout 返回。
    let mut looping = good_source();
    looping.rule_toc_json = Some(
        json!({
            "chapterList": "class.chapter",
            "chapterName": "@js:while(true){}",
            "chapterUrl": "tag.a@href"
        })
        .to_string(),
    );
    let repo = MemorySourceRepo::new(vec![looping]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with_js(default_handler), 2, 30_000);
    let ctx = SourceRequestContext::new(60);
    let started = Instant::now();
    let toc_url = format!("{GOOD_URL}/toc/1");
    let error = discovery
        .fetch_chapters(
            GOOD_URL,
            &format!("{GOOD_URL}/book/1"),
            Some(&toc_url),
            &ctx,
        )
        .unwrap_err();
    assert!(started.elapsed() < Duration::from_millis(700));
    match error {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(
                failure.kind,
                SourceErrorKind::Timeout,
                "failure={failure:?}"
            );
            assert!(failure.timed_out);
            assert_eq!(failure.stage, "toc");
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }

    // 3) 父取消传播到 URL @js: 求值：不等待 JS 自身 3s 超时，快速返回 Cancelled。
    let mut cancel_source = good_source();
    cancel_source.search_url = "@js:while(true){}".to_string();
    let repo = MemorySourceRepo::new(vec![cancel_source]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with_js(default_handler), 2, 30_000);
    let ctx = default_ctx();
    let cancel = ctx.cancel.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(40));
        cancel.cancel();
    });
    let started = Instant::now();
    match discovery.search_books("剑来", &ctx).unwrap_err() {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(failure.kind, SourceErrorKind::Cancelled);
            assert!(!failure.retryable);
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
    handle.join().unwrap();
    assert!(started.elapsed() < Duration::from_millis(700));

    // 4) 规则钩子内的 JS 死循环同样响应取消（目录任务快速返回 Cancelled）。
    let mut cancel_source = good_source();
    cancel_source.rule_toc_json = Some(
        json!({
            "chapterList": "class.chapter",
            "chapterName": "@js:while(true){}",
            "chapterUrl": "tag.a@href"
        })
        .to_string(),
    );
    let repo = MemorySourceRepo::new(vec![cancel_source]);
    let discovery =
        LegacySourceDiscovery::with_engine(repo, engine_with_js(default_handler), 2, 30_000);
    let ctx = default_ctx();
    let cancel = ctx.cancel.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(40));
        cancel.cancel();
    });
    let started = Instant::now();
    match discovery
        .fetch_chapters(
            GOOD_URL,
            &format!("{GOOD_URL}/book/1"),
            Some(&toc_url),
            &ctx,
        )
        .unwrap_err()
    {
        ReadingError::SourceFailed { failure } => {
            assert_eq!(
                failure.kind,
                SourceErrorKind::Cancelled,
                "failure={failure:?}"
            );
        }
        other => panic!("expected SourceFailed, got {other:?}"),
    }
    handle.join().unwrap();
    assert!(started.elapsed() < Duration::from_millis(700));
}
