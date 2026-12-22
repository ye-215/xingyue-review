//! 用同一 S4 样本集评估 ebook-rs 0.23.1（仅解析，不启用 server/mcp 等默认特性）。
use std::fs;
use std::path::Path;
use std::time::Instant;

fn flatten_toc(points: &[ebook_rs::nav::NavPoint]) -> Vec<String> {
    let mut out = Vec::new();
    for p in points {
        out.push(p.label.clone());
        out.extend(flatten_toc(&p.subitems));
    }
    out
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(Path::new(&root).join("assets/testdata/manifest.json")).unwrap()).unwrap();
    let mut out = Vec::new();
    let base = Path::new(&root).join("assets/testdata");
    for case in manifest["epub"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let p = base.join(case["file"].as_str().unwrap());
        let t = Instant::now();
        let r = ebook_rs::Book::from_file(&p);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        match r {
            Ok(b) => {
                let secs = b.sections();
                let text_chars: usize = secs.iter().map(|s| s.plain_text.chars().count()).sum();
                let toc: Vec<String> = flatten_toc(b.toc());
                let musts = case["text_must_contain"].as_array().cloned().unwrap_or_default();
                let joined: String = secs.iter().map(|s| s.plain_text.as_str()).collect::<Vec<_>>().join("\n");
                let text_ok = musts.iter().all(|m| joined.contains(m.as_str().unwrap()));
                let title_ok = b.metadata().title == case["title"].as_str().unwrap();
                let author_ok = b.metadata().creator() == case["author"].as_str().unwrap();
                let expect_toc: Vec<String> = serde_json::from_value(case["toc"].clone()).unwrap();
                let toc_ok = toc == expect_toc;
                let hrefs: Vec<String> = secs.iter().map(|s| s.href.clone()).collect();
                let expect_spine: Vec<String> = serde_json::from_value(case["spine_hrefs"].clone()).unwrap();
                let spine_ok = hrefs == expect_spine;
                out.push(serde_json::json!({"id": id, "file": case["file"], "valid_expected": case["valid"],
                    "accepted": true, "ok": case["valid"].as_bool().unwrap() && title_ok && author_ok && toc_ok && spine_ok && text_ok,
                    "title": b.metadata().title, "author": b.metadata().creator(), "sections": secs.len(), "toc": toc,
                    "spine_hrefs": hrefs, "text_chars": text_chars, "ms": ms,
                    "title_ok": title_ok, "author_ok": author_ok, "toc_ok": toc_ok, "spine_ok": spine_ok, "text_ok": text_ok}));
            }
            Err(e) => {
                let expect_err = case["valid"].as_bool() == Some(false);
                out.push(serde_json::json!({"id": id, "file": case["file"], "valid_expected": case["valid"],
                    "accepted": false, "ok": expect_err, "error": e.to_string(), "ms": ms}));
            }
        }
    }
    for case in manifest["epub_security"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let p = base.join(case["file"].as_str().unwrap());
        let r = ebook_rs::Book::from_file(&p);
        out.push(match r {
            Ok(_) => serde_json::json!({"id": id, "file": case["file"], "security": true, "blocked": false}),
            Err(e) => serde_json::json!({"id": id, "file": case["file"], "security": true, "blocked": true, "error": e.to_string()}),
        });
    }
    // TXT 支持评估：挑 6 个代表样本
    let txt_ids = ["txt-01", "txt-02", "txt-05", "txt-07", "txt-11", "txt-20"];
    for case in manifest["txt"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        if !txt_ids.contains(&id) { continue; }
        let p = base.join(case["file"].as_str().unwrap());
        let t = Instant::now();
        let r = ebook_rs::Book::from_file(&p);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        match r {
            Ok(b) => {
                let text: String = b.sections().iter().map(|s| s.plain_text.as_str()).collect::<Vec<_>>().join("\n");
                let expect: Vec<String> = serde_json::from_value(case["chapters"].clone()).unwrap();
                let toc: Vec<String> = flatten_toc(b.toc());
                out.push(serde_json::json!({"id": id, "file": case["file"], "txt": true, "accepted": true, "title": b.metadata().title,
                    "sections": b.sections().len(), "toc": toc, "expect_chapters": expect, "text_chars": text.chars().count(), "ms": ms}));
            }
            Err(e) => out.push(serde_json::json!({"id": id, "file": case["file"], "txt": true, "accepted": false, "error": e.to_string(), "ms": ms})),
        }
    }
    let report = serde_json::json!({"crate": "ebook-rs", "version": "0.23.1", "features": "default-features=false", "results": out});
    fs::write(Path::new(&root).join("spikes/s4-ebookrs-eval/out.json"), serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
