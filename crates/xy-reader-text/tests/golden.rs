//! S3 黄金用例（S3-A：≥20 条）
//! 全部用例共享同一测试字体：assets/fonts/XingYueTestSans.otf（Noto Sans CJK SC 子集，OFL）。

mod parley_support;

use parley_support::{engine, layout};
use xy_reader_text::*;

fn lines(res: &LayoutResult) -> Vec<(usize, &TextLine)> {
    let mut out = Vec::new();
    for scene in &res.scenes {
        for item in &scene.items {
            if let PageItem::Line(l) = item {
                out.push((scene.page, l));
            }
        }
    }
    out
}

fn page_of_line(res: &LayoutResult, block_idx: usize, line_idx: usize) -> Option<usize> {
    lines(res)
        .into_iter()
        .find(|(_, l)| l.block_idx == block_idx && l.line_idx == line_idx)
        .map(|(p, _)| p)
}

fn opts_small() -> LayoutOptions {
    LayoutOptions {
        viewport: (600.0, 800.0),
        margins: EdgeInsets {
            top: 50.0,
            right: 50.0,
            bottom: 50.0,
            left: 50.0,
        },
        font_size_px: 32.0,
        line_height: 1.5,
        paragraph_spacing_em: 1.0,
        first_line_indent_em: 2.0,
        alignment: TextAlign::Left,
        ..LayoutOptions::default()
    }
}

fn long_cn(n: usize) -> String {
    "星阅排版引擎需要正确处理中文断行避头尾标点挤压两端对齐与分页锚点映射这是一段用于黄金用例的测试文本".chars().cycle().take(n).collect()
}

// G01 首行缩进 2em
#[test]
fn g01_first_line_indent() {
    let mut e = engine();
    let o = opts_small();
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(long_cn(40)))],
    };
    let r = layout(&mut e, &doc, &o);
    let ls = lines(&r);
    assert!(ls.len() >= 2);
    let content_x = o.margins.left;
    assert!(
        (ls[0].1.x - (content_x + 2.0 * o.font_size_px)).abs() < 0.01,
        "首行缩进应=2em"
    );
    assert!((ls[1].1.x - content_x).abs() < 0.01, "次行应顶格");
}

// G02 行高 = font_size * line_height
#[test]
fn g02_line_height() {
    let mut e = engine();
    let o = opts_small();
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(long_cn(40)))],
    };
    let r = layout(&mut e, &doc, &o);
    let ls = lines(&r);
    let expect = o.font_size_px * o.line_height;
    assert!(ls.len() >= 2);
    assert!((ls[0].1.height - expect).abs() < 0.01);
    assert!(((ls[1].1.y - ls[0].1.y) - expect).abs() < 0.01);
}

// G03 两端对齐：非末行右缘贴齐内容区右缘
#[test]
fn g03_justify_non_last_line() {
    let mut e = engine();
    let mut o = opts_small();
    o.alignment = TextAlign::Justify;
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(long_cn(60)))],
    };
    let r = layout(&mut e, &doc, &o);
    let ls = lines(&r);
    assert!(ls.len() >= 3);
    let right = o.viewport.0 - o.margins.right;
    for (_, l) in ls.iter().take(ls.len() - 1) {
        assert!(
            (l.x + l.width - right).abs() < 0.05,
            "非末行应右齐: {:.2} vs {}",
            l.x + l.width,
            right
        );
    }
}

// G04 两端对齐：末行不拉伸（左对齐）
#[test]
fn g04_justify_last_line_not_stretched() {
    let mut e = engine();
    let mut o = opts_small();
    o.alignment = TextAlign::Justify;
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(long_cn(47)))],
    };
    let r = layout(&mut e, &doc, &o);
    let ls = lines(&r);
    let last = ls.last().unwrap().1;
    let right = o.viewport.0 - o.margins.right;
    assert!(last.x + last.width < right - 1.0, "末行不应被拉伸到右缘");
}

// G05 行首禁则：行首不得出现闭合/停顿标点
#[test]
fn g05_no_line_start_punctuation() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    let text = "这是一段测试文字，包含句号。还有逗号、顿号；分号：问号？叹号！以及右括号）和右引号”还有省略号……和破折号——再来一个句号。".repeat(3);
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let r = layout(&mut e, &doc, &o);
    for (i, (_, l)) in lines(&r).iter().enumerate() {
        let first = l.text.chars().next().unwrap();
        assert!(
            !NO_LINE_START.contains(first),
            "第 {} 行以禁则标点 {:?} 开头: {:?}",
            i,
            first,
            l.text
        );
    }
}

// G06 行尾禁则：行尾不得出现开启标点
#[test]
fn g06_no_line_end_opening_punctuation() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    let text =
        "测试前括号（以及后括号）与前引号“以及后引号”还有书名号《测试》与「直角引号」的避尾规则。"
            .repeat(3);
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let r = layout(&mut e, &doc, &o);
    for (i, (_, l)) in lines(&r).iter().enumerate() {
        let last = l.text.chars().last().unwrap();
        assert!(
            !NO_LINE_END.contains(last),
            "第 {} 行以开启标点 {:?} 结尾: {:?}",
            i,
            last,
            l.text
        );
    }
}

// G07 标点挤压：`。”` 相邻时后一个标点压缩半字
#[test]
fn g07_punctuation_compression() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    o.viewport = (900.0, 800.0);
    let text = "他说：“你好。”随后继续测试标点挤压的效果并保持这一行不换行。";
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let mut on = o.clone();
    on.punctuation_compression = true;
    let mut off = o.clone();
    off.punctuation_compression = false;
    let r_on = layout(&mut e, &doc, &on);
    let r_off = layout(&mut e, &doc, &off);
    let l_on = lines(&r_on)[0].1;
    let l_off = lines(&r_off)[0].1;
    let diff = l_off.width - l_on.width;
    assert!(
        (diff - 0.5 * o.font_size_px).abs() < 0.6,
        "压缩量应≈半字: {}",
        diff
    );
}

// G08 英文单词不拆
#[test]
fn g08_latin_words_not_split() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    o.viewport = (250.0, 800.0);
    let text = "前缀 XingYue Reader 兼容 Legado 引擎 结尾";
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let r = layout(&mut e, &doc, &o);
    for (_, l) in lines(&r) {
        let t = l.text.trim();
        for word in ["XingYue", "Reader", "Legado"] {
            if t.contains(word.chars().next().unwrap()) && t.contains(word.chars().last().unwrap())
            {
                assert!(t.contains(word), "单词 {} 被拆: {:?}", word, l.text);
            }
        }
    }
    // 所有行拼接后单词完整
    let joined: String = lines(&r)
        .iter()
        .map(|(_, l)| l.text.trim().to_string())
        .collect::<Vec<_>>()
        .join(" ");
    for word in ["XingYue", "Reader", "Legado"] {
        assert!(joined.contains(word), "拼接后缺少完整单词 {}", word);
    }
}

// G09 数字不被拆
#[test]
fn g09_numbers_not_split() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    o.viewport = (220.0, 800.0);
    let text = "圆周率近似为 3.14159 且版本号是 2.1 请勿拆开数字。";
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(text))],
    };
    let r = layout(&mut e, &doc, &o);
    let all: String = lines(&r).iter().map(|(_, l)| l.text.clone()).collect();
    assert!(
        all.contains("3.14159"),
        "数字 3.14159 被拆开: {:?}",
        lines(&r).iter().map(|(_, l)| &l.text).collect::<Vec<_>>()
    );
}

// G10 段落间距 = paragraph_spacing_em * font_size
#[test]
fn g10_paragraph_spacing() {
    let mut e = engine();
    let mut o = opts_small();
    o.paragraph_spacing_em = 1.2;
    let doc = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("第一段。")),
            Block::Paragraph(RichText::plain("第二段。")),
        ],
    };
    let r = layout(&mut e, &doc, &o);
    let ls = lines(&r);
    assert_eq!(ls.len(), 2);
    let gap = ls[1].1.y - (ls[0].1.y + ls[0].1.height);
    let expect = 1.2 * o.font_size_px;
    assert!((gap - expect).abs() < 0.01, "段距 {} != {}", gap, expect);
}

// G11 标题不落页尾：标题与下一段首行同页
#[test]
fn g11_heading_not_orphaned_at_page_bottom() {
    let mut e = engine();
    let mut o = opts_small();
    o.margins = EdgeInsets::all(50.0);
    // 内容高：50+? viewport 600x430 -> content_h=330；一段 2 行(96) + 段距32 + 标题(64*1.5=96) + 段距32 + 下行48
    // 标题若留在第 1 页，下一段首行放不下，应整体挪到第 2 页
    o.viewport = (600.0, 400.0);
    o.font_size_px = 32.0;
    o.line_height = 1.5;
    o.paragraph_spacing_em = 1.0;
    let doc = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain(long_cn(34))),
            Block::Heading {
                level: 1,
                text: RichText::plain("第二章 标题不落页尾"),
            },
            Block::Paragraph(RichText::plain("标题之后的第一段正文。")),
        ],
    };
    let r = layout(&mut e, &doc, &o);
    let heading_page = page_of_line(&r, 1, 0).expect("标题应被排版");
    let next_page = page_of_line(&r, 2, 0).expect("下一段首行应被排版");
    assert_eq!(heading_page, next_page, "标题与下一段首行必须同页");
    assert!(heading_page >= 1, "该版面下标题应被推到第 2 页");
}

// G12 段末不孤行：最后一行不单独落到下一页
#[test]
fn g12_widow_control() {
    let mut e = engine();
    let mut o = opts_small();
    o.paragraph_spacing_em = 1.0;
    let para2 = long_cn(96);
    // 先量出第二段在这些宽度下的总行数
    let tall = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("短段。")),
            Block::Paragraph(RichText::plain(para2.clone())),
        ],
    };
    let r_tall = layout(
        &mut e,
        &tall,
        &LayoutOptions {
            viewport: (600.0, 5000.0),
            ..o.clone()
        },
    );
    let n = lines(&r_tall)
        .iter()
        .filter(|(_, l)| l.block_idx == 1)
        .count();
    assert!(n >= 3, "第二段应至少 3 行，实际 {}", n);
    // 构造“除最后一行外刚好放下”的高度：触发段末孤行保护
    let line_h = o.font_size_px * o.line_height;
    let content_h =
        line_h + o.paragraph_spacing_em * o.font_size_px + (n - 1) as f32 * line_h + 1.0;
    o.viewport = (600.0, content_h + o.margins.top + o.margins.bottom);
    let doc = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("短段。")),
            Block::Paragraph(RichText::plain(para2)),
        ],
    };
    let r = layout(&mut e, &doc, &o);
    let p2: Vec<usize> = lines(&r)
        .iter()
        .filter(|(_, l)| l.block_idx == 1)
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(p2.len(), n);
    // 整段挪到下一页，不留下“最后一行单独在下一页”
    let unique: std::collections::BTreeSet<usize> = p2.iter().copied().collect();
    assert_eq!(unique.len(), 1, "段末孤行控制应使整段保持在同一页");
    assert_eq!(p2[0], 1, "整段应被挪到下一页");
}

// G13 图片整块挪页：不拆分，高度完整
#[test]
fn g13_image_moves_as_whole_block() {
    let mut e = engine();
    let mut o = opts_small();
    o.viewport = (600.0, 360.0); // content_h=260；文字占一行后图片 500*0.8=400 宽→高=200，加段距放不下
    let doc = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain(long_cn(60))),
            Block::Image {
                id: "fig-1".into(),
                width_ratio: 0.8,
                height_over_width: 0.5,
            },
        ],
    };
    let r = layout(&mut e, &doc, &o);
    let mut imgs = Vec::new();
    for scene in &r.scenes {
        for item in &scene.items {
            if let PageItem::Image(im) = item {
                imgs.push((scene.page, im.clone()));
            }
        }
    }
    assert_eq!(imgs.len(), 1, "图片应只出现一次");
    let (page, im) = &imgs[0];
    assert_eq!(*page, 1, "放不下的图片应整块移到下一页");
    assert!((im.width - 400.0).abs() < 0.01);
    assert!((im.height - 200.0).abs() < 0.01);
}

// G14 分隔线：全宽且位置在内容区内
#[test]
fn g14_divider_geometry() {
    let mut e = engine();
    let o = opts_small();
    let doc = ChapterDoc {
        blocks: vec![
            Block::Paragraph(RichText::plain("上")),
            Block::Divider,
            Block::Paragraph(RichText::plain("下")),
        ],
    };
    let r = layout(&mut e, &doc, &o);
    let mut found = false;
    for item in &r.scenes[0].items {
        if let PageItem::Divider(d) = item {
            found = true;
            assert!((d.width - (o.viewport.0 - o.margins.left - o.margins.right)).abs() < 0.01);
            assert!(d.x >= o.margins.left - 0.01);
        }
    }
    assert!(found);
}

// G15 锚点→页码映射：每行起始字符都能定位到所在页
#[test]
fn g15_anchor_to_page_roundtrip() {
    let mut e = engine();
    let o = opts_small();
    let mut blocks = vec![Block::Heading {
        level: 1,
        text: RichText::plain("锚点测试"),
    }];
    for _ in 0..8 {
        blocks.push(Block::Paragraph(RichText::plain(long_cn(80))));
    }
    let doc = ChapterDoc { blocks };
    let r = layout(&mut e, &doc, &o);
    for (page, l) in lines(&r) {
        let anchor = Anchor {
            block_idx: l.block_idx,
            char_offset: l.start_char,
        };
        assert_eq!(
            r.page_for_anchor(anchor),
            Some(page),
            "行起始锚点应映射回原页"
        );
    }
    for p in &r.pages {
        assert_eq!(
            r.page_for_anchor(p.first),
            Some(p.page),
            "页首锚点应映射回本页"
        );
    }
}

// G16 PageIndex 单调性
#[test]
fn g16_page_index_monotonic() {
    let mut e = engine();
    let o = opts_small();
    let doc = ChapterDoc {
        blocks: (0..10)
            .map(|_| Block::Paragraph(RichText::plain(long_cn(70))))
            .collect(),
    };
    let r = layout(&mut e, &doc, &o);
    assert!(r.pages.len() > 1);
    let mut prev_last: Option<Anchor> = None;
    for p in &r.pages {
        assert!(p.first <= p.last, "页首锚点不得大于页尾锚点");
        if let Some(pl) = prev_last {
            assert!(p.first >= pl, "后一页页首不应早于前一页页尾");
        }
        prev_last = Some(p.last);
    }
}

// G17 PageIndex JSON 导出可解析且字段齐全
#[test]
fn g17_page_index_json_export() {
    let mut e = engine();
    let o = opts_small();
    let doc = sample_chapter();
    let r = layout(&mut e, &doc, &o);
    let js = r.page_index_json();
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), r.pages.len());
    for item in arr {
        for key in ["page", "first", "last", "line_count", "y_start", "y_end"] {
            assert!(item.get(key).is_some(), "缺少字段 {}", key);
        }
    }
}

// G18 重复排版确定性（同端两次布局逐字节一致）
#[test]
fn g18_layout_deterministic() {
    let o = opts_small();
    let doc = sample_chapter();
    let mut e1 = engine();
    let mut e2 = engine();
    let r1 = layout(&mut e1, &doc, &o);
    let r2 = layout(&mut e2, &doc, &o);
    assert_eq!(r1.page_index_json(), r2.page_index_json());
    let s1 = serde_json::to_string(&r1.scenes).unwrap();
    let s2 = serde_json::to_string(&r2.scenes).unwrap();
    assert_eq!(s1, s2, "两次排版场景应完全一致");
}

// G19 字距：letter_spacing 增大时行宽增加/每行字数减少
#[test]
fn g19_letter_spacing() {
    let mut e = engine();
    let mut o0 = opts_small();
    o0.first_line_indent_em = 0.0;
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain(long_cn(80)))],
    };
    let mut o1 = o0.clone();
    o1.letter_spacing_em = 0.25;
    let r0 = layout(&mut e, &doc, &o0);
    let r1 = layout(&mut e, &doc, &o1);
    let l0 = lines(&r0)[0].1;
    let l1 = lines(&r1)[0].1;
    assert!(
        l1.text.chars().count() < l0.text.chars().count(),
        "加字距后每行字数应减少"
    );
    assert!(lines(&r1).len() > lines(&r0).len(), "加字距后总行数应增加");
}

// G20 页面尺寸与单个行/图块不越出内容区
#[test]
fn g20_content_within_margins() {
    let mut e = engine();
    let o = opts_small();
    let doc = sample_chapter();
    let r = layout(&mut e, &doc, &o);
    let content_right = o.viewport.0 - o.margins.right;
    let content_bottom = o.viewport.1 - o.margins.bottom;
    for scene in &r.scenes {
        assert!((scene.width - o.viewport.0).abs() < 0.01);
        assert!((scene.height - o.viewport.1).abs() < 0.01);
        for item in &scene.items {
            if let PageItem::Line(l) = item {
                assert!(l.x >= o.margins.left - 0.01);
                assert!(
                    l.x + l.width <= content_right + 0.6,
                    "行右缘越界 {:.2} > {:.2}",
                    l.x + l.width,
                    content_right
                );
                assert!(l.y >= o.margins.top - 0.01);
                assert!(
                    l.y + l.height <= content_bottom + 0.6,
                    "行底越界 {:.2} > {:.2}",
                    l.y + l.height,
                    content_bottom
                );
            }
        }
    }
}

// G21 页面文本完整性：去空白后与原文一致
#[test]
fn g21_page_text_integrity() {
    let mut e = engine();
    let o = opts_small();
    let doc = sample_chapter();
    let r = layout(&mut e, &doc, &o);
    let mut page_text = String::new();
    for p in 0..r.page_count() {
        page_text.push_str(&r.page_text(p).unwrap());
    }
    let doc_text: String = doc
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Paragraph(rt) => Some(rt.text()),
            Block::Heading { text, .. } => Some(text.text()),
            _ => None,
        })
        .collect();
    let strip = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert_eq!(strip(&page_text), strip(&doc_text));
}

// G22 3000 字长文：多页、字符区间不丢不错
#[test]
fn g22_long_document_char_ranges() {
    let mut e = engine();
    let o = opts_small();
    let mut blocks = vec![Block::Heading {
        level: 1,
        text: RichText::plain("长文"),
    }];
    for i in 0..10 {
        blocks.push(Block::Paragraph(RichText::plain(format!(
            "{}{}",
            i,
            long_cn(299)
        ))));
    }
    let doc = ChapterDoc { blocks };
    let r = layout(&mut e, &doc, &o);
    assert!(r.page_count() >= 2);
    for (bi, block) in doc.blocks.iter().enumerate() {
        let Block::Paragraph(rt) = block else {
            continue;
        };
        let total = rt.text().chars().count();
        let mut cursor = 0usize;
        for (_, l) in lines(&r).into_iter().filter(|(_, l)| l.block_idx == bi) {
            assert_eq!(l.start_char, cursor, "块 {} 行字符区间应连续", bi);
            let expect_len = l.text.chars().count();
            assert_eq!(
                l.end_char - l.start_char,
                expect_len,
                "行字符数应与文本一致"
            );
            cursor = l.end_char;
        }
        // 可能因行尾空白跳过若干字符，但不应超过块长度
        assert!(cursor <= total);
    }
}

// G23 空文档/仅非文本块不崩溃
#[test]
fn g23_empty_and_non_text_document() {
    let mut e = engine();
    let o = opts_small();
    let r = layout(&mut e, &ChapterDoc::default(), &o);
    assert_eq!(r.page_count(), 1);
    let doc = ChapterDoc {
        blocks: vec![
            Block::Divider,
            Block::Image {
                id: "only".into(),
                width_ratio: 0.5,
                height_over_width: 1.0,
            },
        ],
    };
    let r = layout(&mut e, &doc, &o);
    assert!(r.page_count() >= 1);
}

// G24 标点压缩关闭后行宽恢复（与 G07 反向验证）
#[test]
fn g24_compression_switch() {
    let mut e = engine();
    let mut o = opts_small();
    o.first_line_indent_em = 0.0;
    o.viewport = (1200.0, 800.0);
    let doc = ChapterDoc {
        blocks: vec![Block::Paragraph(RichText::plain("结尾是句号。”然后继续。"))],
    };
    let mut off = o.clone();
    off.punctuation_compression = false;
    let r = layout(&mut e, &doc, &off);
    let l = lines(&r)[0].1;
    let natural: f32 = l.glyphs.iter().map(|g| g.advance).sum();
    assert!(
        (l.width - natural).abs() < 0.01,
        "关闭压缩且左对齐时行宽应等于字形 advance 之和"
    );
}

// G25 页面缓存的 PageScene 与 PageIndex 页数一致
#[test]
fn g25_scene_index_consistent() {
    let mut e = engine();
    let o = opts_small();
    let doc = sample_chapter();
    let r = layout(&mut e, &doc, &o);
    assert_eq!(r.pages.len(), r.scenes.len());
    for (i, (p, s)) in r.pages.iter().zip(r.scenes.iter()).enumerate() {
        assert_eq!(p.page, i);
        assert_eq!(s.page, i);
        let cnt = s
            .items
            .iter()
            .filter(|it| matches!(it, PageItem::Line(_)))
            .count();
        assert_eq!(p.line_count, cnt, "PageIndex.line_count 应与场景行数一致");
    }
}
