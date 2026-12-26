//! S4 黄金样本回归：19 个小 TXT 的编码/解码哈希/分章全部对齐 manifest。

use std::path::PathBuf;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use xy_reader_local::{normalize_newlines, TxtBook};

#[derive(Debug, Deserialize)]
struct Manifest {
    txt: Vec<TxtCase>,
}

#[derive(Debug, Deserialize)]
struct TxtCase {
    id: String,
    file: String,
    encoding: String,
    plain_sha256: String,
    #[serde(default)]
    chapters: Vec<String>,
    chapter_count: usize,
    #[serde(default)]
    custom_rule: Option<String>,
    #[serde(default)]
    large: bool,
    #[serde(default)]
    size_bytes: Option<u64>,
}

fn testdata_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/testdata")
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    format!("{:x}", h.finalize())
}

fn load_manifest() -> Manifest {
    let path = testdata_dir().join("manifest.json");
    let raw = std::fs::read_to_string(&path).expect("读取 manifest.json");
    serde_json::from_str(&raw).expect("解析 manifest.json")
}

#[test]
fn golden_txt_small_decode_hash_and_chapters() {
    let manifest = load_manifest();
    let small: Vec<&TxtCase> = manifest.txt.iter().filter(|c| !c.large).collect();
    assert_eq!(small.len(), 19, "黄金小 TXT 样本数应为 19");

    let mut total_chapters = 0usize;
    let mut total_bytes = 0usize;
    for case in small {
        let path = testdata_dir().join(&case.file);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{} 读取失败: {e}", case.id));
        total_bytes += bytes.len();
        let book = TxtBook::from_bytes(&bytes, case.custom_rule.as_deref())
            .unwrap_or_else(|e| panic!("{} 打开失败: {e}", case.id));

        assert_eq!(book.encoding(), case.encoding, "{} 编码识别不符", case.id);
        let text = book.decoded_text().expect("小文件应驻留内存");
        assert_eq!(
            sha256_hex(&normalize_newlines(text)),
            case.plain_sha256,
            "{} 解码哈希不符",
            case.id
        );

        let titles: Vec<String> = book.chapters().iter().map(|c| c.title.clone()).collect();
        assert_eq!(titles, case.chapters, "{} 章节标题不符", case.id);
        assert_eq!(
            book.chapters().len(),
            case.chapter_count,
            "{} 章节数不符",
            case.id
        );
        total_chapters += book.chapters().len();

        // 每章均可按区间读取，返回内容为标题行起始且换行已规范化。
        for (idx, ch) in book.chapters().iter().enumerate() {
            let body = book
                .chapter_text(idx)
                .unwrap_or_else(|e| panic!("{} 第 {idx} 章读取失败: {e}", case.id));
            let expected_raw = &text[ch.start as usize..ch.end as usize];
            assert_eq!(
                body,
                normalize_newlines(expected_raw),
                "{} 第 {idx} 章区间不一致",
                case.id
            );
            assert!(!body.contains('\r'), "{} 第 {idx} 章未规范化换行", case.id);
            assert!(
                body.trim_start().starts_with(ch.title.as_str()),
                "{} 第 {idx} 章未从标题行开始",
                case.id
            );
        }

        // 磁盘打开小文件走内存模式，结果应与内存解析一致。
        let opened = TxtBook::open(&path, case.custom_rule.as_deref())
            .unwrap_or_else(|e| panic!("{} 磁盘打开失败: {e}", case.id));
        assert!(!opened.is_streaming(), "{} 小文件不应走流式", case.id);
        assert_eq!(
            opened.encoding(),
            book.encoding(),
            "{} 磁盘编码不符",
            case.id
        );
        assert_eq!(
            opened.chapters(),
            book.chapters(),
            "{} 磁盘章节不符",
            case.id
        );
    }

    assert_eq!(total_chapters, 69, "黄金小 TXT 分章合计应为 69");
    assert!(total_bytes > 0);
}

#[test]
fn golden_manifest_large_case_is_present_in_manifest() {
    let manifest = load_manifest();
    let large: Vec<&TxtCase> = manifest.txt.iter().filter(|c| c.large).collect();
    assert_eq!(large.len(), 1);
    let case = large[0];
    assert_eq!(case.id, "txt-20");
    assert_eq!(case.encoding, "UTF-8");
    assert_eq!(case.chapter_count, 1200);
    assert_eq!(case.size_bytes, Some(104_857_620));
    assert_eq!(
        case.chapters,
        vec![
            "第1章 长卷之1".to_string(),
            "第1200章 长卷之1200".to_string()
        ]
    );
}
