//! 100MB TXT 流式索引性能与按需读取；以及大文件非 UTF-8 回退路径。

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use xy_reader_local::{index_txt_streaming, LocalError, TxtBook, DEFAULT_STREAM_THRESHOLD};

fn large_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/testdata/txt/txt-20-large-100mb.txt")
}

#[test]
fn large_100mb_txt_streaming_index_within_3s_and_on_demand_read() {
    let path = large_path();
    if !path.exists() {
        eprintln!("跳过 100MB 测试：样本不存在（由 assets/testdata 生成脚本产出）");
        return;
    }

    let started = Instant::now();
    let book = TxtBook::open(&path, None).expect("打开 100MB TXT");
    let elapsed = started.elapsed();

    assert!(book.is_streaming(), "100MB 文件应走流式索引");
    assert_eq!(book.encoding(), "UTF-8");
    assert_eq!(book.file_len(), 104_857_620);
    assert!(book.decoded_text().is_none(), "流式模式不应把全文载入内存");
    assert_eq!(book.chapters().len(), 1200);
    assert_eq!(book.chapters()[0].title, "第1章 长卷之1");
    assert_eq!(book.chapters()[1199].title, "第1200章 长卷之1200");
    assert_eq!(book.chapters()[0].start, 0);
    assert_eq!(book.chapters()[1199].end, book.file_len());
    // 3s 目标按 release/真机口径验收；debug 单测受未优化正则影响，仅做宽松看门狗。
    let budget = if cfg!(debug_assertions) {
        Duration::from_millis(8000)
    } else {
        Duration::from_millis(3000)
    };
    assert!(
        elapsed <= budget,
        "100MB 流式索引耗时 {elapsed:?}，超过目标 {budget:?}"
    );
    eprintln!(
        "100MB TXT 流式索引: {:.1} ms / {} 章",
        elapsed.as_secs_f64() * 1000.0,
        book.chapters().len()
    );

    let first = book.chapter_text(0).expect("读取第 1 章");
    assert!(first.starts_with("第1章 长卷之1"));
    assert!(!first.contains('\r'));
    assert!(first.len() > 100);

    let middle = book.chapter_text(600).expect("读取第 601 章");
    assert!(middle.starts_with("第601章 长卷之601"));

    let last = book.chapter_text(1199).expect("读取最后一章");
    assert!(last.starts_with("第1200章 长卷之1200"));
    assert!(last.len() > 100);

    let err = book.chapter_text(1200).unwrap_err();
    assert!(matches!(
        err,
        LocalError::OutOfRange {
            index: 1200,
            len: 1200
        }
    ));
}

#[test]
fn streaming_rejects_non_utf8_large_file() {
    let dir = std::env::temp_dir().join(format!("xy-local-stream-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("gbk-large.txt");
    let mut text = String::from("第一章 开始\n");
    text.push_str(&"中文正文测试内容，用于触发 GB18030 解码。\n".repeat(60_000));
    let (encoded, _, had_err) = encoding_rs::GB18030.encode(&text);
    assert!(!had_err);
    assert!(encoded.len() as u64 > DEFAULT_STREAM_THRESHOLD);
    std::fs::write(&path, &encoded).unwrap();

    let err = index_txt_streaming(&path, None).unwrap_err();
    assert!(
        matches!(err, LocalError::Decode(_)),
        "非 UTF-8 流式应报 Decode: {err}"
    );

    // TxtBook::open 对大文件非 UTF-8 回退全量解码，保证 GBK 书可读。
    let book = TxtBook::open(&path, None).unwrap();
    assert!(!book.is_streaming());
    assert_eq!(book.encoding(), "GB18030");
    assert_eq!(book.chapters().len(), 1);
    assert_eq!(book.chapters()[0].title, "第一章 开始");
    assert!(book.chapter_text(0).unwrap().starts_with("第一章 开始\n"));

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn empty_and_single_line_files_are_handled() {
    let empty = TxtBook::from_bytes(&[], None).unwrap();
    assert_eq!(empty.encoding(), "UTF-8");
    assert!(empty.chapters().is_empty());
    assert!(matches!(
        empty.chapter_text(0),
        Err(LocalError::OutOfRange { .. })
    ));

    let no_heading =
        TxtBook::from_bytes("只有正文，没有标题行。\n第二行。\n".as_bytes(), None).unwrap();
    assert!(
        no_heading.chapters().is_empty(),
        "与 S4 黄金口径一致：无标题行返回 0 章"
    );

    let one = TxtBook::from_bytes("第1章 唯一\n正文\n".as_bytes(), None).unwrap();
    assert_eq!(one.chapters().len(), 1);
    assert_eq!(one.chapter_text(0).unwrap(), "第1章 唯一\n正文\n");
}

#[test]
fn streaming_small_utf8_bom_offsets_include_bom() {
    let dir = std::env::temp_dir().join(format!("xy-local-bom-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bom.txt");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice("第1章 BOM\n正文\n第2章 继续\n尾\n".as_bytes());
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(&bytes).unwrap();
    drop(f);

    let idx = index_txt_streaming(&path, None).unwrap();
    assert_eq!(idx.chapters.len(), 2);
    assert_eq!(idx.chapters[0].start, 3, "带 BOM 的偏移应从 3 开始");
    assert_eq!(idx.chapters[0].title, "第1章 BOM");
    assert_eq!(
        xy_reader_local::read_txt_range(&path, idx.chapters[0].start, idx.chapters[0].end).unwrap(),
        "第1章 BOM\n正文\n"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn heading_crossing_chunk_boundary_is_detected() {
    let dir = std::env::temp_dir().join(format!("xy-local-boundary-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("boundary.txt");
    let filler = format!("{}\n", "a".repeat(65_530));
    let heading_offset = filler.len() as u64;
    assert!(heading_offset < 65_536 && heading_offset + "第1章 边界\n".len() as u64 > 65_536);
    let content = format!("{filler}第1章 边界\n正文一\n第2章 后续\n正文二\n");
    std::fs::write(&path, content).unwrap();

    let idx = index_txt_streaming(&path, None).unwrap();
    assert_eq!(idx.chapters.len(), 2);
    assert_eq!(idx.chapters[0].title, "第1章 边界");
    assert_eq!(idx.chapters[0].start, heading_offset);
    assert_eq!(idx.chapters[1].title, "第2章 后续");
    assert_eq!(
        xy_reader_local::read_txt_range(&path, idx.chapters[0].start, idx.chapters[0].end).unwrap(),
        "第1章 边界\n正文一\n"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn overlong_line_is_skipped_without_breaking_streaming_index() {
    let dir = std::env::temp_dir().join(format!("xy-local-longline-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("longline.txt");
    let long_len = 3 * 1024 * 1024;
    let mut content = "a".repeat(long_len);
    content.push('\n');
    content.push_str("第1章 超长行之后\n正文\n");
    std::fs::write(&path, &content).unwrap();

    let idx = index_txt_streaming(&path, None).unwrap();
    assert_eq!(idx.chapters.len(), 1);
    assert_eq!(idx.chapters[0].title, "第1章 超长行之后");
    assert_eq!(idx.chapters[0].start, long_len as u64 + 1);
    assert_eq!(
        xy_reader_local::read_txt_range(&path, idx.chapters[0].start, idx.chapters[0].end).unwrap(),
        "第1章 超长行之后\n正文\n"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn read_txt_range_rejects_invalid_or_out_of_bounds_ranges() {
    let path = large_path();
    if !path.exists() {
        eprintln!("跳过区间测试：100MB 样本不存在");
        return;
    }
    assert!(matches!(
        xy_reader_local::read_txt_range(&path, 10, 5),
        Err(LocalError::Io(_))
    ));
    assert!(matches!(
        xy_reader_local::read_txt_range(&path, 0, 200 * 1024 * 1024),
        Err(LocalError::Io(_))
    ));
    assert!(matches!(
        xy_reader_local::read_txt_range(&path, u64::MAX - 1, u64::MAX),
        Err(LocalError::Io(_))
    ));
}
