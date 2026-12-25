//! Host API：缓存/文件/归档（B 档沙箱）与 WebView 不支持项。

use std::rc::Rc;

use serde_json::{json, Value};

use super::archive::{
    cache_dir, folder_txt_merged, read_named_7z_entry, read_named_zip_entry, safe_cache_path,
    unpack_archive,
};
use super::args::{arg_str, decode_with};
use super::dispatch_state::do_http;
use super::hash::hash_bytes;
use crate::job::JobState;

const NAMES: &[&str] = &[
    "cache_file",
    "download_file",
    "get_file",
    "read_file",
    "delete_file",
    "import_script",
    "unzip_file",
    "un7z_file",
    "unarchive_file",
    "get_zip_string_content",
    "get_zip_byte_array_content",
    "get_7z_string_content",
    "get_7z_byte_array_content",
    "get_txt_in_folder",
    "webview_start_browser",
    "webview_start_browser_await",
    "webview_load",
    "webview_get_source",
    "webview_get_override_url",
    "webview_verification_code",
    "webview_open_url",
    "unsupported",
];

pub fn dispatch(
    env: &Rc<std::cell::RefCell<JobState>>,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, String>> {
    if !NAMES.contains(&name) {
        return None;
    }
    Some(run(env, name, args))
}

fn run(
    env: &Rc<std::cell::RefCell<JobState>>,
    name: &str,
    args: &[Value],
) -> Result<Value, String> {
    match name {
        "cache_file" => {
            let url = arg_str(args, 0);
            let fname = format!(
                "{}.txt",
                hex::encode(&hash_bytes("md5", url.as_bytes())?[..8])
            );
            let path = cache_dir().join(&fname);
            if let Ok(s) = std::fs::read_to_string(&path) {
                if !s.is_empty() {
                    return Ok(Value::String(s));
                }
            }
            let r = do_http(env, "GET", &url, None, None, None)?;
            let _ = std::fs::write(&path, r.text.as_bytes());
            Ok(Value::String(r.text))
        }
        "download_file" => {
            let url = arg_str(args, 0);
            let r = do_http(env, "GET", &url, None, None, None)?;
            let ext = if url.contains(".zip") { "zip" } else { "txt" };
            let fname = format!(
                "{}.{ext}",
                hex::encode(&hash_bytes("md5", url.as_bytes())?[..8])
            );
            let path = cache_dir().join(&fname);
            std::fs::write(&path, r.text.as_bytes()).map_err(|e| format!("write_cache: {e}"))?;
            Ok(Value::String(fname))
        }
        "get_file" | "read_file" => {
            let p = arg_str(args, 0);
            let path = safe_cache_path(&p)?;
            let bytes = std::fs::read(&path).map_err(|e| format!("read_file {p}: {e}"))?;
            let cs = arg_str(args, 1);
            let cs = if cs.is_empty() {
                "utf-8".to_string()
            } else {
                cs
            };
            Ok(Value::String(decode_with(&bytes, &cs)))
        }
        "delete_file" => {
            let p = arg_str(args, 0);
            let path = safe_cache_path(&p)?;
            let _ = std::fs::remove_file(path);
            Ok(json!(true))
        }
        "import_script" => {
            let p = arg_str(args, 0);
            if p.starts_with("http://") || p.starts_with("https://") {
                let r = do_http(env, "GET", &p, None, None, None)?;
                return Ok(Value::String(r.text));
            }
            let path = safe_cache_path(&p)?;
            let bytes = std::fs::read(&path).map_err(|e| format!("import_script {p}: {e}"))?;
            Ok(Value::String(String::from_utf8_lossy(&bytes).into_owned()))
        }
        "unzip_file" | "un7z_file" | "unarchive_file" => {
            let p = arg_str(args, 0);
            let path = safe_cache_path(&p)?;
            if !path.exists() {
                return Err(format!("archive_not_found: {p}"));
            }
            let out = unpack_archive(&path)?;
            let dir_name = out
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            Ok(Value::String(dir_name))
        }
        "get_zip_string_content" => {
            let p = arg_str(args, 0);
            let name = arg_str(args, 1);
            let path = safe_cache_path(&p)?;
            let bytes = read_named_zip_entry(&path, &name)?;
            Ok(Value::String(decode_with(&bytes, "utf-8")))
        }
        "get_zip_byte_array_content" => {
            let p = arg_str(args, 0);
            let name = arg_str(args, 1);
            let path = safe_cache_path(&p)?;
            let bytes = read_named_zip_entry(&path, &name)?;
            Ok(json!(bytes))
        }
        "get_7z_string_content" => {
            let p = arg_str(args, 0);
            let name = arg_str(args, 1);
            let path = safe_cache_path(&p)?;
            let bytes = read_named_7z_entry(&path, &name)?;
            Ok(Value::String(decode_with(&bytes, "utf-8")))
        }
        "get_7z_byte_array_content" => {
            let p = arg_str(args, 0);
            let name = arg_str(args, 1);
            let path = safe_cache_path(&p)?;
            let bytes = read_named_7z_entry(&path, &name)?;
            Ok(json!(bytes))
        }
        "get_txt_in_folder" => {
            let p = arg_str(args, 0);
            let path = safe_cache_path(&p)?;
            let dir = if path.is_dir() {
                path
            } else {
                cache_dir().join(&p)
            };
            let text = folder_txt_merged(&dir)?;
            Ok(Value::String(text))
        }
        "webview_start_browser"
        | "webview_start_browser_await"
        | "webview_load"
        | "webview_get_source"
        | "webview_get_override_url"
        | "webview_verification_code"
        | "webview_open_url" => {
            let u = arg_str(args, 0);
            env.borrow_mut().webview_calls.push(format!("{name}({u})"));
            env.borrow_mut().note_missing(&format!("java.{name}"));
            Err(format!(
                "webview_unavailable: {name} 需要 WebView 通道（桌面 S2 不提供）"
            ))
        }
        "unsupported" => {
            let api = arg_str(args, 0);
            env.borrow_mut().note_missing(&format!("java.{api}"));
            Err(format!("unsupported_api: java.{api}"))
        }

        _ => Err(format!("unknown_host_api: {name}")),
    }
}
