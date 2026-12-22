use std::fs;
use std::process::Command;

use serde_json::Value;

fn font_path() -> String {
    format!(
        "{}/../../assets/fonts/XingYueTestSans.otf",
        env!("CARGO_MANIFEST_DIR")
    )
}

#[test]
fn cli_read_resumes_progress_after_process_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let txt = tmp.path().join("进程恢复测试.txt");
    let db = tmp.path().join("library.db");
    let content = format!(
        "第一章 开端\n{}\n第二章 继续\n{}\n",
        "开端正文用于分页与进度测试。".repeat(80),
        "继续正文用于跨进程恢复进度。".repeat(80)
    );
    fs::write(&txt, content.as_bytes()).unwrap();

    let bin = env!("CARGO_BIN_EXE_xy-cli");
    let font = font_path();

    // 进程 1：打开第 2 章、偏移 33、渲染 1 页，退出时 shutdown flush 进度
    let out1 = Command::new(bin)
        .args([
            "read",
            "--txt",
            txt.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--font",
            &font,
            "--chapter",
            "1",
            "--offset",
            "33",
            "--pages",
            "1",
        ])
        .output()
        .expect("启动 xy-cli 失败");
    assert!(
        out1.status.success(),
        "首次读取失败: stdout={} stderr={}",
        String::from_utf8_lossy(&out1.stdout),
        String::from_utf8_lossy(&out1.stderr)
    );
    let v1: Value = serde_json::from_slice(&out1.stdout).expect("首次输出应为 JSON");
    let d1 = &v1["data"];
    let book_id = d1["book_id"].as_i64().expect("book_id");
    assert_eq!(d1["resumed"], false);
    assert_eq!(d1["opened"]["chapter_idx"], 1);
    assert_eq!(d1["opened"]["anchor"]["chapter_idx"], 1);
    assert_eq!(d1["opened"]["anchor"]["char_offset"], 33);
    assert_eq!(d1["view_model"]["anchor"]["chapter_idx"], 1);
    assert_eq!(d1["view_model"]["anchor"]["char_offset"], 33);
    assert_eq!(d1["progress_saved"]["anchor"]["chapter_idx"], 1);
    assert_eq!(d1["progress_saved"]["anchor"]["char_offset"], 33);
    assert_eq!(d1["progress_saved"]["device_id"], "xy-cli");
    let events = d1["events"].as_array().expect("events 数组");
    assert_eq!(events.len(), 2, "应输出章节打开 + 1 页光栅事件");
    assert_eq!(events[0]["kind"], "chapter_opened");
    assert_eq!(events[1]["kind"], "page_rendered");
    assert_eq!(events[1]["chapter_idx"], 1);
    assert_eq!(events[1]["frame_width"], 1080);
    assert_eq!(events[1]["frame_height"], 2400);
    assert_eq!(events[1]["frame_bytes"], 1080 * 2400 * 4);

    // 进程 2（全新进程，仅共享 SQLite 文件与 TXT）：--resume 恢复到第 2 章偏移 33
    let out2 = Command::new(bin)
        .args([
            "read",
            "--txt",
            txt.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--font",
            &font,
            "--resume",
            "--pages",
            "1",
        ])
        .output()
        .expect("启动第二个 xy-cli 进程失败");
    assert!(
        out2.status.success(),
        "恢复读取失败: stdout={} stderr={}",
        String::from_utf8_lossy(&out2.stdout),
        String::from_utf8_lossy(&out2.stderr)
    );
    let v2: Value = serde_json::from_slice(&out2.stdout).expect("恢复输出应为 JSON");
    let d2 = &v2["data"];
    assert_eq!(
        d2["book_id"].as_i64(),
        Some(book_id),
        "同一本地书复用 book_id"
    );
    assert_eq!(d2["resumed"], true);
    assert_eq!(d2["opened"]["chapter_idx"], 1);
    assert_eq!(d2["opened"]["anchor"]["chapter_idx"], 1);
    assert_eq!(d2["opened"]["anchor"]["char_offset"], 33);
    assert_eq!(d2["view_model"]["anchor"]["char_offset"], 33);
    assert_eq!(d2["view_model"]["chapter_title"], "第二章 继续");
    assert_eq!(d2["events"][0]["kind"], "chapter_opened");
    assert_eq!(d2["events"][1]["kind"], "page_rendered");
    // 第二次渲染同一章同一页命中页面缓存？跨进程无内存缓存，应为 false（新进程重新渲染）
    assert_eq!(d2["events"][1]["cached"], false);
}
