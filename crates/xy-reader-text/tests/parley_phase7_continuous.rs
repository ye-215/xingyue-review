//! XY-PLAN-015 Phase 7：连续布局（滚动模式）与分页共享规则、锚点换算、瓦片切片回归。

use xy_reader_text::*;

mod parley_support;
use parley_support::*;

fn body_lines(layout: &ContinuousLayout) -> Vec<&TextLine> {
    layout
        .items
        .iter()
        .filter_map(|item| match item {
            PageItem::Line(line) if !line.synthetic => Some(line),
            _ => None,
        })
        .collect()
}

fn line_starts_for(paragraphs: &[&str]) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut offset = 0;
    for p in paragraphs {
        starts.push(offset);
        offset += p.chars().count() + 1;
    }
    starts
}

#[test]
fn continuous_reuses_paged_shaping_and_does_not_cut_pages() {
    let mut o = opts();
    o.viewport = (340.0, 300.0);
    o.margins = EdgeInsets::all(24.0);
    o.font_size_px = 20.0;
    let p1 = "星阅滚动模式必须复用分页同一套整形与断行规则，不另写排版引擎，也不按视口高度切页。"
        .repeat(2);
    let p2 = "连续布局输出整章绝对坐标，视口渲染只切片可见区域。".repeat(3);
    let p3 = "设置变化后按原文偏移重新定位，阅读位置不丢失。".repeat(2);
    let d = doc(&[p1.as_str(), p2.as_str(), p3.as_str()]);
    let title = "第7章 滚动模式";

    let paged = engine().try_layout_with_title(&d, &o, title).unwrap();
    let continuous = engine()
        .try_layout_continuous_with_title(&d, &o, title)
        .unwrap();

    assert!(paged.page_count() >= 2, "测试章节应跨多页");
    let paged_text: String = lines(&paged)
        .into_iter()
        .filter(|line| !line.synthetic)
        .map(|line| line.text.as_str())
        .collect();
    let continuous_body = body_lines(&continuous);
    let continuous_text: String = continuous_body
        .iter()
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(
        continuous_text, paged_text,
        "连续布局与分页断行文本必须一致"
    );

    let paged_body: Vec<&TextLine> = lines(&paged)
        .into_iter()
        .filter(|line| !line.synthetic)
        .collect();
    assert_eq!(continuous_body.len(), paged_body.len());
    for (continuous_line, paged_line) in continuous_body.iter().zip(paged_body.iter()) {
        assert_eq!(continuous_line.text, paged_line.text);
        assert_eq!(continuous_line.font_size, paged_line.font_size);
        assert!((continuous_line.height - paged_line.height).abs() < 0.01);
    }

    // 合成标题只在顶部出现一次，连续布局不产生分页接缝。
    let synthetic = continuous
        .items
        .iter()
        .filter(|item| matches!(item, PageItem::Line(line) if line.synthetic))
        .count();
    assert_eq!(synthetic, 1);
    assert_eq!(continuous.content_top, 24.0);
    assert!(continuous.height > o.viewport.1);
    assert!(continuous.max_scroll(o.viewport.1) > 0.0);

    // 行 y 单调递增，最后一行底边不越过内容底边。
    let mut last_y = -1.0f32;
    for line in continuous_body.iter() {
        assert!(line.y >= last_y, "行坐标应单调向下");
        last_y = line.y + line.height;
    }
    assert!(last_y <= continuous.content_bottom + 0.01);

    // 视口切片只保留相交行，且坐标平移到视口内。
    let scroll_y = 180.0;
    let vh = o.viewport.1;
    let visible = continuous.viewport_scene(scroll_y, vh, 0);
    assert!(visible.items.len() < continuous.items.len());
    for item in &visible.items {
        if let PageItem::Line(line) = item {
            assert!(line.y + line.height > -0.01 && line.y < vh + 0.01);
            let absolute_y = line.y + scroll_y;
            assert!(absolute_y + line.height > scroll_y - 0.01);
            assert!(absolute_y < scroll_y + vh + 0.01);
        }
    }
    let visible_body = visible
        .items
        .iter()
        .filter(|item| matches!(item, PageItem::Line(line) if !line.synthetic))
        .count();
    assert_eq!(continuous.visible_lines(scroll_y, vh).len(), visible_body);
}

#[test]
fn offset_and_scroll_anchor_are_consistent() {
    let mut o = opts();
    o.viewport = (360.0, 320.0);
    o.margins = EdgeInsets::all(20.0);
    o.font_size_px = 20.0;
    let paragraphs = [
        "第一段正文用于验证滚动锚点换算，包含足够多的文字形成多行。".repeat(4),
        "第二段正文需要把起始字符偏移映射到连续布局中的行顶部位置。".repeat(4),
        "第三段正文用于检查滚动回读字符偏移可以回到同一行的起始字符。".repeat(5),
        "第四段正文保证章节足够长，便于检查底部边界与瓦片切片。".repeat(5),
    ];
    let refs: Vec<&str> = paragraphs.iter().map(String::as_str).collect();
    let d = doc(&refs);
    let starts = line_starts_for(&refs);
    let continuous = engine()
        .try_layout_continuous_with_title(&d, &o, "滚动锚点")
        .unwrap();
    let vh = o.viewport.1;
    let max_scroll = continuous.max_scroll(vh);
    let char_count: usize = paragraphs.iter().map(|p| p.chars().count()).sum::<usize>()
        + paragraphs.len().saturating_sub(1);

    assert_eq!(
        continuous.scroll_y_for_char_offset(0, &starts, vh),
        Some(0.0)
    );

    let body = body_lines(&continuous);
    let mut checked = 0usize;
    for block_idx in 0..paragraphs.len() {
        let Some(line) = body.iter().find(|line| line.block_idx == block_idx) else {
            continue;
        };
        let abs_start = starts[block_idx] + line.start_char;
        let y = continuous
            .scroll_y_for_char_offset(abs_start, &starts, vh)
            .unwrap();
        // 偏移 0 固定回到章首顶部（展示顶部边距与合成标题）；其余行顶对齐视口顶边。
        let expected = if abs_start == 0 {
            0.0
        } else {
            line.y.clamp(0.0, max_scroll)
        };
        assert!(
            (y - expected).abs() < 0.01,
            "block {block_idx} y={y} expected={expected}"
        );
        if expected < max_scroll - 0.5 {
            // 行顶对齐视口顶边时回读应命中该行字符偏移。
            let back = continuous.char_offset_for_scroll_y(y, &starts, char_count);
            assert_eq!(back, abs_start, "block {block_idx} roundtrip");
            checked += 1;
        }
    }
    assert!(checked >= 3, "应至少验证三段正文的锚点闭环");

    // 超出章末的偏移回退到最大滚动位置，不会超过上限。
    let end_y = continuous
        .scroll_y_for_char_offset(usize::MAX / 2, &starts, vh)
        .unwrap();
    assert!((end_y - max_scroll).abs() < 0.01);
    let end_offset = continuous.char_offset_for_scroll_y(max_scroll, &starts, char_count);
    assert!(end_offset <= char_count);
}

#[test]
fn tile_scenes_cover_chapter_without_paging_gaps() {
    let mut o = opts();
    o.viewport = (320.0, 280.0);
    o.margins = EdgeInsets::all(20.0);
    o.font_size_px = 18.0;
    let d = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain(
                "滚动瓦片切片用于按视口渲染，不生成整章单张页图，也不产生分页空白接缝。".repeat(4),
            )),
            Block::Image {
                id: "img-scroll".into(),
                width_ratio: 0.6,
                height_over_width: 1.0,
            },
            Block::Paragraph(RichText::plain("图片之后的正文继续连续排列。".repeat(3))),
            Block::Divider,
            Block::Paragraph(RichText::plain(
                "分隔线之后的正文仍然保持整章连续坐标。".repeat(3),
            )),
        ],
    };
    let continuous = engine()
        .try_layout_continuous_with_title(&d, &o, "连续瓦片")
        .unwrap();
    assert_eq!(continuous.missing_glyphs, 0);

    let mut image_y = None;
    let mut divider_y = None;
    for item in &continuous.items {
        match item {
            PageItem::Image(image) => image_y = Some((image.y, image.height)),
            PageItem::Divider(divider) => divider_y = Some(divider.y),
            _ => {}
        }
    }
    let (iy, ih) = image_y.expect("图片块应进入连续布局");
    let dy = divider_y.expect("分隔线应进入连续布局");
    assert!(ih > 0.0 && dy > iy + ih);

    let tile_h = 240.0;
    let tiles = (continuous.height / tile_h).ceil().max(1.0) as usize;
    let body = body_lines(&continuous);
    let mut seen = 0usize;
    for tile_index in 0..tiles {
        let top = tile_index as f32 * tile_h;
        let scene = continuous.tile_scene(tile_index, tile_h);
        assert_eq!(scene.page, tile_index);
        assert_eq!(scene.height, tile_h);
        for item in &scene.items {
            match item {
                PageItem::Line(line) => {
                    assert!(line.y + line.height > -0.01 && line.y < tile_h + 0.01);
                    let absolute_mid = line.y + tile_h * tile_index as f32 + line.height / 2.0;
                    assert!(absolute_mid >= top - line.height / 2.0 - 0.01);
                    assert!(absolute_mid <= top + tile_h + line.height / 2.0 + 0.01);
                }
                PageItem::Image(image) => {
                    let absolute_y = image.y + top;
                    assert!((absolute_y - iy).abs() < 0.01);
                }
                PageItem::Divider(divider) => {
                    let absolute_y = divider.y + top;
                    assert!((absolute_y - dy).abs() < 0.01);
                }
            }
        }
        for line in &body {
            let intersects = line.y + line.height > top && line.y < top + tile_h;
            let contains = scene.items.iter().any(|item| {
                matches!(item, PageItem::Line(tiled)
                    if tiled.block_idx == line.block_idx && tiled.line_idx == line.line_idx)
            });
            assert_eq!(
                intersects, contains,
                "tile {tile_index} 行切片应严格按相交判定"
            );
            if contains {
                seen += 1;
            }
        }
    }
    assert!(seen >= body.len(), "所有正文行至少被一个瓦片覆盖");
}

#[test]
fn empty_chapter_is_not_scrollable() {
    let o = opts();
    let d = ChapterDoc { blocks: Vec::new() };
    let continuous = engine().try_layout_continuous(&d, &o).unwrap();
    assert!(continuous.items.is_empty());
    assert_eq!(continuous.height, o.viewport.1);
    assert_eq!(continuous.max_scroll(o.viewport.1), 0.0);
    assert_eq!(
        continuous.scroll_y_for_char_offset(0, &[], o.viewport.1),
        Some(0.0)
    );
    assert_eq!(continuous.char_offset_for_scroll_y(0.0, &[], 0), 0);
}
