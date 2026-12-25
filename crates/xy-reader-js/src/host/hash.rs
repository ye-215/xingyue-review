//! 摘要/HMAC/Base64（旧 `xy-js/src/host.rs` 迁移）。

use base64::Engine as _;

pub fn hash_bytes(algo: &str, data: &[u8]) -> Result<Vec<u8>, String> {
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

pub fn hmac_bytes(algo: &str, key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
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

pub fn b64_decode(s: &str, url_safe: bool) -> Result<Vec<u8>, String> {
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

pub fn b64_encode(bytes: &[u8], url_safe: bool) -> String {
    let e = if url_safe {
        base64::engine::general_purpose::URL_SAFE_NO_PAD
    } else {
        base64::engine::general_purpose::STANDARD
    };
    e.encode(bytes)
}
