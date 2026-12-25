//! 旧式 DES/3DES/AES 兼容加解密（旧 `xy-js/src/host.rs` 迁移）。

use super::cipher::AesMode;
use aes::cipher::block_padding::{NoPadding, Pkcs7};
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};

macro_rules! ecb_dec {
    ($ty:ty, $key:expr, $data:expr, $pkcs:expr) => {{
        use aes::cipher::{BlockDecrypt, KeyInit};
        if $data.len() % 8 != 0 {
            return Err("ecb_decrypt: data length not multiple of block size".to_string());
        }
        let cipher =
            <$ty as KeyInit>::new_from_slice($key).map_err(|e| format!("cipher_init: {e}"))?;
        let mut out = Vec::with_capacity($data.len());
        for chunk in $data.chunks(8) {
            let mut block = aes::cipher::generic_array::GenericArray::clone_from_slice(chunk);
            cipher.decrypt_block(&mut block);
            out.extend_from_slice(&block);
        }
        Ok(out)
    }};
}
macro_rules! ecb_enc {
    ($ty:ty, $key:expr, $data:expr, $pkcs:expr) => {{
        use aes::cipher::{BlockEncrypt, KeyInit};
        let mut buf = $data.to_vec();
        if $pkcs {
            let n = 8 - (buf.len() % 8);
            buf.extend(std::iter::repeat(n as u8).take(n));
        } else if buf.len() % 8 != 0 {
            return Err("encrypt_nopad: data length not multiple of block size".to_string());
        }
        let cipher =
            <$ty as KeyInit>::new_from_slice($key).map_err(|e| format!("cipher_init: {e}"))?;
        let mut out = Vec::with_capacity(buf.len());
        for chunk in buf.chunks(8) {
            let mut block = aes::cipher::generic_array::GenericArray::clone_from_slice(chunk);
            cipher.encrypt_block(&mut block);
            out.extend_from_slice(&block);
        }
        Ok(out)
    }};
}

pub fn tdes_key24(key: &[u8]) -> Vec<u8> {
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
pub fn tdes_crypt(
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
pub fn des_crypt(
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
