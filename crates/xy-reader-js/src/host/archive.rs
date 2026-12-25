//! 缓存目录与 zip/7z 归档读取（沙箱路径，旧 `xy-js/src/host.rs` 迁移）。

use super::args::decode_with;
use std::io::Read;
use std::path::PathBuf;

pub fn cache_dir() -> PathBuf {
    let d = std::env::temp_dir().join("xingyue-s2-cache");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn safe_cache_path(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name.contains("..") || name.starts_with('/') {
        return Err(format!("bad_cache_path: {name}"));
    }
    Ok(cache_dir().join(name))
}

const ARCHIVE_MAX_ENTRIES: usize = 2048;
const ARCHIVE_MAX_TOTAL: u64 = 128 * 1024 * 1024;

pub fn archive_out_dir(path: &PathBuf) -> PathBuf {
    let stem = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("archive");
    cache_dir().join(format!("{stem}_x"))
}

pub fn limited_read(mut r: impl std::io::Read, max: u64) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let mut limited = (&mut r).take(max + 1);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("archive_read: {e}"))?;
    if buf.len() as u64 > max {
        return Err("archive_entry_too_large".into());
    }
    Ok(buf)
}

pub fn extract_zip(path: &PathBuf) -> Result<PathBuf, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("zip_open: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("zip_parse: {e}"))?;
    if archive.len() > ARCHIVE_MAX_ENTRIES {
        return Err("zip_too_many_entries".into());
    }
    let out_dir = archive_out_dir(path);
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("zip_mkdir: {e}"))?;
    let mut total: u64 = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("zip_entry: {e}"))?;
        let rel = match entry.enclosed_name() {
            Some(p) => p.to_path_buf(),
            None => return Err("zip_path_traversal_blocked".into()),
        };
        let dest = out_dir.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&dest).map_err(|e| format!("zip_mkdir: {e}"))?;
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("zip_mkdir: {e}"))?;
        }
        let size = entry.size();
        if size > 32 * 1024 * 1024 || total.saturating_add(size) > ARCHIVE_MAX_TOTAL {
            return Err("zip_uncompressed_limit_exceeded".into());
        }
        let mut out = std::fs::File::create(&dest).map_err(|e| format!("zip_create: {e}"))?;
        let n = std::io::copy(&mut entry, &mut out).map_err(|e| format!("zip_extract: {e}"))?;
        total = total.saturating_add(n);
    }
    Ok(out_dir)
}

pub fn extract_7z(path: &PathBuf) -> Result<PathBuf, String> {
    use sevenz_rust::{Password, SevenZReader};
    let out_dir = archive_out_dir(path);
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("7z_mkdir: {e}"))?;
    let mut reader =
        SevenZReader::open(path, Password::empty()).map_err(|e| format!("7z_open: {e}"))?;
    let mut total: u64 = 0;
    let mut count: usize = 0;
    let mut bad: Option<String> = None;
    reader
        .for_each_entries(|entry, r| {
            count += 1;
            if count > ARCHIVE_MAX_ENTRIES {
                bad = Some("7z_too_many_entries".into());
                return Ok(false);
            }
            let name = entry.name.replace("\\", "/");
            let rel = match std::path::Path::new(&name)
                .components()
                .collect::<Vec<_>>()
                .as_slice()
            {
                comps
                    if comps.iter().any(|c| {
                        matches!(
                            c,
                            std::path::Component::ParentDir
                                | std::path::Component::RootDir
                                | std::path::Component::Prefix(_)
                        )
                    }) =>
                {
                    bad = Some("7z_path_traversal_blocked".into());
                    return Ok(false);
                }
                _ => std::path::PathBuf::from(&name),
            };
            let dest = out_dir.join(rel);
            if entry.is_directory {
                let _ = std::fs::create_dir_all(&dest);
                return Ok(true);
            }
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut out = std::fs::File::create(&dest)
                .map_err(|e| sevenz_rust::Error::io(std::io::Error::other(e.to_string())))?;
            let remaining = ARCHIVE_MAX_TOTAL.saturating_sub(total);
            let cap = remaining.min(32 * 1024 * 1024);
            let n = std::io::copy(&mut (&mut *r).take(cap + 1), &mut out)
                .map_err(|e| sevenz_rust::Error::io(e))?;
            if n > cap {
                bad = Some("7z_uncompressed_limit_exceeded".into());
                return Ok(false);
            }
            total = total.saturating_add(n);
            Ok(true)
        })
        .map_err(|e| format!("7z_extract: {e}"))?;
    if let Some(e) = bad {
        return Err(e);
    }
    Ok(out_dir)
}

pub fn unpack_archive(path: &PathBuf) -> Result<PathBuf, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("archive_open: {e}"))?;
    let mut magic = [0u8; 6];
    use std::io::Read;
    let n = f
        .read(&mut magic)
        .map_err(|e| format!("archive_read: {e}"))?;
    if n >= 4 && &magic[..4] == b"PK\x03\x04" {
        return extract_zip(path);
    }
    if n >= 6 && &magic[..6] == b"7z\xBC\xAF\x27\x1C" {
        return extract_7z(path);
    }
    Err("unsupported_archive_format (支持 zip / 7z；rar 列入扩展)".into())
}

pub fn read_named_zip_entry(path: &PathBuf, name: &str) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("zip_open: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("zip_parse: {e}"))?;
    let entry = archive
        .by_name(name)
        .map_err(|e| format!("zip_entry_not_found {name}: {e}"))?;
    limited_read(entry, 32 * 1024 * 1024)
}

pub fn read_named_7z_entry(path: &PathBuf, name: &str) -> Result<Vec<u8>, String> {
    use sevenz_rust::{Password, SevenZReader};
    let mut reader =
        SevenZReader::open(path, Password::empty()).map_err(|e| format!("7z_open: {e}"))?;
    let wanted = name.replace("\\", "/");
    let mut out: Option<Vec<u8>> = None;
    let mut bad: Option<String> = None;
    reader
        .for_each_entries(|entry, r| {
            if entry.name.replace("\\", "/") == wanted {
                match limited_read(r, 32 * 1024 * 1024) {
                    Ok(b) => {
                        out = Some(b);
                        return Ok(false);
                    }
                    Err(e) => {
                        bad = Some(e);
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        })
        .map_err(|e| format!("7z_read: {e}"))?;
    if let Some(e) = bad {
        return Err(e);
    }
    out.ok_or_else(|| format!("7z_entry_not_found: {name}"))
}

pub fn folder_txt_merged(dir: &PathBuf) -> Result<String, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("read_dir: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("txt"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    let mut out = String::new();
    for p in files {
        let bytes = std::fs::read(&p).map_err(|e| format!("read_txt: {e}"))?;
        out.push_str(&decode_with(&bytes, "utf-8"));
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    Ok(out)
}
