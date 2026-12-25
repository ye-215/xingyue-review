//! Host API：Base64/Hex/URI/数值/摘要/HMAC/AES 分派。

use super::args::{arg_bytes, arg_i64, arg_str, bytes_of_str, decode_with};
use super::cipher::{sym_decrypt_val, sym_encrypt_val};
use super::hash::{b64_decode, b64_encode, hash_bytes, hmac_bytes};
use super::text::{time_format, to_num_chapter};
use serde_json::{json, Value};

const NAMES: &[&str] = &[
    "android_id",
    "base64_decode",
    "base64_decode_bytes",
    "base64_encode",
    "bytes_to_str",
    "digest_base64",
    "digest_hex",
    "encode_uri",
    "hex_decode_bytes",
    "hex_decode_string",
    "hex_encode_string",
    "hmac_base64",
    "hmac_hex",
    "html_format",
    "md5_encode",
    "md5_encode_16",
    "random_uuid",
    "str_to_bytes",
    "sym_decrypt",
    "sym_decrypt_str",
    "sym_encrypt",
    "sym_encrypt_base64",
    "sym_encrypt_hex",
    "sym_encrypt_str",
    "time_format",
    "time_format_utc",
    "to_num_chapter",
];

pub fn dispatch(
    env: &std::rc::Rc<std::cell::RefCell<crate::job::JobState>>,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, String>> {
    if !NAMES.contains(&name) {
        return None;
    }
    Some(run(env, name, args))
}

fn run(
    _env: &std::rc::Rc<std::cell::RefCell<crate::job::JobState>>,
    name: &str,
    args: &[Value],
) -> Result<Value, String> {
    match name {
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
            let txt = crate::html::outer_to_text(&s);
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
        _ => Err(format!("unknown_host_api: {name}")),
    }
}
