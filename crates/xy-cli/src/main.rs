//! 星阅命令行调试入口（T14）：单命令 5 链路 + `chain` 串联 + 离线回放 manifest。
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Map, Value};
use xy_domain::{BookSource, CancelToken, JsEvaluator, ReplaceRule, ReplaceScope, XyError};
use xy_js::QuickJsEvaluator;
use xy_net::{HttpRequest, HttpResponse};
use xy_source::{
    ContentOutcome, DetailOutcome, HttpFetcher, SearchBatchOptions, SearchOutcome, SourceEngine,
    TocOutcome,
};

fn main() -> ExitCode {
    match run() {
        Ok((value, ok)) => {
            println!("{}", serde_json::to_string_pretty(&value).unwrap());
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(msg) => {
            eprintln!("xy-cli: {msg}");
            ExitCode::from(2)
        }
    }
}

struct ParsedArgs {
    opts: HashMap<String, String>,
    bools: HashMap<String, bool>,
}

impl ParsedArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut opts = HashMap::new();
        let mut bools = HashMap::new();
        let mut i = 0usize;
        while i < args.len() {
            let a = &args[i];
            if !a.starts_with("--") {
                return Err(format!("无法识别的参数: {a}"));
            }
            let key = a.trim_start_matches("--").to_string();
            if matches!(key.as_str(), "no-explore-fallback" | "resume" | "help") {
                bools.insert(key, true);
                i += 1;
                continue;
            }
            if i + 1 >= args.len() || args[i + 1].starts_with("--") {
                return Err(format!("参数 --{key} 缺少值"));
            }
            opts.insert(key, args[i + 1].clone());
            i += 2;
        }
        Ok(Self { opts, bools })
    }
    fn get(&self, key: &str) -> Option<&str> {
        self.opts.get(key).map(String::as_str)
    }
    fn req(&self, key: &str) -> Result<&str, String> {
        self.get(key).ok_or_else(|| format!("缺少必填参数 --{key}"))
    }
    fn flag(&self, key: &str) -> bool {
        self.bools.get(key).copied().unwrap_or(false)
    }
}

/// 离线回放 fetcher：按 manifest 的 URL 精确/前缀匹配返回本地录制响应，不访问网络。
struct ReplayFetcher {
    entries: Vec<ReplayEntry>,
}

struct ReplayEntry {
    url: String,
    prefix: bool,
    status: u16,
    content_type: String,
    charset: String,
    body: String,
}

#[derive(serde::Deserialize)]
struct ReplayManifest {
    #[serde(default)]
    responses: Vec<ReplayEntryJson>,
}

#[derive(serde::Deserialize)]
struct ReplayEntryJson {
    url: String,
    #[serde(default)]
    prefix: bool,
    #[serde(default = "default_status")]
    status: u16,
    #[serde(default)]
    content_type: Option<String>,
    #[serde(default)]
    charset: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

fn default_status() -> u16 {
    200
}

impl ReplayFetcher {
    fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("读取回放 manifest 失败: {e}"))?;
        let manifest: ReplayManifest =
            serde_json::from_str(&text).map_err(|e| format!("解析回放 manifest 失败: {e}"))?;
        let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
        let mut entries = Vec::new();
        for item in manifest.responses {
            let body = if let Some(body) = item.body {
                body
            } else if let Some(file) = item.file {
                let p = PathBuf::from(&file);
                let full = if p.is_absolute() { p } else { base_dir.join(p) };
                fs::read_to_string(&full)
                    .map_err(|e| format!("读取回放文件 {} 失败: {e}", full.display()))?
            } else {
                return Err(format!("回放条目 {} 缺少 file/body", item.url));
            };
            entries.push(ReplayEntry {
                url: item.url,
                prefix: item.prefix,
                status: item.status,
                content_type: item
                    .content_type
                    .unwrap_or_else(|| "text/html; charset=utf-8".into()),
                charset: item.charset.unwrap_or_else(|| "utf-8".into()),
                body,
            });
        }
        Ok(Self { entries })
    }
}

impl HttpFetcher for ReplayFetcher {
    fn fetch(&self, req: &HttpRequest) -> Result<HttpResponse, XyError> {
        if req
            .cancel
            .as_ref()
            .map(|c| c.is_cancelled())
            .unwrap_or(false)
        {
            return Err(XyError::Cancelled);
        }
        // 精确匹配优先于前缀匹配，避免前缀条目吞掉更具体的 URL。
        let exact = self.entries.iter().find(|e| !e.prefix && e.url == req.url);
        let prefix = if exact.is_none() {
            self.entries
                .iter()
                .find(|e| e.prefix && req.url.starts_with(&e.url))
        } else {
            None
        };
        if let Some(entry) = exact.or(prefix) {
            return Ok(HttpResponse {
                status: entry.status,
                final_url: req.url.clone(),
                text: entry.body.clone(),
                bytes: entry.body.len(),
                charset: entry.charset.clone(),
                content_type: entry.content_type.clone(),
                headers: vec![("content-type".into(), entry.content_type.clone())],
            });
        }
        Err(XyError::Network {
            status: Some(404),
            url: req.url.clone(),
            message: "replay_miss（manifest 未匹配该 URL）".into(),
            retryable: false,
        })
    }
}

fn load_sources(path: &Path) -> Result<Vec<BookSource>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读取书源文件失败: {e}"))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("解析书源 JSON 失败: {e}"))?;
    let items: Vec<Value> = match value {
        Value::Array(a) => a,
        Value::Object(mut o) => {
            if let Some(Value::Array(a)) = o.remove("sources") {
                a
            } else {
                vec![Value::Object(o)]
            }
        }
        _ => return Err("书源文件必须是对象或数组".into()),
    };
    let mut out = Vec::new();
    for item in items {
        if item.get("bookSourceUrl").is_some() {
            let src = xy_storage::parse_legado_source(&item)
                .map_err(|e| format!("解析 Legado 书源失败: {e}"))?;
            out.push(src);
        } else {
            let src: BookSource =
                serde_json::from_value(item).map_err(|e| format!("解析内部书源失败: {e}"))?;
            out.push(src);
        }
    }
    if out.is_empty() {
        return Err("书源文件为空".into());
    }
    Ok(out)
}

fn load_replace_rules(path: Option<&Path>) -> Result<Vec<ReplaceRule>, String> {
    let Some(path) = path else {
        return Ok(Vec::new());
    };
    let text = fs::read_to_string(path).map_err(|e| format!("读取替换规则文件失败: {e}"))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("解析替换规则 JSON 失败: {e}"))?;
    let arr = match value {
        Value::Array(a) => a,
        Value::Object(mut o) => match o.remove("rules") {
            Some(Value::Array(a)) => a,
            _ => return Err("替换规则文件必须是数组或 {\"rules\": [...]}".into()),
        },
        _ => return Err("替换规则文件格式错误".into()),
    };
    let mut out = Vec::new();
    for v in arr {
        let obj = v.as_object().ok_or("替换规则条目必须是对象")?;
        let pattern = obj
            .get("pattern")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let scope = match obj.get("scope").and_then(Value::as_str).unwrap_or("all") {
            "title" => ReplaceScope::Title,
            "content" => ReplaceScope::Content,
            "all" | "" => ReplaceScope::All,
            other => return Err(format!("未知替换作用域: {other}")),
        };
        out.push(ReplaceRule {
            id: obj.get("id").and_then(Value::as_i64),
            name: obj
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            group_name: obj
                .get("group_name")
                .and_then(Value::as_str)
                .map(String::from),
            pattern,
            replacement: obj
                .get("replacement")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            is_regex: obj
                .get("is_regex")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            scope,
            enabled: obj.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            sort_order: obj.get("sort_order").and_then(Value::as_i64).unwrap_or(0),
            raw_json: obj
                .get("raw_json")
                .and_then(Value::as_str)
                .unwrap_or("{}")
                .to_string(),
        });
    }
    Ok(out)
}

fn build_engine(args: &ParsedArgs) -> Result<SourceEngine, String> {
    let js: Option<Arc<dyn JsEvaluator>> = Some(Arc::new(QuickJsEvaluator::new()));
    let engine = if let Some(replay) = args.get("replay") {
        let fetcher = ReplayFetcher::load(Path::new(replay))?;
        SourceEngine::with_fetcher(Arc::new(fetcher), js)
    } else {
        SourceEngine::permissive(js).map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))?
    };
    let rules = load_replace_rules(args.get("replace-rules").map(Path::new))?;
    Ok(engine.with_replace_rules(rules))
}

fn pick_source(path: &str, idx: usize) -> Result<BookSource, String> {
    let sources = load_sources(Path::new(path))?;
    sources
        .get(idx)
        .cloned()
        .ok_or_else(|| format!("书源索引 {idx} 越界（共 {} 条）", sources.len()))
}

fn parse_fallback(args: &ParsedArgs) -> Vec<String> {
    args.get("fallback")
        .map(|s| {
            s.split(',')
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_batch_options(args: &ParsedArgs) -> Result<SearchBatchOptions, String> {
    let mut opts = SearchBatchOptions {
        fallback_keys: parse_fallback(args),
        ..Default::default()
    };
    if let Some(ms) = args.get("timeout-ms") {
        let ms: u64 = ms
            .parse()
            .map_err(|_| "--timeout-ms 必须是整数".to_string())?;
        opts.per_source_timeout = Duration::from_millis(ms.max(1));
    }
    if let Some(n) = args.get("concurrency") {
        let n: usize = n
            .parse()
            .map_err(|_| "--concurrency 必须是正整数".to_string())?;
        opts.max_concurrency = n.max(1);
    }
    opts.explore_fallback = !args.flag("no-explore-fallback");
    Ok(opts)
}

fn parse_page(args: &ParsedArgs) -> Result<i64, String> {
    match args.get("page") {
        Some(p) => p.parse().map_err(|_| "--page 必须是整数".to_string()),
        None => Ok(1),
    }
}

fn parse_num(args: &ParsedArgs, key: &str, default: usize) -> Result<usize, String> {
    match args.get(key) {
        Some(p) => p.parse().map_err(|_| format!("--{key} 必须是非负整数")),
        None => Ok(default),
    }
}

fn run() -> Result<(Value, bool), String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = argv.first().cloned() else {
        return Err(usage());
    };
    if cmd == "--help" || cmd == "-h" || cmd == "help" {
        return Ok((json!({"usage": usage()}), true));
    }
    let args = ParsedArgs::parse(&argv[1..])?;
    if args.flag("help") {
        return Ok((json!({"usage": usage()}), true));
    }
    if cmd == "read" {
        return run_read(&args);
    }
    let engine = build_engine(&args)?;
    match cmd.as_str() {
        "search" => {
            let source = pick_source(args.req("source")?, parse_num(&args, "source-index", 0)?)?;
            let key = args.get("key").unwrap_or("剑来");
            let page = parse_page(&args)?;
            let opts = parse_batch_options(&args)?;
            let outcome = engine
                .search_batch(
                    std::slice::from_ref(&source),
                    key,
                    page,
                    &opts,
                    CancelToken::new(),
                )
                .map_err(|e| format!("搜索失败: {e}"))?;
            let ok = outcome.succeeded_sources > 0;
            Ok((serde_json::to_value(outcome).unwrap(), ok))
        }
        "explore" => {
            let source = pick_source(args.req("source")?, parse_num(&args, "source-index", 0)?)?;
            let page = parse_page(&args)?;
            let entry = parse_num(&args, "entry-index", 0)? as usize;
            let out = engine.explore(&source, page, entry, CancelToken::new());
            Ok(wrap_outcome(out))
        }
        "detail" => {
            let source = pick_source(args.req("source")?, parse_num(&args, "source-index", 0)?)?;
            let book_url = args.req("book-url")?;
            Ok(wrap_outcome(engine.detail(
                &source,
                book_url,
                CancelToken::new(),
            )))
        }
        "toc" => {
            let source = pick_source(args.req("source")?, parse_num(&args, "source-index", 0)?)?;
            let book_url = args.req("book-url")?;
            let toc_url = args.get("toc-url");
            Ok(wrap_outcome(engine.toc(
                &source,
                book_url,
                toc_url,
                CancelToken::new(),
            )))
        }
        "content" => {
            let source = pick_source(args.req("source")?, parse_num(&args, "source-index", 0)?)?;
            let book_url = args.req("book-url")?;
            let chapter_url = args.req("chapter-url")?;
            let title = args.get("title").unwrap_or("");
            let chapter_options: Option<Value> = match args.get("chapter-options") {
                Some(s) => Some(
                    serde_json::from_str(s)
                        .map_err(|e| format!("--chapter-options 不是合法 JSON: {e}"))?,
                ),
                None => None,
            };
            Ok(wrap_outcome(engine.content(
                &source,
                book_url,
                chapter_url,
                title,
                chapter_options.as_ref(),
                CancelToken::new(),
            )))
        }
        "chain" => run_chain(&engine, &args),
        other => Err(format!("未知命令 {other}\n{}", usage())),
    }
}

fn usage() -> String {
    "xy-cli <search|explore|detail|toc|content|chain|read> --source <file> [--source-index N] [--key K] [--fallback a,b] [--page N] [--timeout-ms MS] [--concurrency N] [--no-explore-fallback] [--book-url URL] [--toc-url URL] [--chapter-url URL] [--title T] [--chapter-options JSON] [--detail-attempts N] [--replace-rules FILE] [--replay MANIFEST] | read --txt <file> --db <sqlite> [--font FILE] [--resume] [--chapter N] [--offset N] [--pages N] [--theme paper|sepia|dark] [--width W] [--height H]".into()
}

/// T18 阅读服务 CLI：本地 TXT 打开→布局→分页→光栅事件流，并读写 SQLite 进度。
/// 每次进程退出都会 shutdown flush；`--resume` 从上次进度恢复，用于跨进程验证。
fn run_read(args: &ParsedArgs) -> Result<(Value, bool), String> {
    let txt = args.req("txt")?;
    let db = args.req("db")?;
    let font_path = args.get("font").map(str::to_string).unwrap_or_else(|| {
        format!(
            "{}/../../assets/fonts/XingYueTestSans.otf",
            env!("CARGO_MANIFEST_DIR")
        )
    });
    let font = fs::read(&font_path).map_err(|e| format!("读取字体 {font_path} 失败: {e}"))?;

    let storage = xy_storage::Storage::open(db).map_err(|e| format!("打开数据库失败: {e}"))?;
    let source =
        xy_reader::LocalBookSource::open(txt, &xy_reader_local::LocalOpenOptions::default())
            .map_err(|e| format!("打开本地书失败: {e}"))?;
    let title = source.title();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let book_id = source
        .register_in_storage(&storage, now_ms)
        .map_err(|e| format!("本地书入库失败: {e}"))?;

    let mut layout = xy_reader::LayoutOptions::default();
    if let Some(w) = args.get("width") {
        let width: f32 = w.parse().map_err(|_| "--width 必须是数字".to_string())?;
        let height: f32 = args
            .get("height")
            .map(|h| h.parse().map_err(|_| "--height 必须是数字".to_string()))
            .transpose()?
            .unwrap_or(layout.viewport.1);
        layout = layout.with_viewport(width, height);
    }
    let theme = match args.get("theme").unwrap_or("paper") {
        "paper" => xy_reader::RenderTheme::paper(),
        "sepia" => xy_reader::RenderTheme::sepia(),
        "dark" => xy_reader::RenderTheme::dark(),
        other => return Err(format!("未知主题 {other}（可选 paper/sepia/dark）")),
    };

    let mut service = xy_reader::ReadingService::new(
        &font,
        Box::new(source),
        xy_reader::ReaderConfig::new(book_id, title)
            .with_device_id("xy-cli")
            .with_layout(layout)
            .with_theme(theme),
        Box::new(storage),
    )
    .map_err(|e| format!("创建阅读服务失败: {e}"))?;

    let resumed = args.flag("resume");
    let opened = if resumed {
        service.open_resumed()
    } else {
        let chapter = parse_num(args, "chapter", 0)?;
        let offset = parse_num(args, "offset", 0)?;
        service.open_chapter(chapter, offset)
    }
    .map_err(|e| format!("打开章节失败: {e}"))?;

    let pages = parse_num(args, "pages", 1)?;
    let mut events = vec![json!({
        "kind": "chapter_opened",
        "chapter_idx": opened.chapter_idx,
        "title": opened.title,
        "page": opened.page,
        "page_count": opened.page_count,
        "char_count": opened.char_count,
    })];
    let remaining = opened.page_count.saturating_sub(opened.page);
    for page in opened.page..opened.page + pages.min(remaining) {
        let rendered = service
            .render_page(page)
            .map_err(|e| format!("渲染第 {page} 页失败: {e}"))?;
        events.push(json!({
            "kind": "page_rendered",
            "chapter_idx": rendered.chapter_idx,
            "page": rendered.page,
            "page_count": rendered.page_count,
            "char_offset": rendered.char_offset,
            "cached": rendered.cached,
            "frame_width": rendered.frame.width,
            "frame_height": rendered.frame.height,
            "frame_bytes": rendered.frame.rgba.len(),
        }));
    }
    let view_model = service.view_model();
    let saved = service
        .shutdown()
        .map_err(|e| format!("退出 flush 失败: {e}"))?;
    Ok((
        json!({
            "ok": true,
            "data": {
                "book_id": book_id,
                "resumed": resumed,
                "opened": opened,
                "view_model": view_model,
                "events": events,
                "progress_saved": saved,
            }
        }),
        true,
    ))
}

fn wrap_outcome<T: Serialize>(out: Result<T, XyError>) -> (Value, bool) {
    match out {
        Ok(v) => (json!({"ok": true, "data": v}), true),
        Err(e) => (json!({"ok": false, "error": e}), false),
    }
}

fn stage_json<T: Serialize>(out: &Result<T, XyError>) -> Value {
    match out {
        Ok(v) => json!({"ok": true, "data": v}),
        Err(e) => json!({"ok": false, "error": e}),
    }
}

fn run_chain(engine: &SourceEngine, args: &ParsedArgs) -> Result<(Value, bool), String> {
    let source = pick_source(args.req("source")?, parse_num(args, "source-index", 0)?)?;
    let key = args.get("key").unwrap_or("剑来");
    let page = parse_page(args)?;
    let fallback = parse_fallback(args);

    let search_present = source
        .search_url
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let search_out: Result<SearchOutcome, XyError> = if search_present {
        engine.search_with_fallback(&source, key, &fallback, page, CancelToken::new())
    } else {
        Err(XyError::rule(
            xy_domain::SourcePhase::Search,
            "searchUrl",
            "",
            "未配置 searchUrl",
            "",
        ))
    };

    let explore_present = source
        .explore_url
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let explore_out: Result<SearchOutcome, XyError> = if explore_present {
        engine.explore(&source, page, 0, CancelToken::new())
    } else {
        Err(XyError::rule(
            xy_domain::SourcePhase::Explore,
            "exploreUrl",
            "",
            "未配置 exploreUrl",
            "",
        ))
    };

    // 详情/目录/正文候选：搜索条目在前、发现条目在后，按 book_url 去重；首条详情失败时继续尝试后续候选。
    let mut catalog: Vec<xy_domain::SearchItem> = Vec::new();
    let mut seen_urls = std::collections::HashSet::new();
    for item in search_out
        .as_ref()
        .ok()
        .into_iter()
        .flat_map(|o| o.items.iter())
        .chain(
            explore_out
                .as_ref()
                .ok()
                .into_iter()
                .flat_map(|o| o.items.iter()),
        )
    {
        if seen_urls.insert(item.book_url.trim().to_string()) {
            catalog.push(item.clone());
        }
    }
    let max_attempts = parse_num(args, "detail-attempts", 3)?.max(1);

    let mut chosen_book: Option<xy_domain::SearchItem> = None;
    let mut detail_out: Result<DetailOutcome, XyError> = Err(XyError::rule(
        xy_domain::SourcePhase::Detail,
        "bookList",
        "",
        "搜索与发现均无书籍，无法继续详情/目录/正文",
        "",
    ));
    for book in catalog.iter().take(max_attempts) {
        let attempt = engine.detail(&source, &book.book_url, CancelToken::new());
        if attempt.is_ok() {
            chosen_book = Some(book.clone());
            detail_out = attempt;
            break;
        }
        detail_out = attempt;
    }

    let (toc_out, content_out): (Result<TocOutcome, XyError>, Result<ContentOutcome, XyError>) =
        if let Some(book) = &chosen_book {
            let toc = match &detail_out {
                Ok(d) => {
                    let toc_url = d.toc_url.trim();
                    let toc_url_opt = if toc_url.is_empty() {
                        None
                    } else {
                        Some(toc_url)
                    };
                    engine.toc(&source, &book.book_url, toc_url_opt, CancelToken::new())
                }
                Err(e) => Err(XyError::rule(
                    xy_domain::SourcePhase::Toc,
                    "tocUrl",
                    "",
                    format!("详情失败，无法读取目录: {e}"),
                    "",
                )),
            };
            let content = match &toc {
                Ok(t) => {
                    let idx = t.chapters.iter().position(|c| !c.is_volume).unwrap_or(0);
                    match t.chapters.get(idx) {
                        Some(ch) => engine.content(
                            &source,
                            &book.book_url,
                            &ch.url,
                            &ch.title,
                            t.chapter_options.get(idx),
                            CancelToken::new(),
                        ),
                        None => Err(XyError::rule(
                            xy_domain::SourcePhase::Content,
                            "chapterList",
                            "",
                            "目录为空，无法读取正文",
                            "",
                        )),
                    }
                }
                Err(e) => Err(XyError::rule(
                    xy_domain::SourcePhase::Content,
                    "chapterList",
                    "",
                    format!("目录失败，无法读取正文: {e}"),
                    "",
                )),
            };
            (toc, content)
        } else {
            let err = || {
                XyError::rule(
                    xy_domain::SourcePhase::Toc,
                    "chapterList",
                    "",
                    "没有任何候选书详情读取成功，无法继续目录/正文",
                    "",
                )
            };
            (
                Err(err()),
                Err(XyError::rule(
                    xy_domain::SourcePhase::Content,
                    "chapterList",
                    "",
                    "没有任何候选书详情读取成功，无法继续目录/正文",
                    "",
                )),
            )
        };

    let search_ok = search_out.is_ok();
    let explore_ok = explore_out.is_ok();
    let detail_ok = detail_out.is_ok();
    let toc_ok = toc_out.is_ok();
    let content_ok = content_out.is_ok();
    let all_ok = search_ok && explore_ok && detail_ok && toc_ok && content_ok;

    let mut stages = Map::new();
    stages.insert("search".into(), stage_json(&search_out));
    stages.insert("explore".into(), stage_json(&explore_out));
    stages.insert("detail".into(), stage_json(&detail_out));
    stages.insert("toc".into(), stage_json(&toc_out));
    stages.insert("content".into(), stage_json(&content_out));
    let report = json!({
        "ok": all_ok,
        "source": {"name": source.name, "url": source.url},
        "book": chosen_book.as_ref().map(|b| json!({"name": b.name, "author": b.author, "book_url": b.book_url})),
        "stages": stages,
    });
    Ok((report, all_ok))
}
