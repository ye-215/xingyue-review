//! AES 对称加解密（旧 `xy-js/src/host.rs` 迁移）。

use super::args::{arg_bytes, arg_str, bytes_of_str, decode_with};
use super::hash::{b64_decode, b64_encode};
use aes::cipher::block_padding::{NoPadding, Pkcs7};
use aes::cipher::{BlockDecrypt, BlockDecryptMut, BlockEncrypt, BlockEncryptMut, KeyIvInit};
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq)]
pub enum AesMode {
    Cbc,
    Ecb,
}

pub fn parse_transformation(t: &str) -> Result<(String, AesMode, bool, bool), String> {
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

pub fn aes_decrypt(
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

pub fn aes_encrypt(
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

pub fn sym_decrypt_val(
    args: &[Value],
    out_text: bool,
    charset: Option<&str>,
) -> Result<Value, String> {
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

pub fn sym_encrypt_val(args: &[Value], mode_out: &str) -> Result<Value, String> {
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
