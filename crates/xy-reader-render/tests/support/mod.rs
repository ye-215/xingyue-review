use xy_reader_text::{
    phase0_sample_doc, FontFace, FontSource, FontStack, LayoutOptions, LayoutResult,
    ParleyLayoutEngine, SYSTEM_DEFAULT_FONT_ID,
};

pub fn parley_engine(font: &[u8]) -> ParleyLayoutEngine {
    let face = FontFace::new(
        SYSTEM_DEFAULT_FONT_ID,
        "",
        FontSource::System,
        font.to_vec(),
        0,
    )
    .unwrap();
    ParleyLayoutEngine::new(FontStack::system_default_only(face).unwrap()).unwrap()
}

pub fn sample_layout(font: &[u8]) -> LayoutResult {
    let mut engine = parley_engine(font);
    engine
        .try_layout(&phase0_sample_doc(), &LayoutOptions::default())
        .unwrap()
}
