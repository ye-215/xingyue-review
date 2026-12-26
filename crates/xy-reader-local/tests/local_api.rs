//! 本地书统一入口与错误路径测试。

use std::path::Path;

use xy_reader_local::{
    open_local, parser_for, EpubParser, LocalError, LocalFormat, LocalOpenOptions, LocalParser,
    TxtBook, TxtParser,
};

const SAMPLE: &[u8] = "第一章 开端\r\n正文一。\r\n第二章 转折\r\n正文二。\r\n".as_bytes();

#[test]
fn txt_parser_open_and_typed_index() {
    let dir = std::env::temp_dir().join(format!("xy-local-api-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("book.TXT");
    std::fs::write(&path, SAMPLE).unwrap();

    assert_eq!(LocalFormat::from_path(&path), Some(LocalFormat::Txt));
    let doc = open_local(&path, &LocalOpenOptions::default()).unwrap();
    assert_eq!(doc.format(), LocalFormat::Txt);
    assert_eq!(doc.chapters().len(), 2);
    assert_eq!(doc.chapters()[0].title, "第一章 开端");
    let idx = doc.index();
    assert_eq!(idx.format, LocalFormat::Txt);
    assert_eq!(idx.encoding, "UTF-8");
    assert_eq!(idx.file_len, SAMPLE.len() as u64);
    assert!(!idx.streaming);
    assert_eq!(idx.chapters.len(), 2);
    let first = doc.chapter_text(0).unwrap();
    assert_eq!(first, "第一章 开端\n正文一。\n");
    assert!(matches!(
        doc.chapter_text(2),
        Err(LocalError::OutOfRange { index: 2, len: 2 })
    ));

    let parser = TxtParser;
    assert_eq!(parser.format(), LocalFormat::Txt);
    assert!(matches!(
        parser.open(&path, &LocalOpenOptions::default()),
        Ok(xy_reader_local::LocalDocument::Txt(_))
    ));

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn custom_rule_is_applied_and_empty_rule_means_builtin_only() {
    let text = "【第一幕】启程\n正文\n【第二幕】相逢\n正文\n";
    let rule = r"^\s*【第[一二三四五六七八九十0-9]+幕】.*$";
    let book = TxtBook::from_bytes(text.as_bytes(), Some(rule)).unwrap();
    assert_eq!(book.chapters().len(), 2);
    assert_eq!(book.chapters()[0].title, "【第一幕】启程");

    let book = TxtBook::from_bytes(text.as_bytes(), Some("  ")).unwrap();
    assert_eq!(book.chapters().len(), 0, "空白自定义规则应回退仅内置规则");
}

#[test]
fn invalid_custom_rule_returns_error_instead_of_panicking() {
    let err = TxtBook::from_bytes(SAMPLE, Some("[")).unwrap_err();
    assert!(
        matches!(err, LocalError::Rule(_)),
        "非法规则应返回 Rule: {err}"
    );
    assert!(err.to_string().contains("TXT 目录规则无效"));
}

#[test]
fn epub_parser_keeps_interface_but_is_not_implemented() {
    let path = Path::new("somewhere/book.epub");
    assert_eq!(LocalFormat::from_path(path), Some(LocalFormat::Epub));
    let err = open_local(path, &LocalOpenOptions::default()).unwrap_err();
    match &err {
        LocalError::Unsupported { format, message } => {
            assert_eq!(format, "EPUB");
            assert!(message.contains("仅迁入 TXT"));
        }
        other => panic!("期望 Unsupported，实际 {other:?}"),
    }
    let parser: Box<dyn LocalParser> = parser_for(LocalFormat::Epub);
    assert_eq!(parser.format(), LocalFormat::Epub);
    assert!(matches!(
        parser.open(path, &LocalOpenOptions::default()),
        Err(LocalError::Unsupported { .. })
    ));
    assert!(matches!(
        EpubParser.open(path, &LocalOpenOptions::default()),
        Err(LocalError::Unsupported { .. })
    ));
}

#[test]
fn unknown_extension_is_unsupported() {
    let err = open_local(Path::new("book.pdf"), &LocalOpenOptions::default()).unwrap_err();
    assert!(matches!(err, LocalError::Unsupported { ref format, .. } if format == "pdf"));
}

#[test]
fn streaming_index_reads_same_chapters_as_memory_for_utf8_sample() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/testdata/txt/txt-01-utf8-cn.txt");
    let bytes = std::fs::read(&path).unwrap();
    let memory = TxtBook::from_bytes(&bytes, None).unwrap();
    let idx = xy_reader_local::index_txt_streaming(&path, None).unwrap();
    assert!(idx.streaming);
    let titles: Vec<String> = idx.chapters.iter().map(|c| c.title.clone()).collect();
    let mem_titles: Vec<String> = memory.chapters().iter().map(|c| c.title.clone()).collect();
    assert_eq!(titles, mem_titles);
    for (i, ch) in idx.chapters.iter().enumerate() {
        let disk = xy_reader_local::normalize_newlines(
            &xy_reader_local::read_txt_range(&path, ch.start, ch.end).unwrap(),
        );
        assert_eq!(disk, memory.chapter_text(i).unwrap());
    }
}
