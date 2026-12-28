//! XY-PLAN-023 CHAIN-03：受限读取与原子写基础回归（不弹真实系统对话框）。
use super::{read_binary_limited, read_text_limited, write_atomic, FileToolError};
use std::fs;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xingyue-files-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn read_binary_limit_and_missing_and_directory_errors() {
    let dir = temp_dir("read");
    let file = dir.join("a.bin");
    fs::write(&file, b"hello").unwrap();
    assert_eq!(read_binary_limited(&file, 5).unwrap(), b"hello");
    assert!(matches!(
        read_binary_limited(&file, 4),
        Err(FileToolError::TooLarge { limit: 4 })
    ));
    assert!(matches!(
        read_binary_limited(&dir, 10),
        Err(FileToolError::NotAFile)
    ));
    assert!(matches!(
        read_binary_limited(&dir.join("missing"), 10),
        Err(FileToolError::NotFound)
    ));
    let _cleanup = fs::remove_dir_all(&dir);
}

#[test]
fn read_text_limited_preserves_safe_chinese_errors_and_bom() {
    let dir = temp_dir("text");
    let file = dir.join("book.json");
    fs::write(&file, [0xEF, 0xBB, 0xBF, b'{', b'}']).unwrap();
    assert_eq!(read_text_limited(&file, 16).unwrap(), "{}");
    fs::write(&file, b"12345678").unwrap();
    assert_eq!(read_text_limited(&file, 7).unwrap_err(), "文件超过大小上限");
    fs::write(&file, [0xFF, 0xFF, 0xFF]).unwrap();
    assert_eq!(
        read_text_limited(&file, 16).unwrap_err(),
        "书源文件不是有效的 UTF-8/UTF-16 文本"
    );
    let _cleanup = fs::remove_dir_all(&dir);
}

#[test]
fn write_atomic_creates_and_replaces_and_cleans_temp_files() {
    let dir = temp_dir("write");
    let file = dir.join("out.txt");
    write_atomic(&file, b"first").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"first");
    write_atomic(&file, b"second-longer").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"second-longer");
    let entries = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(entries, vec!["out.txt".to_string()]);
    assert!(matches!(
        write_atomic(&dir.join("missing").join("x"), b"x"),
        Err(FileToolError::NotFound)
    ));
    let _cleanup = fs::remove_dir_all(&dir);
}
