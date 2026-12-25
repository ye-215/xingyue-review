use s4_local_books::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Deserialize)]
struct Manifest {
    txt: Vec<TxtCase>,
    epub: Vec<EpubCase>,
    epub_security: Vec<SecCase>,
}
#[derive(Deserialize)]
struct TxtCase {
    id: String,
    file: String,
    encoding: String,
    plain_sha256: String,
    chapters: Vec<String>,
    chapter_count: usize,
    #[serde(default)]
    custom_rule: Option<String>,
    #[serde(default)]
    large: bool,
}
#[derive(Deserialize)]
struct EpubCase {
    id: String,
    file: String,
    valid: bool,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    toc: Vec<String>,
    #[serde(default)]
    spine_hrefs: Vec<String>,
    #[serde(default)]
    cover: Option<String>,
    #[serde(default)]
    text_must_contain: Vec<String>,
    #[serde(default)]
    expect_error: Option<String>,
}
#[derive(Deserialize)]
struct SecCase {
    id: String,
    file: String,
    expect_error: String,
}

#[derive(Serialize)]
struct TxtResult {
    id: String,
    file: String,
    large: bool,
    ok: bool,
    encoding_detected: String,
    encoding_expected: String,
    text_sha_match: bool,
    chapters_detected: usize,
    chapters_expected: usize,
    chapter_match: bool,
    first_last_ok: bool,
    parse_ms: f64,
    index_json_bytes: usize,
    rss_delta_kb: i64,
    ondemand_read_chars: usize,
    note: String,
}
#[derive(Serialize)]
struct EpubResult {
    id: String,
    file: String,
    ok: bool,
    expected_valid: bool,
    title: String,
    author: String,
    toc_match: bool,
    spine_match: bool,
    cover_match: bool,
    text_contains_ok: bool,
    text_chars: usize,
    parse_ms: f64,
    error_code: Option<String>,
    message: String,
}
#[derive(Serialize)]
struct SecResult {
    id: String,
    file: String,
    blocked: bool,
    error_code: Option<String>,
    expect: String,
    message: String,
}

#[derive(Serialize)]
struct Summary {
    txt_total: usize,
    txt_pass: usize,
    txt_small_decode_pass: usize,
    txt_small_total: usize,
    txt_chapter_hits: usize,
    txt_chapter_expected: usize,
    txt_chapter_accuracy: f64,
    txt_large_open_to_toc_ms: f64,
    txt_large_max_index_kb: f64,
    epub_total: usize,
    epub_pass: usize,
    epub_valid_total: usize,
    epub_valid_readable: usize,
    epub_meta_ok: usize,
    epub_toc_ok: usize,
    epub_spine_ok: usize,
    epub_invalid_rejected: usize,
    epub_invalid_total: usize,
    epub_security_total: usize,
    epub_security_blocked: usize,
}

fn rss_kb() -> i64 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| {
                l.split_whitespace()
                    .nth(1)
                    .and_then(|v| v.parse::<i64>().ok())
            })
        })
        .unwrap_or(0)
}
fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn run_txt(root: &Path, case: &TxtCase) -> TxtResult {
    let path = root.join("assets/testdata").join(&case.file);
    let t0 = Instant::now();
    if case.large {
        let rss0 = rss_kb();
        let res = index_txt_streaming(&path, case.custom_rule.as_deref());
        let rss1 = rss_kb();
        let elapsed = t0.elapsed().as_secs_f64() * 1000.0;
        match res {
            Ok((_text, enc, chapters, _len)) => {
                let index_json = serde_json::to_string(&chapters)
                    .map(|s| s.len())
                    .unwrap_or(0);
                let first_ok = chapters
                    .first()
                    .map(|c| c.title == case.chapters[0])
                    .unwrap_or(false);
                let last_ok = chapters
                    .last()
                    .map(|c| c.title == *case.chapters.last().unwrap())
                    .unwrap_or(false);
                let first_last_ok = first_ok && last_ok;
                let chapter_match = chapters.len() == case.chapter_count && first_last_ok;
                // 按需读取中间某一章
                let mid = chapters.get(chapters.len() / 2).cloned();
                let mut read_chars = 0usize;
                if let Some(c) = mid {
                    if let Ok(s) = read_range_from_disk(&path, c.start, c.end) {
                        read_chars = s.chars().count();
                    }
                }
                TxtResult {
                    id: case.id.clone(),
                    file: case.file.clone(),
                    large: true,
                    ok: enc == case.encoding && chapter_match && read_chars > 0,
                    encoding_detected: enc.to_string(),
                    encoding_expected: case.encoding.clone(),
                    text_sha_match: false,
                    chapters_detected: chapters.len(),
                    chapters_expected: case.chapter_count,
                    chapter_match,
                    first_last_ok,
                    parse_ms: elapsed,
                    index_json_bytes: index_json,
                    rss_delta_kb: rss1 - rss0,
                    ondemand_read_chars: read_chars,
                    note: "大文件流式索引，不保留全文；按需 seek 读取中间章节".into(),
                }
            }
            Err(e) => TxtResult {
                id: case.id.clone(),
                file: case.file.clone(),
                large: true,
                ok: false,
                encoding_detected: String::new(),
                encoding_expected: case.encoding.clone(),
                text_sha_match: false,
                chapters_detected: 0,
                chapters_expected: case.chapter_count,
                chapter_match: false,
                first_last_ok: false,
                parse_ms: elapsed,
                index_json_bytes: 0,
                rss_delta_kb: 0,
                ondemand_read_chars: 0,
                note: e.to_string(),
            },
        }
    } else {
        let bytes = fs::read(&path).expect("read txt");
        let res = parse_txt_small(&bytes, case.custom_rule.as_deref());
        let elapsed = t0.elapsed().as_secs_f64() * 1000.0;
        match res {
            Ok((text, enc, chapters)) => {
                let norm = normalize_newlines(&text);
                let sha_ok = sha256_hex(&norm) == case.plain_sha256;
                let titles: Vec<String> = chapters.iter().map(|c| c.title.clone()).collect();
                let chapter_match = titles == case.chapters;
                let index_json = serde_json::to_string(&chapters)
                    .map(|s| s.len())
                    .unwrap_or(0);
                TxtResult {
                    id: case.id.clone(),
                    file: case.file.clone(),
                    large: false,
                    ok: enc == case.encoding && sha_ok && chapter_match,
                    encoding_detected: enc.to_string(),
                    encoding_expected: case.encoding.clone(),
                    text_sha_match: sha_ok,
                    chapters_detected: chapters.len(),
                    chapters_expected: case.chapter_count,
                    chapter_match,
                    first_last_ok: chapter_match,
                    parse_ms: elapsed,
                    index_json_bytes: index_json,
                    rss_delta_kb: 0,
                    ondemand_read_chars: 0,
                    note: String::new(),
                }
            }
            Err(e) => TxtResult {
                id: case.id.clone(),
                file: case.file.clone(),
                large: false,
                ok: false,
                encoding_detected: String::new(),
                encoding_expected: case.encoding.clone(),
                text_sha_match: false,
                chapters_detected: 0,
                chapters_expected: case.chapter_count,
                chapter_match: false,
                first_last_ok: false,
                parse_ms: elapsed,
                index_json_bytes: 0,
                rss_delta_kb: 0,
                ondemand_read_chars: 0,
                note: e.to_string(),
            },
        }
    }
}

fn run_epub(root: &Path, case: &EpubCase) -> EpubResult {
    let path = root.join("assets/testdata").join(&case.file);
    let t0 = Instant::now();
    let res = open_epub(&path);
    let elapsed = t0.elapsed().as_secs_f64() * 1000.0;
    match res {
        Ok(book) => {
            let title_ok = book.title == case.title;
            let author_ok = book.author == case.author;
            let toc_match = book.toc == case.toc;
            let spine_match = book.spine_hrefs == case.spine_hrefs;
            let cover_match = book.cover == case.cover;
            let text_ok = case.text_must_contain.iter().all(|s| book.text.contains(s));
            let ok = case.valid
                && title_ok
                && author_ok
                && toc_match
                && spine_match
                && cover_match
                && text_ok;
            EpubResult {
                id: case.id.clone(),
                file: case.file.clone(),
                ok,
                expected_valid: case.valid,
                title: book.title.clone(),
                author: book.author.clone(),
                toc_match,
                spine_match,
                cover_match,
                text_contains_ok: text_ok,
                text_chars: book.text.chars().count(),
                parse_ms: elapsed,
                error_code: None,
                message: if case.valid {
                    if title_ok && author_ok {
                        String::new()
                    } else {
                        format!(
                            "标题/作者不匹配: title={:?} author={:?}",
                            book.title, book.author
                        )
                    }
                } else {
                    "预期非法包却被接受".into()
                },
            }
        }
        Err(e) => {
            let rejected_ok = !case.valid && case.expect_error.as_deref() == Some(e.code.as_str());
            EpubResult {
                id: case.id.clone(),
                file: case.file.clone(),
                ok: rejected_ok,
                expected_valid: case.valid,
                title: String::new(),
                author: String::new(),
                toc_match: false,
                spine_match: false,
                cover_match: false,
                text_contains_ok: false,
                text_chars: 0,
                parse_ms: elapsed,
                error_code: Some(e.code.clone()),
                message: if case.valid {
                    format!("解析失败: {e}")
                } else if rejected_ok {
                    e.message.clone()
                } else {
                    format!("错误码不符: got {} expect {:?}", e.code, case.expect_error)
                },
            }
        }
    }
}

fn run_sec(root: &Path, case: &SecCase) -> SecResult {
    let path = root.join("assets/testdata").join(&case.file);
    match open_epub(&path) {
        Ok(_) => SecResult {
            id: case.id.clone(),
            file: case.file.clone(),
            blocked: false,
            error_code: None,
            expect: case.expect_error.clone(),
            message: "安全样本未被拦截！".into(),
        },
        Err(e) => {
            let blocked = e.code == case.expect_error;
            SecResult {
                id: case.id.clone(),
                file: case.file.clone(),
                blocked,
                error_code: Some(e.code.clone()),
                expect: case.expect_error.clone(),
                message: e.message,
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
    };
    let manifest: Manifest = serde_json::from_str(
        &fs::read_to_string(root.join("assets/testdata/manifest.json")).expect("manifest"),
    )
    .expect("parse manifest");
    let txt: Vec<TxtResult> = manifest.txt.iter().map(|c| run_txt(&root, c)).collect();
    let epub: Vec<EpubResult> = manifest.epub.iter().map(|c| run_epub(&root, c)).collect();
    let sec: Vec<SecResult> = manifest
        .epub_security
        .iter()
        .map(|c| run_sec(&root, c))
        .collect();

    let small: Vec<&TxtResult> = txt.iter().filter(|r| !r.large).collect();
    let chapter_hits: usize = small
        .iter()
        .map(|r| {
            if r.chapter_match {
                r.chapters_expected
            } else {
                0
            }
        })
        .sum();
    let chapter_expected: usize = small.iter().map(|r| r.chapters_expected).sum();
    let large = txt.iter().find(|r| r.large);
    let valid_ep = epub.iter().filter(|r| r.expected_valid).collect::<Vec<_>>();
    let invalid_ep = epub
        .iter()
        .filter(|r| !r.expected_valid)
        .collect::<Vec<_>>();
    let summary = Summary {
        txt_total: txt.len(),
        txt_pass: txt.iter().filter(|r| r.ok).count(),
        txt_small_decode_pass: small
            .iter()
            .filter(|r| r.encoding_detected == r.encoding_expected && r.text_sha_match)
            .count(),
        txt_small_total: small.len(),
        txt_chapter_hits: chapter_hits,
        txt_chapter_expected: chapter_expected,
        txt_chapter_accuracy: if chapter_expected == 0 {
            1.0
        } else {
            chapter_hits as f64 / chapter_expected as f64
        },
        txt_large_open_to_toc_ms: large.map(|r| r.parse_ms).unwrap_or(-1.0),
        txt_large_max_index_kb: large
            .map(|r| r.index_json_bytes as f64 / 1024.0)
            .unwrap_or(0.0),
        epub_total: epub.len(),
        epub_pass: epub.iter().filter(|r| r.ok).count(),
        epub_valid_total: valid_ep.len(),
        epub_valid_readable: valid_ep.iter().filter(|r| r.error_code.is_none()).count(),
        epub_meta_ok: valid_ep
            .iter()
            .filter(|r| r.ok && r.text_contains_ok)
            .count(),
        epub_toc_ok: valid_ep.iter().filter(|r| r.toc_match).count(),
        epub_spine_ok: valid_ep.iter().filter(|r| r.spine_match).count(),
        epub_invalid_rejected: invalid_ep.iter().filter(|r| r.ok).count(),
        epub_invalid_total: invalid_ep.len(),
        epub_security_total: sec.len(),
        epub_security_blocked: sec.iter().filter(|r| r.blocked).count(),
    };
    let report =
        serde_json::json!({"summary": summary, "txt": txt, "epub": epub, "epub_security": sec});
    let out_dir = root.join("spikes/s4-local-books/out");
    let _ = fs::create_dir_all(&out_dir);
    fs::write(
        out_dir.join("s4-report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .expect("write report");
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
    println!("\n== TXT ==");
    for r in &txt {
        println!(
            "{} {} enc={} sha={} ch={}/{} ms={:.2} note={}",
            r.id,
            if r.ok { "PASS" } else { "FAIL" },
            r.encoding_detected,
            r.text_sha_match,
            r.chapters_detected,
            r.chapters_expected,
            r.parse_ms,
            r.note
        );
    }
    println!("\n== EPUB ==");
    for r in &epub {
        println!(
            "{} {} valid={} title={:?} toc={} spine={} cover={} text={} ms={:.2} err={:?} {}",
            r.id,
            if r.ok { "PASS" } else { "FAIL" },
            r.expected_valid,
            r.title,
            r.toc_match,
            r.spine_match,
            r.cover_match,
            r.text_contains_ok,
            r.parse_ms,
            r.error_code,
            r.message
        );
    }
    println!("\n== EPUB Security ==");
    for r in &sec {
        println!(
            "{} {} expect={} got={:?} {}",
            r.id,
            if r.blocked { "BLOCKED" } else { "FAIL" },
            r.expect,
            r.error_code,
            r.message
        );
    }
    let all_ok = summary.txt_pass == summary.txt_total
        && summary.epub_pass == summary.epub_total
        && summary.epub_security_blocked == summary.epub_security_total
        && summary.txt_small_decode_pass == summary.txt_small_total
        && summary.txt_chapter_accuracy >= 0.95
        && summary.epub_valid_readable >= 9
        && summary.epub_security_blocked == summary.epub_security_total;
    println!("\nOVERALL: {}", if all_ok { "PASS" } else { "FAIL" });
    if !all_ok {
        std::process::exit(1);
    }
}
