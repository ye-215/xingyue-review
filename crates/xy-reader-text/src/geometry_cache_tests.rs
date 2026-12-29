use std::sync::Arc;

use super::{estimate_snapshot_bytes, GeometryCache, GeometryMode};
use crate::{ContinuousLayout, LayoutResult, PageItem, PageRenderSnapshot, PageScene, TextLine};

fn line(text: &str) -> PageItem {
    PageItem::Line(TextLine {
        block_idx: 0,
        line_idx: 0,
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
        baseline: 8.0,
        start_char: 0,
        end_char: text.chars().count(),
        text: text.to_owned(),
        font_size: 12.0,
        glyphs: Vec::new(),
        synthetic: false,
    })
}

fn snapshot(text: &str) -> PageRenderSnapshot {
    let items = vec![line(text)];
    let scene = LayoutResult {
        pages: Vec::new(),
        scenes: vec![PageScene {
            page: 0,
            width: 100.0,
            height: 100.0,
            items: items.clone(),
        }],
        resolved_fonts: Vec::new(),
        fallback_chain: Vec::new(),
        missing_glyphs: 0,
    };
    let continuous = ContinuousLayout {
        width: 100.0,
        height: 100.0,
        content_top: 0.0,
        content_bottom: 100.0,
        items,
        resolved_fonts: Vec::new(),
        fallback_chain: Vec::new(),
        missing_glyphs: 0,
        fingerprint: 1,
    };
    PageRenderSnapshot {
        chapter_title: "第一章".into(),
        scene: Arc::new(scene),
        continuous: Some(Arc::new(continuous)),
        line_starts: Arc::new(vec![0]),
        chapter_text: Arc::from(text),
        primary_font: Arc::from(vec![1u8; 1024]),
        fallback_font: Some(Arc::from(vec![2u8; 1024])),
        font_fingerprint: "fp".into(),
        script_fingerprint: 1,
    }
}

#[test]
fn mode_trim_is_mutually_exclusive_and_font_bytes_not_double_counted() {
    let mut paginated = GeometryCache::default();
    paginated.set_scope("book", GeometryMode::Paginated);
    paginated.insert(0, snapshot("hello"));
    let snap = paginated.get(0).expect("hit");
    assert!(snap.continuous.is_none(), "分页丢弃连续布局");
    assert_eq!(snap.scene.scenes.len(), 1);
    assert!(estimate_snapshot_bytes(&snap) < 4096, "1KB 字体不重复计入");

    let mut scroll = GeometryCache::default();
    scroll.set_scope("book", GeometryMode::Scroll);
    scroll.insert(0, snapshot("hello"));
    let snap = scroll.get(0).expect("hit");
    assert!(snap.continuous.is_some(), "滚动保留连续布局");
    assert!(snap.scene.scenes.is_empty() && snap.scene.pages.is_empty());
}

#[test]
fn window_keeps_current_plus_minus_one_and_clears_on_scope_or_mode_change() {
    let mut cache = GeometryCache::default();
    cache.set_scope("book-a", GeometryMode::Paginated);
    cache.insert(1, snapshot("text"));
    cache.insert_neighbor(0, snapshot("text"));
    cache.insert_neighbor(2, snapshot("text"));
    assert_eq!(cache.len(), 3, "current±1 构成 3 章窗口");
    assert_eq!(cache.current_chapter(), Some(1));
    cache.insert_neighbor(3, snapshot("text"));
    assert!(!cache.contains(3), "窗口外预排丢弃");
    cache.focus_chapter(2);
    assert!(!cache.contains(0), "切到 2 后淘汰 0");
    assert!(cache.contains(1) && cache.contains(2));
    assert_eq!(cache.current_chapter(), Some(2));
    cache.set_scope("book-a", GeometryMode::Paginated);
    assert_eq!(cache.len(), 2, "同书同模式不清");
    cache.set_scope("book-b", GeometryMode::Paginated);
    assert!(cache.is_empty(), "切书清空");
    cache.insert(0, snapshot("text"));
    cache.set_scope("book-b", GeometryMode::Scroll);
    assert!(cache.is_empty(), "切模式清空");
    assert_eq!(cache.mode(), GeometryMode::Scroll);
}

#[test]
fn soft_budget_evicts_other_chapters_but_never_current() {
    let one = estimate_snapshot_bytes(&super::trim_snapshot(
        snapshot("x"),
        GeometryMode::Paginated,
    ));
    let mut cache = GeometryCache::new(one * 2 + one / 2);
    cache.set_scope("book", GeometryMode::Paginated);
    cache.insert(0, snapshot("x"));
    cache.insert(1, snapshot("x"));
    cache.insert(2, snapshot("x"));
    assert!(cache.contains(2), "当前章保留");
    assert!(cache.bytes() <= cache.capacity_bytes());
    assert!(cache.len() <= 2);
    let mut tiny = GeometryCache::new(1);
    tiny.set_scope("book", GeometryMode::Paginated);
    tiny.insert(5, snapshot("x"));
    assert!(tiny.contains(5), "当前章不受软上限淘汰");
}
