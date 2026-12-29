//! XY-PLAN-015 Phase 3：繁简转换层、偏移映射与 LoadChapter 排版前接入。

use std::sync::{Arc, Mutex};

use xy_reader_app::shared::{
    convert_text, ConvertedText, OffsetMap, OffsetSegment, ScriptConversion, ScriptConversionCache,
    OPENCC_VERSION,
};
use xy_reader_app::{
    Book, Chapter, ChapterContent, ChapterLayout, ChapterLayoutPort, LayoutSpec, LoadChapter,
    LoadChapterResult, PageSpan, ReadingError, ScriptMode,
};

const TRADITIONAL: &str = "漢字測試天地玄黃，宇宙洪荒。\n夜雨初歇，山道清冷，少年提燈而上。";
const SIMPLIFIED: &str = "汉字测试天地玄黄，宇宙洪荒。\n夜雨初歇，山道清冷，少年提灯而上。";

#[test]
fn disabled_keeps_source_text_and_identity_map() {
    let converted = convert_text(TRADITIONAL, ScriptMode::Simplified, false);
    assert_eq!(converted.display_text, TRADITIONAL);
    assert_eq!(converted.conversion, ScriptConversion::None);
    assert!(converted.map.is_identity());
    assert_eq!(converted.opencc_version, OPENCC_VERSION);
    assert!(!converted.fallback_to_source);
    let chars = TRADITIONAL.chars().count();
    for offset in [0, 1, 7, chars - 1, chars] {
        assert_eq!(converted.map_display_to_source(offset), offset);
        assert_eq!(converted.map_source_to_display(offset), offset);
    }
}

#[test]
fn simplified_and_traditional_conversion_preserve_offsets() {
    let to_simplified = convert_text(TRADITIONAL, ScriptMode::Simplified, true);
    assert_eq!(to_simplified.display_text, SIMPLIFIED);
    assert_eq!(to_simplified.conversion, ScriptConversion::SimplifiedT2s);
    assert!(!to_simplified.fallback_to_source);
    assert!(to_simplified.map.is_identity());
    assert_eq!(
        to_simplified.display_text.chars().count(),
        TRADITIONAL.chars().count()
    );
    for offset in 0..=TRADITIONAL.chars().count() {
        assert_eq!(to_simplified.map_display_to_source(offset), offset);
        assert_eq!(to_simplified.map_source_to_display(offset), offset);
    }
    // 源文本本身未被改写（值类型返回，原引用保持繁体）。
    assert!(TRADITIONAL.starts_with("漢字"));

    let to_traditional = convert_text(SIMPLIFIED, ScriptMode::Traditional, true);
    assert_eq!(to_traditional.display_text, TRADITIONAL);
    assert_eq!(to_traditional.conversion, ScriptConversion::TraditionalS2t);
    assert!(!to_traditional.fallback_to_source);
    assert!(to_traditional.map.is_identity());
}

#[test]
fn non_identity_segments_map_proportionally_and_clamp_ends() {
    // 两段非等长映射：源 0..2 → 显示 0..4；源 3..5 → 显示 4..7（中间 1 字符换行保留在段外）。
    let map = OffsetMap::new(
        vec![
            OffsetSegment {
                source_start: 0,
                source_end: 2,
                display_start: 0,
                display_end: 4,
            },
            OffsetSegment {
                source_start: 3,
                source_end: 5,
                display_start: 4,
                display_end: 7,
            },
        ],
        6,
        8,
    );
    assert!(!map.is_identity());
    assert_eq!(map.map_display_to_source(0), 0);
    assert_eq!(map.map_display_to_source(2), 1);
    assert_eq!(map.map_display_to_source(4), 3);
    assert_eq!(map.map_display_to_source(7), 5);
    assert_eq!(map.map_display_to_source(8), 6);
    assert_eq!(map.map_source_to_display(0), 0);
    assert_eq!(map.map_source_to_display(1), 2);
    assert_eq!(map.map_source_to_display(3), 4);
    assert_eq!(map.map_source_to_display(4), 5);
    assert_eq!(map.map_source_to_display(6), 8);
    // 分隔符位置回退到最近段。
    assert_eq!(map.map_display_to_source(3), 1);
}

#[test]
fn cache_hits_reuses_result_and_evicts_over_limit() {
    let mut cache = ScriptConversionCache::new(2, 10_000);
    let first = cache.convert(TRADITIONAL, ScriptMode::Simplified, true);
    let second = cache.convert(TRADITIONAL, ScriptMode::Simplified, true);
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(cache.len(), 1);
    let other_mode = cache.convert(TRADITIONAL, ScriptMode::Simplified, false);
    assert_ne!(other_mode.conversion, first.conversion);
    assert_eq!(cache.len(), 2);
    let third = cache.convert(SIMPLIFIED, ScriptMode::Traditional, true);
    assert_eq!(third.display_text, TRADITIONAL);
    assert_eq!(cache.len(), 2);
}

struct RecordingLayout {
    seen: Mutex<Vec<String>>,
}

impl ChapterLayoutPort for RecordingLayout {
    fn layout_chapter(
        &self,
        _title: &str,
        text: &str,
        _start_offset: i64,
        _spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        self.seen.lock().unwrap().push(text.to_string());
        let chars: Vec<char> = text.chars().collect();
        let page_size = 6usize;
        let pages = if chars.is_empty() {
            vec![PageSpan {
                page_index: 0,
                start_offset: 0,
                end_offset: 0,
            }]
        } else {
            chars
                .chunks(page_size)
                .enumerate()
                .map(|(index, chunk)| PageSpan {
                    page_index: index,
                    start_offset: (index * page_size) as i64,
                    end_offset: (index * page_size + chunk.len()) as i64,
                })
                .collect()
        };
        Ok(ChapterLayout {
            pages,
            char_count: chars.len(),
        })
    }
}

fn load_result(source: &str, spec: &LayoutSpec) -> (LoadChapterResult, Vec<String>) {
    let layout = Arc::new(RecordingLayout {
        seen: Mutex::new(Vec::new()),
    });
    let loader = LoadChapter::new(Arc::new(UnusedContent), layout.clone());
    let chapter = Chapter::new("book-1", 0, "/ch/0", "第一章");
    let content = ChapterContent {
        chapter_id: chapter.id.clone(),
        title: chapter.title.clone(),
        text: source.to_string(),
        resources: Vec::new(),
        resource_diagnostics: Vec::new(),
        cached: false,
        cache_source_key: None,
    };
    let result = loader.reflow(&chapter, &content, 0, spec).unwrap();
    let seen = layout.seen.lock().unwrap().clone();
    (result, seen)
}

struct UnusedContent;

impl xy_reader_app::ChapterContentPort for UnusedContent {
    fn load_content(
        &self,
        _book: &Book,
        _chapter: &Chapter,
    ) -> Result<ChapterContent, ReadingError> {
        Err(ReadingError::ContentUnavailable("not used".into()))
    }
}

#[test]
fn load_chapter_converts_before_layout_and_keeps_original_content() {
    let mut spec = LayoutSpec::default();
    spec.script_mode = ScriptMode::Simplified;
    spec.script_convert = true;
    let (result, seen) = load_result(TRADITIONAL, &spec);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0], SIMPLIFIED, "排版端口收到转换后的显示文本");
    assert_eq!(result.display_text, SIMPLIFIED);
    assert_eq!(result.content.text, TRADITIONAL, "原文不被写回/替换");
    assert_eq!(result.layout.char_count, TRADITIONAL.chars().count());
    let last_end = result.layout.pages.last().unwrap().end_offset;
    assert_eq!(last_end, TRADITIONAL.chars().count() as i64);
    for pair in result.layout.pages.windows(2) {
        assert_eq!(pair[0].end_offset, pair[1].start_offset);
    }
    assert!(result.offset_map.is_identity());
}

#[test]
fn load_chapter_respects_traditional_target_and_disabled_switch() {
    let mut traditional = LayoutSpec::default();
    traditional.script_mode = ScriptMode::Traditional;
    traditional.script_convert = true;
    let (result, seen) = load_result(SIMPLIFIED, &traditional);
    assert_eq!(seen[0], TRADITIONAL);
    assert_eq!(result.display_text, TRADITIONAL);
    assert_eq!(result.content.text, SIMPLIFIED);

    let mut disabled = traditional.clone();
    disabled.script_convert = false;
    let (unchanged, seen_off) = load_result(SIMPLIFIED, &disabled);
    assert_eq!(seen_off[0], SIMPLIFIED);
    assert_eq!(unchanged.display_text, SIMPLIFIED);
    assert!(unchanged.offset_map.is_identity());
}

#[test]
fn evicted_converted_text_is_recomputed_deterministically() {
    let mut cache = ScriptConversionCache::new(1, 10_000);
    let a: Arc<ConvertedText> = cache.convert(TRADITIONAL, ScriptMode::Simplified, true);
    let _ = cache.convert("另一段文字", ScriptMode::Simplified, true);
    let b: Arc<ConvertedText> = cache.convert(TRADITIONAL, ScriptMode::Simplified, true);
    assert!(!Arc::ptr_eq(&a, &b));
    assert_eq!(a.display_text, b.display_text);
    assert_eq!(a.map, b.map);
}
