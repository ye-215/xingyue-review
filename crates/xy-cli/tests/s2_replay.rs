//! S2 录制语料离线回放回归：使用 `corpus/private/unique.json` 中的 SRC-0272 书源与
//! `corpus/reports/s2/pages/SRC-0272_*` 录制页面跑 5 链路；私有语料不存在时跳过（不访问网络）。
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn s2_src_0272_offline_replay_regression() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pages = root.join("corpus/reports/s2/pages");
    let unique = root.join("corpus/private/unique.json");
    if !unique.exists() || !pages.join("SRC-0272_explore.txt").exists() {
        eprintln!("skip: S2 private corpus not present");
        return;
    }
    let sources: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&unique).unwrap()).unwrap();
    let source = sources
        .as_array()
        .unwrap()
        .iter()
        .find(|s| {
            s.get("bookSourceUrl")
                .and_then(|v| v.as_str())
                .map(str::trim)
                == Some("http://m.gulongbbs.com")
        })
        .expect("SRC-0272 source present")
        .clone();
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("source.json"),
        serde_json::to_string(&source).unwrap(),
    )
    .unwrap();
    let p = |name: &str| pages.join(name).to_string_lossy().to_string();
    let manifest = serde_json::json!({
        "responses": [
            {"url": "http://m.gulongbbs.com/index.php", "prefix": true, "file": p("SRC-0272_search_0.txt")},
            {"url": "https://m.gulongbbs.com/wuxia/aofeiyang/", "file": p("SRC-0272_explore.txt")},
            {"url": "https://m.gulongbbs.com/wuxia/aofeiyang/xldd/43573.html", "file": p("SRC-0272_content.txt")},
            {"url": "https://m.gulongbbs.com/wuxia/aofeiyang/xldd/", "prefix": true, "file": p("SRC-0272_info.txt")}
        ]
    });
    fs::write(
        dir.path().join("replay.json"),
        serde_json::to_string(&manifest).unwrap(),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xy-cli"))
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
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit={:?}\nstdout={stdout}\nstderr={stderr}",
        out.status.code()
    );
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(v["ok"], true);
    for stage in ["search", "explore", "detail", "toc", "content"] {
        assert_eq!(v["stages"][stage]["ok"], true, "stage {stage}: {stdout}");
    }
    assert_eq!(
        v["stages"]["toc"]["data"]["chapters"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    let content = v["stages"]["content"]["data"]["content"].as_str().unwrap();
    assert!(content.contains("铅云低垂"));
    assert_eq!(v["stages"]["content"]["data"]["title"], "第一章");
}
