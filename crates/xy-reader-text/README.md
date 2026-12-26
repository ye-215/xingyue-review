# xy-reader-text

星阅自研中文排版引擎最小纵向切片（Phase 0 / S3）。规则规格见
`docs/spec/XY-SPEC-002_排版引擎规格书_v0.1.md`。

## 用法

```rust
use xy_reader_text::{Block, ChapterDoc, LayoutEngine, LayoutOptions, RichText};

let font = std::fs::read("assets/fonts/XingYueTestSans.otf")?;
let mut engine = LayoutEngine::new(&font)?;
let doc = ChapterDoc {
    blocks: vec![Block::Paragraph(RichText::plain("星阅排版测试。"))],
};
let result = engine.layout(&doc, &LayoutOptions::default());
println!("{}", result.page_index_json());
```

## 黄金用例（25 条）

```bash
cargo test -p xy-reader-text --test golden
```

覆盖首行缩进、行高、两端对齐、避头尾、标点挤压、英文/数字不拆、段距、标题不落页尾、
段末不孤行、图片整块挪页、分隔线、锚点映射、PageIndex JSON、确定性等。