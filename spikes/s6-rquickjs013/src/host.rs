use crate::t2s_data;
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;
use xy_net::{HttpClient, HttpRequest};
use xy_rule::html_dom;
use xy_rule::rule;
fn t2s_map() -> &'static HashMap<char, char> {
    static M: OnceLock<HashMap<char, char>> = OnceLock::new();
    M.get_or_init(|| t2s_data::T2S.iter().copied().collect())
}
fn s2t_map() -> &'static HashMap<char, char> {
    static M: OnceLock<HashMap<char, char>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m: HashMap<char, char> = t2s_data::T2S.iter().map(|(t, s)| (*s, *t)).collect();
        for (a, b) in t2s_data::S2T.iter() {
            m.insert(*a, *b);
        }
        m
    })
}
use aes::cipher::block_padding::{NoPadding, Pkcs7};
use aes::cipher::{BlockDecrypt, BlockDecryptMut, BlockEncrypt, BlockEncryptMut, KeyIvInit};
use base64::Engine;
use chrono::{FixedOffset, TimeZone};
use encoding_rs::{Encoding, GB18030};
use regex::Regex;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use xy_rule::state::{self, ContentKind, Env};

fn arg_str(args: &[Value], i: usize) -> String {
    match args.get(i) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

fn arg_i64(args: &[Value], i: usize) -> i64 {
    match args.get(i) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn arg_opt(args: &[Value], i: usize) -> Option<&Value> {
    match args.get(i) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v),
    }
}

fn jbytes_to_vec(v: &Value) -> Vec<u8> {
    match v {
        Value::Array(arr) => arr.iter().map(|x| x.as_i64().unwrap_or(0) as u8).collect(),
        Value::Object(map) => {
            if let Some(Value::Array(arr)) = map.get("__jbytes") {
                arr.iter().map(|x| x.as_i64().unwrap_or(0) as u8).collect()
            } else if let Some(Value::String(s)) = map.get("__jbytes") {
                s.as_bytes().to_vec()
            } else {
                Vec::new()
            }
        }
        Value::String(s) => s.as_bytes().to_vec(),
        _ => Vec::new(),
    }
}

fn arg_bytes(args: &[Value], i: usize) -> Vec<u8> {
    match args.get(i) {
        Some(Value::Array(arr)) => arr.iter().map(|v| v.as_i64().unwrap_or(0) as u8).collect(),
        Some(Value::String(s)) => s.as_bytes().to_vec(),
        _ => Vec::new(),
    }
}

fn encoding_for(label: &str) -> Option<&'static Encoding> {
    let l = label.trim().to_lowercase();
    if l.is_empty() {
        return None;
    }
    if l == "gbk" || l == "gb2312" || l == "gb18030" {
        return Some(GB18030);
    }
    Encoding::for_label(l.as_bytes())
}

fn decode_with(bytes: &[u8], charset: &str) -> String {
    match encoding_for(charset) {
        Some(enc) => {
            let (cow, _, _) = enc.decode(bytes);
            cow.into_owned()
        }
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn bytes_of_str(s: &str, charset: &str) -> Vec<u8> {
    match encoding_for(charset) {
        Some(enc) if enc != encoding_rs::UTF_8 => {
            let (cow, _, _) = enc.encode(s);
            cow.into_owned()
        }
        _ => s.as_bytes().to_vec(),
    }
}

fn merged_headers(env: &Rc<RefCell<Env>>, extra: Option<&Value>) -> Vec<(String, String)> {
    let mut out = env.borrow().headers.clone();
    if let Some(v) = extra {
        for (k, val) in state::parse_header(Some(v)) {
            out.retain(|(ek, _)| !ek.eq_ignore_ascii_case(&k));
            out.push((k, val));
        }
    }
    out
}

fn resolve_in_env(env: &Rc<RefCell<Env>>, url: &str) -> String {
    let base = env.borrow().base_url.clone();
    xy_net::resolve_url(&base, url)
}

struct SimpleResp {
    status: u16,
    url: String,
    text: String,
    headers: Vec<(String, String)>,
    content_type: String,
    #[allow(dead_code)]
    charset: String,
}

fn http_client() -> Result<&'static HttpClient, String> {
    static CLIENT: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    let c = HttpClient::permissive().map_err(|e| e.to_string())?;
    let _ = CLIENT.set(c);
    CLIENT
        .get()
        .ok_or_else(|| "http client init failed".to_string())
}

fn do_http(
    env: &Rc<RefCell<Env>>,
    method: &str,
    url: &str,
    body: Option<Vec<u8>>,
    extra_headers: Option<&Value>,
    charset: Option<&str>,
) -> Result<SimpleResp, String> {
    let full = resolve_in_env(env, url);
    let hdrs = merged_headers(env, extra_headers);
    let mut req = HttpRequest::get(&full);
    req.method = method.to_string();
    req.headers = hdrs;
    req.body = body;
    req.charset_hint = charset.map(|s| s.to_string());
    req.timeout_secs = 20;
    let r = http_client()?.fetch(&req).map_err(|e| e.to_string())?;
    Ok(SimpleResp {
        status: r.status,
        url: r.final_url,
        text: r.text,
        headers: r.headers,
        content_type: r.content_type,
        charset: r.charset,
    })
}

fn body_bytes_from_value(v: Option<&Value>) -> Option<Vec<u8>> {
    match v {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_bytes().to_vec()),
        Some(other) => Some(other.to_string().into_bytes()),
    }
}

fn cache_dir() -> PathBuf {
    let d = std::env::temp_dir().join("xingyue-s2-cache");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn safe_cache_path(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name.contains("..") || name.starts_with('/') {
        return Err(format!("bad_cache_path: {name}"));
    }
    Ok(cache_dir().join(name))
}

const ARCHIVE_MAX_ENTRIES: usize = 2048;
const ARCHIVE_MAX_TOTAL: u64 = 128 * 1024 * 1024;

fn archive_out_dir(path: &PathBuf) -> PathBuf {
    let stem = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("archive");
    cache_dir().join(format!("{stem}_x"))
}

fn limited_read(mut r: impl std::io::Read, max: u64) -> Result<Vec<u8>, String> {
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

fn extract_zip(path: &PathBuf) -> Result<PathBuf, String> {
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

fn extract_7z(path: &PathBuf) -> Result<PathBuf, String> {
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

fn unpack_archive(path: &PathBuf) -> Result<PathBuf, String> {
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

fn read_named_zip_entry(path: &PathBuf, name: &str) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("zip_open: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("zip_parse: {e}"))?;
    let entry = archive
        .by_name(name)
        .map_err(|e| format!("zip_entry_not_found {name}: {e}"))?;
    limited_read(entry, 32 * 1024 * 1024)
}

fn read_named_7z_entry(path: &PathBuf, name: &str) -> Result<Vec<u8>, String> {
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

fn folder_txt_merged(dir: &PathBuf) -> Result<String, String> {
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

fn hash_bytes(algo: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    use md5::Md5;
    use sha1::Sha1;
    use sha2::{Digest, Sha256, Sha512};
    let a = algo.trim().to_lowercase().replace('_', "-");
    match a.as_str() {
        "md5" | "" => {
            let mut h = Md5::new();
            h.update(data);
            Ok(h.finalize().to_vec())
        }
        "sha1" | "sha-1" => {
            let mut h = Sha1::new();
            h.update(data);
            Ok(h.finalize().to_vec())
        }
        "sha256" | "sha-256" => {
            let mut h = Sha256::new();
            h.update(data);
            Ok(h.finalize().to_vec())
        }
        "sha512" | "sha-512" => {
            let mut h = Sha512::new();
            h.update(data);
            Ok(h.finalize().to_vec())
        }
        other => Err(format!("unsupported_digest: {other}")),
    }
}

fn hmac_bytes(algo: &str, key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    use hmac::{Hmac, Mac};
    use sha1::Sha1;
    use sha2::{Sha256, Sha512};
    let a = algo.trim().to_lowercase().replace('_', "-");
    match a.as_str() {
        "hmacmd5" | "md5" => {
            type H = Hmac<md5::Md5>;
            let mut m = H::new_from_slice(key).map_err(|e| format!("hmac_key: {e}"))?;
            m.update(data);
            Ok(m.finalize().into_bytes().to_vec())
        }
        "hmacsha1" | "sha1" | "sha-1" | "" => {
            type H = Hmac<Sha1>;
            let mut m = H::new_from_slice(key).map_err(|e| format!("hmac_key: {e}"))?;
            m.update(data);
            Ok(m.finalize().into_bytes().to_vec())
        }
        "hmacsha256" | "sha256" | "sha-256" => {
            type H = Hmac<Sha256>;
            let mut m = H::new_from_slice(key).map_err(|e| format!("hmac_key: {e}"))?;
            m.update(data);
            Ok(m.finalize().into_bytes().to_vec())
        }
        "hmacsha512" | "sha512" | "sha-512" => {
            type H = Hmac<Sha512>;
            let mut m = H::new_from_slice(key).map_err(|e| format!("hmac_key: {e}"))?;
            m.update(data);
            Ok(m.finalize().into_bytes().to_vec())
        }
        other => Err(format!("unsupported_hmac: {other}")),
    }
}

fn b64_decode(s: &str, url_safe: bool) -> Result<Vec<u8>, String> {
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let engines = if url_safe {
        vec![
            base64::engine::general_purpose::URL_SAFE_NO_PAD,
            base64::engine::general_purpose::URL_SAFE,
        ]
    } else {
        vec![
            base64::engine::general_purpose::STANDARD,
            base64::engine::general_purpose::STANDARD_NO_PAD,
        ]
    };
    // 先补齐 padding 再尝试 STANDARD
    let mut padded = cleaned.clone();
    let rem = padded.len() % 4;
    if rem != 0 {
        padded.push_str(&"=".repeat(4 - rem));
    }
    let e = if url_safe {
        base64::engine::general_purpose::URL_SAFE
    } else {
        base64::engine::general_purpose::STANDARD
    };
    let _ = engines;
    e.decode(padded.as_bytes())
        .map_err(|err| format!("base64_decode: {err}"))
}

fn b64_encode(bytes: &[u8], url_safe: bool) -> String {
    let e = if url_safe {
        base64::engine::general_purpose::URL_SAFE_NO_PAD
    } else {
        base64::engine::general_purpose::STANDARD
    };
    e.encode(bytes)
}

// ---------------- AES (CBC / ECB) ----------------

#[derive(Clone, Copy, PartialEq)]
enum AesMode {
    Cbc,
    Ecb,
}

fn parse_transformation(t: &str) -> Result<(String, AesMode, bool, bool), String> {
    // 返回 (algo, mode, pkcs_padding, no_padding)
    let parts: Vec<&str> = t.trim().split('/').collect();
    let algo = parts.first().unwrap_or(&"AES").to_uppercase();
    let mode_s = parts.get(1).unwrap_or(&"CBC").to_uppercase();
    let pad_s = parts.get(2).unwrap_or(&"PKCS5Padding").to_uppercase();
    let mode = match mode_s.as_str() {
        "CBC" => AesMode::Cbc,
        "ECB" => AesMode::Ecb,
        other => return Err(format!("unsupported_mode: {other}")),
    };
    let pkcs = pad_s.contains("PKCS");
    let nopad = pad_s.contains("NOPADDING") || pad_s.is_empty();
    Ok((algo, mode, pkcs, nopad))
}

macro_rules! cbc_dec {
    ($ty:ty, $key:expr, $iv:expr, $data:expr, $pkcs:expr) => {{
        if $pkcs {
            let mut buf = $data.to_vec();
            let dec = cbc::Decryptor::<$ty>::new_from_slices($key, $iv)
                .map_err(|e| format!("cipher_init: {e}"))?;
            let pt = dec
                .decrypt_padded_mut::<Pkcs7>(&mut buf)
                .map_err(|e| format!("decrypt_padding: {e}"))?;
            Ok(pt.to_vec())
        } else {
            let mut buf = $data.to_vec();
            let dec = cbc::Decryptor::<$ty>::new_from_slices($key, $iv)
                .map_err(|e| format!("cipher_init: {e}"))?;
            let pt = dec
                .decrypt_padded_mut::<NoPadding>(&mut buf)
                .map_err(|e| format!("decrypt_nopad: {e}"))?;
            Ok(pt.to_vec())
        }
    }};
}

macro_rules! cbc_enc {
    ($ty:ty, $key:expr, $iv:expr, $data:expr, $pkcs:expr) => {{
        if $pkcs {
            let mut buf = vec![0u8; $data.len() + 16];
            buf[..$data.len()].copy_from_slice($data);
            let enc = cbc::Encryptor::<$ty>::new_from_slices($key, $iv)
                .map_err(|e| format!("cipher_init: {e}"))?;
            let ct = enc
                .encrypt_padded_mut::<Pkcs7>(&mut buf, $data.len())
                .map_err(|e| format!("encrypt_padding: {e}"))?;
            Ok(ct.to_vec())
        } else {
            if $data.len() % 16 != 0 {
                return Err("encrypt_nopad: data length not multiple of block size".to_string());
            }
            let mut buf = $data.to_vec();
            let enc = cbc::Encryptor::<$ty>::new_from_slices($key, $iv)
                .map_err(|e| format!("cipher_init: {e}"))?;
            let ct = enc
                .encrypt_padded_mut::<NoPadding>(&mut buf, $data.len())
                .map_err(|e| format!("encrypt_padding: {e}"))?;
            Ok(ct.to_vec())
        }
    }};
}

macro_rules! ecb_dec {
    ($ty:ty, $key:expr, $data:expr, $pkcs:expr) => {{
        if $data.len() % 16 != 0 {
            return Err("ecb_decrypt: data length not multiple of block size".to_string());
        }
        let cipher = <$ty as aes::cipher::KeyInit>::new_from_slice($key)
            .map_err(|e| format!("cipher_init: {e}"))?;
        let mut out = Vec::with_capacity($data.len());
        for chunk in $data.chunks(16) {
            let mut block = aes::cipher::generic_array::GenericArray::clone_from_slice(chunk);
            cipher.decrypt_block(&mut block);
            out.extend_from_slice(&block);
        }
        if $pkcs {
            let n = out.last().copied().unwrap_or(0) as usize;
            if n == 0 || n > 16 || n > out.len() {
                return Err("decrypt_padding: bad pkcs7 padding".to_string());
            }
            out.truncate(out.len() - n);
        }
        Ok(out)
    }};
}

macro_rules! ecb_enc {
    ($ty:ty, $key:expr, $data:expr, $pkcs:expr) => {{
        let mut buf = $data.to_vec();
        if $pkcs {
            let n = 16 - (buf.len() % 16);
            buf.extend(std::iter::repeat(n as u8).take(n));
        } else if buf.len() % 16 != 0 {
            return Err("encrypt_nopad: data length not multiple of block size".to_string());
        }
        let cipher = <$ty as aes::cipher::KeyInit>::new_from_slice($key)
            .map_err(|e| format!("cipher_init: {e}"))?;
        let mut out = Vec::with_capacity(buf.len());
        for chunk in buf.chunks(16) {
            let mut block = aes::cipher::generic_array::GenericArray::clone_from_slice(chunk);
            cipher.encrypt_block(&mut block);
            out.extend_from_slice(&block);
        }
        Ok(out)
    }};
}

fn aes_decrypt(
    key: &[u8],
    iv: &[u8],
    data: &[u8],
    mode: AesMode,
    pkcs: bool,
) -> Result<Vec<u8>, String> {
    if data.len() % 16 != 0 {
        return Err(format!(
            "aes_decrypt: data length {} not multiple of 16",
            data.len()
        ));
    }
    match (mode, key.len()) {
        (AesMode::Cbc, 16) => cbc_dec!(aes::Aes128, key, iv, data, pkcs),
        (AesMode::Cbc, 24) => cbc_dec!(aes::Aes192, key, iv, data, pkcs),
        (AesMode::Cbc, 32) => cbc_dec!(aes::Aes256, key, iv, data, pkcs),
        (AesMode::Ecb, 16) => ecb_dec!(aes::Aes128, key, data, pkcs),
        (AesMode::Ecb, 24) => ecb_dec!(aes::Aes192, key, data, pkcs),
        (AesMode::Ecb, 32) => ecb_dec!(aes::Aes256, key, data, pkcs),
        (_, n) => Err(format!("aes_key: unsupported key length {n}")),
    }
}

fn aes_encrypt(
    key: &[u8],
    iv: &[u8],
    data: &[u8],
    mode: AesMode,
    pkcs: bool,
) -> Result<Vec<u8>, String> {
    match (mode, key.len()) {
        (AesMode::Cbc, 16) => cbc_enc!(aes::Aes128, key, iv, data, pkcs),
        (AesMode::Cbc, 24) => cbc_enc!(aes::Aes192, key, iv, data, pkcs),
        (AesMode::Cbc, 32) => cbc_enc!(aes::Aes256, key, iv, data, pkcs),
        (AesMode::Ecb, 16) => ecb_enc!(aes::Aes128, key, data, pkcs),
        (AesMode::Ecb, 24) => ecb_enc!(aes::Aes192, key, data, pkcs),
        (AesMode::Ecb, 32) => ecb_enc!(aes::Aes256, key, data, pkcs),
        (_, n) => Err(format!("aes_key: unsupported key length {n}")),
    }
}

fn sym_decrypt_val(args: &[Value], out_text: bool, charset: Option<&str>) -> Result<Value, String> {
    let trans = arg_str(args, 0);
    let key = arg_bytes(args, 1);
    let iv = arg_bytes(args, 2);
    let (algo, mode, pkcs, _nopad) = parse_transformation(&trans)?;
    if algo != "AES" {
        return Err(format!("unsupported_cipher: {algo} (仅实现 AES)"));
    }
    let data = match args.get(3) {
        Some(Value::Array(_)) => arg_bytes(args, 3),
        Some(Value::String(s)) => b64_decode(s, false)?,
        _ => return Err("decrypt: missing data".to_string()),
    };
    let mut pt = aes_decrypt(&key, &iv, &data, mode, pkcs)?;
    if out_text {
        while pt.last() == Some(&0) {
            pt.pop();
        }
        let cs = charset.filter(|s| !s.is_empty()).unwrap_or("utf-8");
        Ok(Value::String(decode_with(&pt, cs)))
    } else {
        Ok(Value::Array(pt.into_iter().map(|b| json!(b)).collect()))
    }
}

fn sym_encrypt_val(args: &[Value], mode_out: &str) -> Result<Value, String> {
    let trans = arg_str(args, 0);
    let key = arg_bytes(args, 1);
    let iv = arg_bytes(args, 2);
    let (algo, mode, pkcs, _) = parse_transformation(&trans)?;
    if algo != "AES" {
        return Err(format!("unsupported_cipher: {algo} (仅实现 AES)"));
    }
    let charset = arg_str(args, 4);
    let cs = if charset.is_empty() {
        "utf-8"
    } else {
        charset.as_str()
    };
    let data = match args.get(3) {
        Some(Value::Array(_)) => arg_bytes(args, 3),
        Some(Value::String(s)) => {
            if mode_out == "base64" || mode_out == "hex" {
                bytes_of_str(s, cs)
            } else {
                bytes_of_str(s, cs)
            }
        }
        _ => return Err("encrypt: missing data".to_string()),
    };
    let ct = aes_encrypt(&key, &iv, &data, mode, pkcs)?;
    match mode_out {
        "base64" => Ok(Value::String(b64_encode(&ct, false))),
        "hex" => Ok(Value::String(hex::encode(&ct))),
        _ => Ok(Value::Array(ct.into_iter().map(|b| json!(b)).collect())),
    }
}

fn time_format(ts_ms: i64, fmt: &str, offset_hours: i32) -> String {
    let fmt = if fmt.is_empty() {
        "yyyy/MM/dd HH:mm"
    } else {
        fmt
    };
    let off = FixedOffset::east_opt(offset_hours * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    let dt = match off.timestamp_millis_opt(ts_ms) {
        chrono::LocalResult::Single(d) => d,
        _ => return String::new(),
    };
    // 按长度优先替换 token
    let mut out = String::new();
    let mut rest = fmt;
    while !rest.is_empty() {
        let tokens: &[(&str, String)] = &[
            ("yyyy", dt.format("%Y").to_string()),
            ("MM", dt.format("%m").to_string()),
            ("dd", dt.format("%d").to_string()),
            ("HH", dt.format("%H").to_string()),
            ("mm", dt.format("%M").to_string()),
            ("ss", dt.format("%S").to_string()),
        ];
        let mut hit = false;
        for (t, val) in tokens {
            if rest.starts_with(t) {
                out.push_str(val);
                rest = &rest[t.len()..];
                hit = true;
                break;
            }
        }
        if !hit {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

fn to_num_chapter(s: &str) -> i64 {
    let re = Regex::new(r"\d+").unwrap();
    if let Some(m) = re.find(s) {
        if let Ok(n) = m.as_str().parse::<i64>() {
            return n;
        }
    }
    let mut total: i64 = 0;
    let mut section: i64 = 0;
    let mut num: i64 = 0;
    let digit = |c: char| -> Option<i64> {
        Some(match c {
            '零' | '〇' => 0,
            '一' | '壹' => 1,
            '二' | '两' | '贰' => 2,
            '三' | '叁' => 3,
            '四' | '肆' => 4,
            '五' | '伍' => 5,
            '六' | '陆' => 6,
            '七' | '柒' => 7,
            '八' | '捌' => 8,
            '九' | '玖' => 9,
            _ => return None,
        })
    };
    for c in s.chars() {
        if let Some(d) = digit(c) {
            num = d;
        } else if c == '十' || c == '拾' {
            section += if num == 0 { 10 } else { num * 10 };
            num = 0;
        } else if c == '百' || c == '佰' {
            section += num * 100;
            num = 0;
        } else if c == '千' || c == '仟' {
            section += num * 1000;
            num = 0;
        } else if c == '万' || c == '萬' {
            total += (section + num) * 10000;
            section = 0;
            num = 0;
        } else if c.is_ascii_digit() {
            num = num * 10 + (c as i64 - '0' as i64);
        }
    }
    total + section + num
}

fn value_to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn eval_host_string(
    env: &Rc<RefCell<Env>>,
    rule: &str,
    mcontent: Option<&Value>,
    is_url: bool,
) -> Result<String, String> {
    let (content, kind) = if is_url {
        let url = match mcontent {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("get_string(isUrl): missing url".to_string()),
        };
        let r = do_http(env, "GET", &url, None, None, None)?;
        let k = state::detect_kind(&r.text);
        (r.text, k)
    } else {
        match mcontent {
            Some(Value::String(s)) if !s.trim().is_empty() => (s.clone(), state::detect_kind(s)),
            Some(v @ Value::Object(_)) | Some(v @ Value::Array(_)) => {
                (v.to_string(), ContentKind::Json)
            }
            _ => {
                let g = env.borrow();
                (g.content.clone(), g.content_kind)
            }
        }
    };
    let base = env.borrow().base_url.clone();
    rule::eval_string(env, rule, &content, kind, &base)
}

fn eval_host_list(env: &Rc<RefCell<Env>>, rule: &str) -> Result<Vec<rule::Item>, String> {
    let (content, kind, base) = {
        let g = env.borrow();
        (g.content.clone(), g.content_kind, g.base_url.clone())
    };
    rule::eval_list(env, rule, &content, kind, &base)
}

const UNSUPPORTED_APIS: &[&str] = &[
    "createAsymmetricCrypto",
    "createSign",
    "queryTTF",
    "queryBase64TTF",
    "replaceFont",
    "t2s",
    "s2t",
    "unrar_file",
    "get_rar_string_content",
    "get_rar_byte_array_content",
];

fn tdes_key24(key: &[u8]) -> Vec<u8> {
    let mut k = key.to_vec();
    if k.len() > 24 {
        k.truncate(24);
    }
    if k.is_empty() {
        return k;
    }
    while k.len() < 24 {
        let n = k.len();
        k.push(key[n % key.len()]);
    }
    k
}
fn tdes_crypt(
    key: &[u8],
    iv: &[u8],
    data: &[u8],
    mode: AesMode,
    pkcs: bool,
    encrypt: bool,
) -> Result<Vec<u8>, String> {
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut};
    let k = tdes_key24(key);
    let ivv = if iv.is_empty() {
        vec![0u8; 8]
    } else {
        iv.to_vec()
    };
    let mut buf = data.to_vec();
    match (mode, encrypt) {
        (AesMode::Cbc, true) => {
            let mut out = vec![0u8; data.len() + 16];
            out[..data.len()].copy_from_slice(data);
            let enc = cbc::Encryptor::<des::TdesEde3>::new_from_slices(&k, &ivv)
                .map_err(|e| e.to_string())?;
            let ct = if pkcs {
                enc.encrypt_padded_mut::<Pkcs7>(&mut out, data.len())
                    .map_err(|e| e.to_string())?
                    .to_vec()
            } else {
                enc.encrypt_padded_mut::<NoPadding>(&mut out, data.len())
                    .map_err(|e| e.to_string())?
                    .to_vec()
            };
            Ok(ct)
        }
        (AesMode::Cbc, false) => {
            let dec = cbc::Decryptor::<des::TdesEde3>::new_from_slices(&k, &ivv)
                .map_err(|e| e.to_string())?;
            let mut pt = if pkcs {
                dec.decrypt_padded_mut::<Pkcs7>(&mut buf)
                    .map_err(|e| e.to_string())?
                    .to_vec()
            } else {
                dec.decrypt_padded_mut::<NoPadding>(&mut buf)
                    .map_err(|e| e.to_string())?
                    .to_vec()
            };
            while pt.last() == Some(&0) {
                pt.pop();
            }
            Ok(pt)
        }
        (AesMode::Ecb, true) => ecb_enc!(des::TdesEde3, &k, &buf, pkcs),
        (AesMode::Ecb, false) => ecb_dec!(des::TdesEde3, &k, &buf, pkcs),
    }
}
fn des_crypt(
    key: &[u8],
    iv: &[u8],
    data: &[u8],
    mode: AesMode,
    pkcs: bool,
    encrypt: bool,
) -> Result<Vec<u8>, String> {
    let mut k = key.to_vec();
    if k.is_empty() {
        return Err("des_key_empty".into());
    }
    if k.len() > 8 {
        k.truncate(8);
    }
    while k.len() < 8 {
        let n = k.len();
        k.push(key[n % key.len()]);
    }
    let ivv = if iv.is_empty() {
        vec![0u8; 8]
    } else {
        iv.to_vec()
    };
    let mut buf = data.to_vec();
    match (mode, encrypt) {
        (AesMode::Cbc, true) => {
            let mut out = vec![0u8; data.len() + 16];
            out[..data.len()].copy_from_slice(data);
            let enc =
                cbc::Encryptor::<des::Des>::new_from_slices(&k, &ivv).map_err(|e| e.to_string())?;
            let ct = if pkcs {
                enc.encrypt_padded_mut::<Pkcs7>(&mut out, data.len())
                    .map_err(|e| e.to_string())?
                    .to_vec()
            } else {
                enc.encrypt_padded_mut::<NoPadding>(&mut out, data.len())
                    .map_err(|e| e.to_string())?
                    .to_vec()
            };
            Ok(ct)
        }
        (AesMode::Cbc, false) => {
            let dec =
                cbc::Decryptor::<des::Des>::new_from_slices(&k, &ivv).map_err(|e| e.to_string())?;
            let mut pt = if pkcs {
                dec.decrypt_padded_mut::<Pkcs7>(&mut buf)
                    .map_err(|e| e.to_string())?
                    .to_vec()
            } else {
                dec.decrypt_padded_mut::<NoPadding>(&mut buf)
                    .map_err(|e| e.to_string())?
                    .to_vec()
            };
            while pt.last() == Some(&0) {
                pt.pop();
            }
            Ok(pt)
        }
        (AesMode::Ecb, _) => Err("des_ecb_unsupported".into()),
    }
}

pub fn call(env: &Rc<RefCell<Env>>, name: &str, args: &[Value]) -> Result<Value, String> {
    match name {
        "ajax" => {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "GET", &url, None, h, None)?;
            Ok(Value::String(r.text))
        }
        "ajax_all" => {
            let mut out = Vec::new();
            if let Some(Value::Array(arr)) = args.first() {
                let h = arg_opt(args, 1);
                for u in arr {
                    let url = value_to_js_string(u);
                    match do_http(env, "GET", &url, None, h, None) {
                        Ok(r) => out.push(Value::String(r.text)),
                        Err(e) => out.push(Value::String(format!("ERROR: {e}"))),
                    }
                }
            }
            Ok(Value::Array(out))
        }
        "connect" => {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "GET", &url, None, h, None)?;
            let mut headers = serde_json::Map::new();
            for (k, v) in &r.headers {
                headers.insert(k.to_lowercase(), Value::String(v.clone()));
            }
            Ok(json!({
                "code": r.status,
                "url": r.url,
                "body": r.text,
                "headers": Value::Object(headers),
                "contentType": r.content_type,
            }))
        }
        "get" => {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let r = do_http(env, "GET", &url, None, h, None)?;
            Ok(Value::String(r.text))
        }
        "head" => {
            let url = arg_str(args, 0);
            let h = arg_opt(args, 1);
            let merged = merged_headers(env, h);
            let full = resolve_in_env(env, &url);
            let mut req = HttpRequest::get(&full);
            req.method = "HEAD".to_string();
            req.headers = merged;
            req.timeout_secs = 15;
            match http_client()?.fetch(&req) {
                Ok(resp) => {
                    let mut headers = serde_json::Map::new();
                    for (k, v) in &resp.headers {
                        headers.insert(k.to_lowercase(), Value::String(v.clone()));
                    }
                    Ok(
                        json!({"code": resp.status, "url": resp.final_url, "headers": Value::Object(headers)}),
                    )
                }
                Err(e) => Err(format!("head_error: {e}")),
            }
        }
        "post" => {
            let url = arg_str(args, 0);
            let body = body_bytes_from_value(arg_opt(args, 1));
            let h = arg_opt(args, 2);
            let r = do_http(env, "POST", &url, body, h, None)?;
            Ok(Value::String(r.text))
        }
        "put" => {
            let k = arg_str(args, 0);
            let v = args.get(1).cloned().unwrap_or(Value::Null);
            let vs = value_to_js_string(&v);
            env.borrow_mut().vars.insert(k, vs);
            Ok(v)
        }
        "var_get" => {
            let k = arg_str(args, 0);
            let g = env.borrow();
            if k == "bookName" {
                let n = g
                    .book
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !n.is_empty() {
                    return Ok(Value::String(n));
                }
            }
            Ok(Value::String(g.vars.get(&k).cloned().unwrap_or_default()))
        }
        "cache_get" => Ok(Value::String(
            env.borrow()
                .cache
                .get(&arg_str(args, 0))
                .cloned()
                .unwrap_or_default(),
        )),
        "cache_put" => {
            let k = arg_str(args, 0);
            let v = value_to_js_string(args.get(1).unwrap_or(&Value::Null));
            env.borrow_mut().cache.insert(k, v.clone());
            Ok(Value::String(v))
        }
        "cache_delete" => {
            env.borrow_mut().cache.remove(&arg_str(args, 0));
            Ok(Value::Null)
        }
        "get_cookie" => {
            let url = arg_str(args, 0);
            // 最小实现：只用 source 的 header 里显式 Cookie，不做登录/CookieJar
            let mut found = String::new();
            for (k, v) in &env.borrow().headers {
                if k.eq_ignore_ascii_case("cookie") {
                    found = v.clone();
                }
            }
            let _ = url;
            Ok(Value::String(found))
        }
        "cookie_remove" => Ok(Value::Null),
        "jsoup_select" => {
            let html = arg_str(args, 0);
            let css = arg_str(args, 1);
            let base = arg_str(args, 2);
            let v = html_dom::jsoup_select(&html, &css, &base)?;
            Ok(Value::String(
                serde_json::to_string(&v).unwrap_or_else(|_| "[]".to_string()),
            ))
        }
        "jsoup_text" => Ok(Value::String(html_dom::jsoup_text(&arg_str(args, 0)))),
        "jsoup_attr" => Ok(Value::String(html_dom::jsoup_attr(
            &arg_str(args, 0),
            &arg_str(args, 1),
            &arg_str(args, 2),
        ))),
        "webview_ua" => Ok(Value::String(xy_net::DEFAULT_UA.to_string())),
        "base64_decode" => {
            let s = arg_str(args, 0);
            let flags = arg_i64(args, 1);
            let url_safe = (flags & 8) != 0;
            let bytes = b64_decode(&s, url_safe)?;
            let cs = arg_str(args, 1);
            let cs2 = if cs.is_empty() || cs.chars().all(|c| c.is_ascii_digit() || c == '-') {
                "utf-8".to_string()
            } else {
                cs
            };
            Ok(Value::String(decode_with(&bytes, &cs2)))
        }
        "base64_decode_bytes" => {
            let s = arg_str(args, 0);
            let flags = arg_i64(args, 1);
            let url_safe = (flags & 8) != 0;
            let bytes = b64_decode(&s, url_safe)?;
            Ok(Value::Array(bytes.into_iter().map(|b| json!(b)).collect()))
        }
        "base64_encode" => {
            let flags = arg_i64(args, 1);
            let url_safe = (flags & 8) != 0;
            let bytes = match args.first() {
                Some(Value::Array(_)) => arg_bytes(args, 0),
                _ => arg_str(args, 0).into_bytes(),
            };
            Ok(Value::String(b64_encode(&bytes, url_safe)))
        }
        "hex_decode_bytes" => {
            let s = arg_str(args, 0);
            let b = hex::decode(s.trim()).map_err(|e| format!("hex_decode: {e}"))?;
            Ok(Value::Array(b.into_iter().map(|x| json!(x)).collect()))
        }
        "hex_decode_string" => {
            let s = arg_str(args, 0);
            let cs = arg_str(args, 1);
            let b = hex::decode(s.trim()).map_err(|e| format!("hex_decode: {e}"))?;
            let cs = if cs.is_empty() { "utf-8" } else { cs.as_str() };
            Ok(Value::String(decode_with(&b, cs)))
        }
        "hex_encode_string" => {
            let b = arg_bytes(args, 0);
            Ok(Value::String(hex::encode(b)))
        }
        "str_to_bytes" => {
            let s = arg_str(args, 0);
            let cs = arg_str(args, 1);
            let cs = if cs.is_empty() { "utf-8" } else { cs.as_str() };
            let b = bytes_of_str(&s, cs);
            Ok(Value::Array(b.into_iter().map(|x| json!(x)).collect()))
        }
        "bytes_to_str" => {
            let b = arg_bytes(args, 0);
            let cs = arg_str(args, 1);
            let cs = if cs.is_empty() { "utf-8" } else { cs.as_str() };
            Ok(Value::String(decode_with(&b, cs)))
        }
        "encode_uri" => {
            let s = arg_str(args, 0);
            let cs = arg_str(args, 1);
            let cs = if cs.is_empty() { "utf-8" } else { cs.as_str() };
            let bytes = bytes_of_str(&s, cs);
            // Java URLEncoder 风格：空格→+，保留 A-Za-z0-9 - _ . *
            let mut out = String::new();
            for b in bytes {
                let c = b as char;
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '*' {
                    out.push(c);
                } else if b == b' ' {
                    out.push('+');
                } else {
                    out.push_str(&format!("%{:02X}", b));
                }
            }
            Ok(Value::String(out))
        }
        "html_format" => {
            let s = arg_str(args, 0);
            let txt = html_dom::outer_to_text(&s);
            Ok(Value::String(txt))
        }
        "time_format" => {
            let ts = arg_i64(args, 0);
            let fmt = arg_str(args, 1);
            Ok(Value::String(time_format(ts, &fmt, 8)))
        }
        "time_format_utc" => {
            let ts = arg_i64(args, 0);
            let fmt = arg_str(args, 1);
            let sh = arg_i64(args, 2) as i32;
            Ok(Value::String(time_format(ts, &fmt, sh)))
        }
        "to_num_chapter" => Ok(json!(to_num_chapter(&arg_str(args, 0)))),
        "random_uuid" => Ok(Value::String(uuid::Uuid::new_v4().to_string())),
        "android_id" => Ok(Value::String("xingyue-s2-android-id".to_string())),
        "md5_encode" => {
            let h = hash_bytes("md5", arg_str(args, 0).as_bytes())?;
            Ok(Value::String(hex::encode(h)))
        }
        "md5_encode_16" => {
            let h = hash_bytes("md5", arg_str(args, 0).as_bytes())?;
            let full = hex::encode(h);
            Ok(Value::String(full[8..24].to_string()))
        }
        "digest_hex" => {
            let data = match args.first() {
                Some(Value::Array(_)) => arg_bytes(args, 0),
                _ => arg_str(args, 0).into_bytes(),
            };
            let algo = arg_str(args, 1);
            let h = hash_bytes(&algo, &data)?;
            Ok(Value::String(hex::encode(h)))
        }
        "digest_base64" => {
            let data = match args.first() {
                Some(Value::Array(_)) => arg_bytes(args, 0),
                _ => arg_str(args, 0).into_bytes(),
            };
            let algo = arg_str(args, 1);
            let h = hash_bytes(&algo, &data)?;
            Ok(Value::String(b64_encode(&h, false)))
        }
        "hmac_hex" => {
            let data = match args.first() {
                Some(Value::Array(_)) => arg_bytes(args, 0),
                _ => arg_str(args, 0).into_bytes(),
            };
            let algo = arg_str(args, 1);
            let key = arg_str(args, 2);
            let h = hmac_bytes(&algo, key.as_bytes(), &data)?;
            Ok(Value::String(hex::encode(h)))
        }
        "hmac_base64" => {
            let data = match args.first() {
                Some(Value::Array(_)) => arg_bytes(args, 0),
                _ => arg_str(args, 0).into_bytes(),
            };
            let algo = arg_str(args, 1);
            let key = arg_str(args, 2);
            let h = hmac_bytes(&algo, key.as_bytes(), &data)?;
            Ok(Value::String(b64_encode(&h, false)))
        }
        "sym_decrypt" => sym_decrypt_val(args, false, None),
        "sym_decrypt_str" => {
            let cs = arg_str(args, 4);
            sym_decrypt_val(
                args,
                true,
                if cs.is_empty() {
                    None
                } else {
                    Some(cs.as_str())
                },
            )
        }
        "sym_encrypt" => sym_encrypt_val(args, "bytes"),
        "sym_encrypt_str" => sym_encrypt_val(args, "bytes"),
        "sym_encrypt_base64" => sym_encrypt_val(args, "base64"),
        "sym_encrypt_hex" => sym_encrypt_val(args, "hex"),
        "j_base64_decode" => {
            let s = arg_str(args, 0);
            let b = b64_decode(&s, false)?;
            Ok(Value::Array(
                b.into_iter().map(|x| json!(((x as i8) as i64))).collect(),
            ))
        }
        "legacy_cipher" => {
            let trans = arg_str(args, 0);
            let mode = arg_i64(args, 1);
            let key = arg_opt(args, 2).map(jbytes_to_vec).unwrap_or_default();
            let iv = arg_opt(args, 3).map(jbytes_to_vec).unwrap_or_default();
            let data = arg_opt(args, 4).map(jbytes_to_vec).unwrap_or_default();
            let (algo, aes_mode, pkcs, _) = parse_transformation(&trans)?;
            let is_encrypt = mode == 1;
            if algo == "DESEDE" || algo == "DESEDE3" || algo == "TRIPLEDES" {
                if is_encrypt {
                    return Err("legacy_cipher: DESede 加密未实现（仅解密）".to_string());
                }
                if key.len() != 24 {
                    return Err(format!("desede_key: 需要 24 字节密钥，实际 {}", key.len()));
                }
                if data.len() % 8 != 0 {
                    return Err(format!(
                        "desede_decrypt: 数据长度 {} 不是 8 的倍数",
                        data.len()
                    ));
                }
                if aes_mode != AesMode::Cbc {
                    return Err("desede_decrypt: 仅实现 CBC".to_string());
                }
                let mut buf = data.clone();
                let dec = cbc::Decryptor::<des::TdesEde3>::new_from_slices(&key, &iv)
                    .map_err(|e| format!("desede_init: {e}"))?;
                let pt = if pkcs {
                    dec.decrypt_padded_mut::<Pkcs7>(&mut buf)
                        .map_err(|e| format!("desede_padding: {e}"))?
                        .to_vec()
                } else {
                    dec.decrypt_padded_mut::<NoPadding>(&mut buf)
                        .map_err(|e| format!("desede_nopad: {e}"))?
                        .to_vec()
                };
                let mut pt = pt;
                while pt.last() == Some(&0) {
                    pt.pop();
                }
                Ok(Value::String(String::from_utf8_lossy(&pt).into_owned()))
            } else if algo == "AES" {
                let pt = if is_encrypt {
                    aes_encrypt(&key, &iv, &data, aes_mode, pkcs)?
                } else {
                    aes_decrypt(&key, &iv, &data, aes_mode, pkcs)?
                };
                if is_encrypt {
                    Ok(json!(pt
                        .into_iter()
                        .map(|b| (b as i8) as i64)
                        .collect::<Vec<_>>()))
                } else {
                    let mut p = pt;
                    while p.last() == Some(&0) {
                        p.pop();
                    }
                    Ok(Value::String(String::from_utf8_lossy(&p).into_owned()))
                }
            } else {
                Err(format!("legacy_cipher: 不支持的算法 {algo}"))
            }
        }
        "legacy_crypto" => {
            let op = arg_str(args, 0);
            let rest = if args.len() > 1 { &args[1..] } else { &[] };
            match op.as_str() {
                "aesBase64DecodeToString" | "aesDecodeToString" => {
                    let trans = arg_str(rest, 2);
                    let iv = arg_str(rest, 3);
                    let data = b64_decode(&arg_str(rest, 0), false)?;
                    let key = arg_bytes(rest, 1);
                    let (algo, mode, pkcs, _) = parse_transformation(&trans)?;
                    if algo != "AES" {
                        return Err(format!("unsupported_cipher: {algo}"));
                    }
                    let mut pt = aes_decrypt(&key, iv.as_bytes(), &data, mode, pkcs)?;
                    while pt.last() == Some(&0) {
                        pt.pop();
                    }
                    Ok(Value::String(String::from_utf8_lossy(&pt).into_owned()))
                }
                "aesBase64DecodeToByteArray" => {
                    let trans = arg_str(rest, 2);
                    let iv = arg_str(rest, 3);
                    let data = b64_decode(&arg_str(rest, 0), false)?;
                    let key = arg_bytes(rest, 1);
                    let (algo, mode, pkcs, _) = parse_transformation(&trans)?;
                    if algo != "AES" {
                        return Err(format!("unsupported_cipher: {algo}"));
                    }
                    let pt = aes_decrypt(&key, iv.as_bytes(), &data, mode, pkcs)?;
                    Ok(Value::Array(pt.into_iter().map(|b| json!(b)).collect()))
                }
                "tripleDESEncodeBase64Str" | "tripleDESEncodeArgsBase64Str" => {
                    let data = bytes_of_str(&arg_str(rest, 0), "utf-8");
                    let key = arg_bytes(rest, 1);
                    let mode_s = arg_str(rest, 2);
                    let pad_s = arg_str(rest, 3);
                    let iv = arg_str(rest, 4);
                    let (_, mode, pkcs, _) = parse_transformation(&format!(
                        "DESede/{}/{}",
                        if mode_s.is_empty() {
                            "CBC".to_string()
                        } else {
                            mode_s
                        },
                        if pad_s.is_empty() {
                            "PKCS5Padding".to_string()
                        } else {
                            pad_s
                        }
                    ))?;
                    let ct = tdes_crypt(&key, iv.as_bytes(), &data, mode, pkcs, true)?;
                    Ok(Value::String(b64_encode(&ct, false)))
                }
                "tripleDESDecodeStr" | "tripleDESDecodeArgsBase64Str" => {
                    let raw = arg_str(rest, 0);
                    let key = arg_bytes(rest, 1);
                    let mode_s = arg_str(rest, 2);
                    let pad_s = arg_str(rest, 3);
                    let iv = arg_str(rest, 4);
                    let (_, mode, pkcs, _) = parse_transformation(&format!(
                        "DESede/{}/{}",
                        if mode_s.is_empty() {
                            "CBC".to_string()
                        } else {
                            mode_s
                        },
                        if pad_s.is_empty() {
                            "PKCS5Padding".to_string()
                        } else {
                            pad_s
                        }
                    ))?;
                    let data = b64_decode(&raw, false)?;
                    let pt = tdes_crypt(&key, iv.as_bytes(), &data, mode, pkcs, false)?;
                    Ok(Value::String(String::from_utf8_lossy(&pt).into_owned()))
                }
                "desEncodeToString" | "desEncodeToBase64String" => {
                    let data = bytes_of_str(&arg_str(rest, 0), "utf-8");
                    let key = arg_bytes(rest, 1);
                    let mode_s = arg_str(rest, 2);
                    let pad_s = arg_str(rest, 3);
                    let iv = arg_str(rest, 4);
                    let (_, mode, pkcs, _) = parse_transformation(&format!(
                        "DES/{}/{}",
                        if mode_s.is_empty() {
                            "CBC".to_string()
                        } else {
                            mode_s
                        },
                        if pad_s.is_empty() {
                            "PKCS5Padding".to_string()
                        } else {
                            pad_s
                        }
                    ))?;
                    let ct = des_crypt(&key, iv.as_bytes(), &data, mode, pkcs, true)?;
                    if op.contains("Base64") {
                        Ok(Value::String(b64_encode(&ct, false)))
                    } else {
                        Ok(Value::String(String::from_utf8_lossy(&ct).into_owned()))
                    }
                }
                "desDecodeToString" | "desBase64DecodeToString" => {
                    let raw = arg_str(rest, 0);
                    let key = arg_bytes(rest, 1);
                    let mode_s = arg_str(rest, 2);
                    let pad_s = arg_str(rest, 3);
                    let iv = arg_str(rest, 4);
                    let (_, mode, pkcs, _) = parse_transformation(&format!(
                        "DES/{}/{}",
                        if mode_s.is_empty() {
                            "CBC".to_string()
                        } else {
                            mode_s
                        },
                        if pad_s.is_empty() {
                            "PKCS5Padding".to_string()
                        } else {
                            pad_s
                        }
                    ))?;
                    let data = b64_decode(&raw, false)?;
                    let pt = des_crypt(&key, iv.as_bytes(), &data, mode, pkcs, false)?;
                    Ok(Value::String(String::from_utf8_lossy(&pt).into_owned()))
                }
                "aesEncodeToBase64String" | "aesEncodeToString" | "aesEncodeArgsBase64Str" => {
                    let data = bytes_of_str(&arg_str(rest, 0), "utf-8");
                    let key = arg_bytes(rest, 1);
                    let mode_s = arg_str(rest, 2);
                    let pad_s = arg_str(rest, 3);
                    let iv = arg_str(rest, 4);
                    let (_, mode, pkcs, _) = parse_transformation(&format!(
                        "AES/{}/{}",
                        if mode_s.is_empty() {
                            "CBC".to_string()
                        } else {
                            mode_s
                        },
                        if pad_s.is_empty() {
                            "PKCS5Padding".to_string()
                        } else {
                            pad_s
                        }
                    ))?;
                    let ct = aes_encrypt(&key, iv.as_bytes(), &data, mode, pkcs)?;
                    if op.contains("Base64") {
                        Ok(Value::String(b64_encode(&ct, false)))
                    } else {
                        Ok(Value::String(String::from_utf8_lossy(&ct).into_owned()))
                    }
                }
                other => {
                    env.borrow_mut().note_missing(&format!("java.{other}"));
                    Err(format!(
                        "unsupported_api: java.{other} (DES/3DES/旧式 AES 未实现)"
                    ))
                }
            }
        }
        "t2s" => {
            let s = arg_str(args, 0);
            let m = t2s_map();
            Ok(Value::String(
                s.chars().map(|c| *m.get(&c).unwrap_or(&c)).collect(),
            ))
        }
        "s2t" => {
            let s = arg_str(args, 0);
            let m = s2t_map();
            Ok(Value::String(
                s.chars().map(|c| *m.get(&c).unwrap_or(&c)).collect(),
            ))
        }
        "get_string" => {
            let rule = arg_str(args, 0);
            let mcontent = arg_opt(args, 1);
            let is_url = matches!(args.get(2), Some(Value::Bool(true)));
            let s = eval_host_string(env, &rule, mcontent, is_url)?;
            Ok(Value::String(s))
        }
        "get_string_list" => {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            let mut out = Vec::new();
            for it in items {
                out.push(Value::String(match it {
                    rule::Item::Html(h) => html_dom::outer_to_text(&h),
                    rule::Item::Json(v) => state::value_to_string(&v),
                }));
            }
            Ok(Value::Array(out))
        }
        "get_elements" => {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            let mut arr = Vec::new();
            for it in items {
                match it {
                    rule::Item::Html(h) => {
                        let text = html_dom::outer_to_text(&h);
                        arr.push(json!({"text": text, "html": h, "outer": h, "attrs": {}}));
                    }
                    rule::Item::Json(v) => {
                        let text = state::value_to_string(&v);
                        let html = v.to_string();
                        arr.push(json!({"text": text, "html": html, "outer": html, "attrs": {}}));
                    }
                }
            }
            Ok(Value::Array(arr))
        }
        "get_element" => {
            let rule = arg_str(args, 0);
            let items = eval_host_list(env, &rule)?;
            match items.into_iter().next() {
                None => Ok(Value::Null),
                Some(rule::Item::Html(h)) => {
                    let text = html_dom::outer_to_text(&h);
                    Ok(json!({"text": text, "html": h, "outer": h, "attrs": {}}))
                }
                Some(rule::Item::Json(v)) => {
                    let text = state::value_to_string(&v);
                    let html = v.to_string();
                    Ok(json!({"text": text, "html": html, "outer": html, "attrs": {}}))
                }
            }
        }
        "set_content" => {
            let c = arg_str(args, 0);
            let kind = state::detect_kind(&c);
            let base_arg = arg_str(args, 1);
            let mut e = env.borrow_mut();
            e.content = c.clone();
            e.content_kind = kind;
            if !base_arg.is_empty() {
                e.base_url = xy_net::resolve_url(&e.base_url, &base_arg);
            }
            Ok(Value::String(c))
        }
        "refresh_toc_url" => {
            env.borrow_mut().refresh_toc = true;
            Ok(Value::Null)
        }
        "log" | "toast" | "long_toast" => {
            let msg = arg_str(args, 0);
            env.borrow_mut().logs.push(format!("{name}: {msg}"));
            Ok(Value::String(msg))
        }
        "to_url" => {
            let u = arg_str(args, 0);
            let base = arg_str(args, 1);
            let base = if base.is_empty() {
                env.borrow().base_url.clone()
            } else {
                base
            };
            Ok(Value::String(xy_net::resolve_url(&base, &u)))
        }
        // ---- B 档：缓存/文件（沙箱） ----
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
        other => {
            // 其他已知/未知 API：记录并报错，便于 S2-E 归因
            env.borrow_mut().note_missing(&format!("java.{other}"));
            if UNSUPPORTED_APIS.contains(&other) {
                Err(format!("unsupported_api: java.{other}"))
            } else {
                Err(format!("unknown_host_api: {other}"))
            }
        }
    }
}
