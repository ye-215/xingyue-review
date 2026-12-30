# xy-reader-text

星阅文本与排版层：`Block → Parley 整形/断行 → 分页/PageScene/连续布局`。
规则规格见 `docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md`。

## 用法

```rust
use xy_reader_text::{
    Block, ChapterDoc, FontFace, FontSource, FontStack, LayoutOptions, ParleyLayoutEngine,
    RichText, SYSTEM_DEFAULT_FONT_ID,
};

let font = std::fs::read("assets/fonts/XingYueTestSans.otf")?;
let face = FontFace::new(SYSTEM_DEFAULT_FONT_ID, "", FontSource::System, font, 0)?;
let stack = FontStack::system_default_only(face)?;
let mut engine = ParleyLayoutEngine::new(stack)?;
let doc = ChapterDoc {
    blocks: vec![Block::Paragraph(RichText::plain("星阅排版测试。"))],
};
let result = engine.try_layout(&doc, &LayoutOptions::default())?;
println!("{}", result.page_index_json());
```

## 黄金用例（25 条）

```bash
cargo test -p xy-reader-text --test golden
```

覆盖首行缩进、行高、两端对齐、避头尾、标点挤压、英文/数字不拆、段距、标题不落页尾、
段末不孤行、图片整块挪页、分隔线、锚点映射、PageIndex JSON、确定性等。
