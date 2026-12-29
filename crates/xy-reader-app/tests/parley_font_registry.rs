//! XY-PLAN-015 Phase 3 集成：平台字体注册表 → 受限字体栈 → store Parley 排版适配器 → LoadChapter 繁简转换。

use std::sync::{Arc, Mutex};

use tempfile::TempDir;
use xy_reader_app::shared::OPENCC_VERSION;
use xy_reader_app::{Chapter, ChapterContent, LayoutSpec, LoadChapter, ScriptMode};
use xy_reader_platform::{FontManager, FontStatus};
use xy_reader_text::{
    FontFace, FontSource, FontStack, FontStackProvider, TextChapterLayout, SYSTEM_DEFAULT_FONT_ID,
};

const SANS: &[u8] = include_bytes!("../../../assets/fonts/XingYueTestSans.otf");
const DEVICE: &[u8] = include_bytes!("../../../assets/fonts/XingYueDeviceSans.otf");

struct RegistryProvider {
    manager: Arc<Mutex<FontManager>>,
}

impl FontStackProvider for RegistryProvider {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String> {
        self.manager
            .lock()
            .map_err(|_| "font manager lock poisoned".to_string())?
            .font_stack_for(logical_id)
            .map_err(|error| error.to_string())
    }
}

fn setup() -> (TempDir, Arc<Mutex<FontManager>>, String) {
    let temp = TempDir::new().unwrap();
    let system = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        SANS.to_vec(),
        0,
    )
    .unwrap();
    let mut manager = FontManager::open_with_injected(temp.path(), Some(system), vec![]);
    let imported = manager
        .import_font("Device Sans.otf", DEVICE)
        .expect("import device font");
    manager.set_active(&imported.logical_id).unwrap();
    assert!(matches!(
        manager
            .catalog()
            .into_iter()
            .find(|e| e.logical_id == imported.logical_id)
            .unwrap()
            .status,
        FontStatus::Active
    ));
    let manager = Arc::new(Mutex::new(manager));
    (temp, manager, imported.logical_id)
}

fn parley_layout(manager: &Arc<Mutex<FontManager>>) -> Arc<dyn xy_reader_app::ChapterLayoutPort> {
    let options = xy_reader_text::LayoutOptions {
        viewport: (360.0, 640.0),
        margins: xy_reader_text::EdgeInsets::all(24.0),
        font_size_px: 20.0,
        line_height: 1.6,
        ..xy_reader_text::LayoutOptions::default()
    };
    let provider = Arc::new(RegistryProvider {
        manager: Arc::clone(manager),
    });
    let layout = TextChapterLayout::with_font_provider(options, provider, OPENCC_VERSION).unwrap();
    Arc::new(layout)
}

#[test]
fn imported_font_from_registry_drives_converted_parley_pagination() {
    let (_temp, manager, font_id) = setup();
    let layout = parley_layout(&manager);
    let loader = LoadChapter::new(Arc::new(NoContent), layout);
    let chapter = Chapter::new("book-1", 0, "/ch/0", "第一章");
    let source = "漢字測試天地玄黃，宇宙洪荒。\n".repeat(20);
    let content = ChapterContent {
        chapter_id: chapter.id.clone(),
        title: chapter.title.clone(),
        text: source.clone(),
        resources: Vec::new(),
        resource_diagnostics: Vec::new(),
        cached: false,
        cache_source_key: None,
    };
    let mut spec = LayoutSpec::default();
    spec.font_family = font_id;
    spec.script_mode = ScriptMode::Simplified;
    spec.script_convert = true;
    let result = loader.reflow(&chapter, &content, 0, &spec).unwrap();
    assert!(result.display_text.starts_with("汉字测试"));
    assert_eq!(result.content.text, source, "原文保持未转换");
    assert!(result.layout.page_count() > 1);
    assert_eq!(result.layout.char_count, source.chars().count());
    assert_eq!(result.layout.pages[0].start_offset, 0);
    assert_eq!(
        result.layout.pages.last().unwrap().end_offset,
        source.chars().count() as i64
    );
    for pair in result.layout.pages.windows(2) {
        assert_eq!(pair[0].end_offset, pair[1].start_offset);
    }
}

#[test]
fn uninstalled_builtin_or_unknown_font_fails_explicitly() {
    let (_temp, manager, _font_id) = setup();
    let layout = parley_layout(&manager);
    for font_id in ["builtin:lxgw-wenkai-gb", "imported:does-not-exist", "comic"] {
        let mut spec = LayoutSpec::default();
        spec.font_family = font_id.to_string();
        let err = layout
            .layout_chapter("标题", "测试正文", 0, &spec)
            .unwrap_err();
        assert!(
            matches!(err, xy_reader_app::ReadingError::LayoutFailed(_)),
            "{font_id}"
        );
    }
}

struct NoContent;

impl xy_reader_app::ChapterContentPort for NoContent {
    fn load_content(
        &self,
        _book: &xy_reader_app::Book,
        _chapter: &Chapter,
    ) -> Result<ChapterContent, xy_reader_app::ReadingError> {
        Err(xy_reader_app::ReadingError::ContentUnavailable(
            "unused".into(),
        ))
    }
}

#[test]
fn script_switch_and_font_change_keep_progress_on_original_offsets() {
    let (_temp, manager, _font_id) = setup();
    let layout = parley_layout(&manager);
    let loader = LoadChapter::new(Arc::new(NoContent), layout);
    let chapter = Chapter::new("book-1", 0, "/ch/0", "第一章 风起");
    let source = "漢字測試天地玄黃，宇宙洪荒。\n夜雨初歇，山道清冷，少年提燈而上。\n".repeat(12);
    let content = ChapterContent {
        chapter_id: chapter.id.clone(),
        title: chapter.title.clone(),
        text: source.clone(),
        resources: Vec::new(),
        resource_diagnostics: Vec::new(),
        cached: false,
        cache_source_key: None,
    };
    let offset = source.chars().count() / 2;
    let mut spec = LayoutSpec::default();
    spec.script_mode = ScriptMode::Simplified;
    spec.script_convert = true;
    let converted = loader.reflow(&chapter, &content, 0, &spec).unwrap();
    assert_ne!(converted.display_text, source);
    let page = converted.layout.page_for_offset(offset as i64);
    let span = converted.layout.page_span(page).unwrap();
    assert!(span.start_offset <= offset as i64 && offset as i64 <= span.end_offset);

    // 关闭繁简转换：显示文本回到原文，同一个原文偏移仍定位到包含它的页。
    let mut off = spec.clone();
    off.script_convert = false;
    let plain = loader.reflow(&chapter, &content, 0, &off).unwrap();
    assert_eq!(plain.display_text, source);
    let page = plain.layout.page_for_offset(offset as i64);
    let span = plain.layout.page_span(page).unwrap();
    assert!(span.start_offset <= offset as i64 && offset as i64 <= span.end_offset);

    // 字号/行距变化后重新分页：内容保留，同一原文偏移仍落在覆盖它的页。
    let mut big = spec.clone();
    big.font_size_px = 28.0;
    big.line_height = 2.0;
    let resized = loader.reflow(&chapter, &content, 0, &big).unwrap();
    assert!(resized.layout.page_count() >= converted.layout.page_count());
    let page = resized.layout.page_for_offset(offset as i64);
    let span = resized.layout.page_span(page).unwrap();
    assert!(span.start_offset <= offset as i64 && offset as i64 <= span.end_offset);
    assert_eq!(resized.layout.pages.first().unwrap().start_offset, 0);
    assert_eq!(
        resized.layout.pages.last().unwrap().end_offset,
        source.chars().count() as i64
    );
}
