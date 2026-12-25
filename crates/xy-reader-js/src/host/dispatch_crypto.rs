//! Host API：旧式加解密与简繁转换分派。

use super::args::{arg_bytes, arg_i64, arg_opt, arg_str, bytes_of_str, jbytes_to_vec};
use super::cipher::{aes_decrypt, aes_encrypt, parse_transformation, AesMode};
use super::hash::{b64_decode, b64_encode};
use super::legacy_cipher::{des_crypt, tdes_crypt};
use aes::cipher::block_padding::{NoPadding, Pkcs7};
use aes::cipher::{BlockDecryptMut, KeyIvInit};
use serde_json::{json, Value};

const NAMES: &[&str] = &[
    "j_base64_decode",
    "legacy_cipher",
    "legacy_crypto",
    "s2t",
    "t2s",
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
    env: &std::rc::Rc<std::cell::RefCell<crate::job::JobState>>,
    name: &str,
    args: &[Value],
) -> Result<Value, String> {
    match name {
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
            Ok(Value::String(crate::t2s::t2s(&s)))
        }
        "s2t" => {
            let s = arg_str(args, 0);
            Ok(Value::String(crate::t2s::s2t(&s)))
        }
        _ => Err(format!("unknown_host_api: {name}")),
    }
}
