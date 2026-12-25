//! T14 DoD：命令行调试入口离线跑通 search/explore/detail/toc/content 5 链路。
use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn cli_chain_runs_five_links_offline() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("search.html"),
        r#"<div class="book"><span class="name">测试书</span><span class="author">作者甲</span><a href="/book/1">详情</a><span class="last">第一章 开始</span></div>"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("explore.html"),
        r#"<div class="book"><span class="name">测试书</span><span class="author">作者甲</span><a href="/book/1">详情</a><span class="last">第一章 开始</span></div>"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("book.html"),
        r#"<h1 class="bname">测试书</h1><span class="bauthor">作者甲</span><a class="toc" href="/toc/1">目录</a>"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("toc.html"),
        r#"<div class="ch"><a href="/chapter/1">第一章 开始</a></div><div class="ch"><a href="/chapter/2">第二章 继续</a></div>"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("chapter.html"),
        r#"<h2 class="ctitle">第一章 开始</h2><div class="content"><p>山雨欲来风满楼，少年提剑出江南。长街灯火照归人，一夜春风吹又生。广告</p><p>第二段继续展开故事，这段正文需要足够长才能通过五十字阈值校验，确保内容完整可读。</p></div>"#,
    )
    .unwrap();
    let manifest = serde_json::json!({
        "responses": [
            {"url": "https://replay.example/search", "prefix": true, "file": "search.html"},
            {"url": "https://replay.example/explore", "prefix": true, "file": "explore.html"},
            {"url": "https://replay.example/book/1", "file": "book.html"},
            {"url": "https://replay.example/toc/1", "file": "toc.html"},
            {"url": "https://replay.example/chapter/1", "file": "chapter.html"}
        ]
    });
    fs::write(
        dir.path().join("replay.json"),
        serde_json::to_string(&manifest).unwrap(),
    )
    .unwrap();
    let source = serde_json::json!({
        "bookSourceUrl": "https://replay.example",
        "bookSourceName": "回放测试源",
        "searchUrl": "https://replay.example/search?q={{key}}",
        "exploreUrl": "https://replay.example/explore",
        "ruleSearch": {"bookList":"class.book","name":"class.name@text","author":"class.author@text","bookUrl":"tag.a@href","lastChapter":"class.last@text"},
        "ruleBookInfo": {"name":"class.bname@text","author":"class.bauthor@text","tocUrl":"class.toc@href"},
        "ruleToc": {"chapterList":"class.ch","chapterName":"tag.a@text","chapterUrl":"tag.a@href"},
        "ruleContent": {"content":"class.content@html","title":"class.ctitle@text","replaceRegex":"##广告##"}
    });
    fs::write(
        dir.path().join("source.json"),
        serde_json::to_string(&source).unwrap(),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_xy-cli"))
        .args([
            "chain",
            "--source",
            dir.path().join("source.json").to_str().unwrap(),
            "--replay",
            dir.path().join("replay.json").to_str().unwrap(),
            "--key",
            "剑来",
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit={:?}\nstdout={stdout}\nstderr={stderr}",
        output.status.code()
    );
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(v["ok"], true, "report={stdout}");
    for stage in ["search", "explore", "detail", "toc", "content"] {
        assert_eq!(
            v["stages"][stage]["ok"], true,
            "stage {stage} failed: {stdout}"
        );
    }
    let content = v["stages"]["content"]["data"]["content"].as_str().unwrap();
    assert!(content.contains("山雨欲来风满楼"));
    assert!(!content.contains("广告"), "replaceRegex 应净化正文");
    assert_eq!(v["stages"]["content"]["data"]["title"], "第一章 开始");
    assert_eq!(
        v["stages"]["toc"]["data"]["chapters"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
