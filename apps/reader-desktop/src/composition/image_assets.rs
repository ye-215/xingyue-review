//! CHAIN-05 桌面图片资源服务：网络/显式 base64 → PNG 解码 → 内存 LRU + CacheKind::Image 磁盘缓存。

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use xy_reader_model::{
    Clock, DecodedImage, ImageAssetError, ImageAssetPort, ImageAssetRequest, SourceCancel,
};
use xy_reader_net::{NetHttpFetcher, NetRequest};
use xy_reader_render::decode_png;
use xy_reader_store::{BlobStore, CacheEntry, CacheStore};

use crate::composition::image_base64::{decode_base64, encode_base64};

pub const MAX_IMAGE_BYTES: usize = 1_500_000;
pub const MAX_DATA_URL_BYTES: usize = 2 * 1024 * 1024;
const MEMORY_ENTRIES: usize = 16;
const MEMORY_BYTES: usize = 32 * 1024 * 1024;

pub struct ImageAssetService {
    http: Arc<NetHttpFetcher>,
    blobs: Arc<dyn BlobStore>,
    store: Arc<dyn CacheStore>,
    clock: Arc<dyn Clock>,
    memory: Mutex<MemoryCache>,
}

#[derive(Default)]
struct MemoryCache {
    entries: HashMap<String, Arc<DecodedImage>>,
    order: VecDeque<String>,
    bytes: usize,
}

impl MemoryCache {
    fn get(&mut self, key: &str) -> Option<DecodedImage> {
        let image = self.entries.get(key)?.clone();
        if let Some(pos) = self.order.iter().position(|item| item == key) {
            if let Some(found) = self.order.remove(pos) {
                self.order.push_back(found);
            }
        }
        Some((*image).clone())
    }

    fn insert(&mut self, key: String, image: Arc<DecodedImage>) {
        self.bytes += image.rgba.len();
        self.entries.insert(key.clone(), image);
        self.order.push_back(key);
        while self.order.len() > MEMORY_ENTRIES || self.bytes > MEMORY_BYTES {
            let Some(old) = self.order.pop_front() else {
                break;
            };
            if let Some(removed) = self.entries.remove(&old) {
                self.bytes = self.bytes.saturating_sub(removed.rgba.len());
            }
        }
    }
}

fn cache_key(url: &str, referer: &str) -> String {
    xy_reader_text::sha256_hex(format!("{url}\n{referer}").as_bytes())
}

fn cache_path(key: &str) -> String {
    format!("images/{key}.b64")
}

impl ImageAssetService {
    pub fn new(
        http: Arc<NetHttpFetcher>,
        blobs: Arc<dyn BlobStore>,
        store: Arc<dyn CacheStore>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            http,
            blobs,
            store,
            clock,
            memory: Mutex::new(MemoryCache::default()),
        }
    }

    fn load_from_bytes(bytes: &[u8]) -> Result<DecodedImage, ImageAssetError> {
        if bytes.is_empty() {
            return Err(ImageAssetError::Decode("图片内容为空".into()));
        }
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ImageAssetError::TooLarge);
        }
        let decoded = decode_png(bytes).map_err(|detail| {
            if detail.contains("仅支持 PNG") {
                ImageAssetError::UnsupportedFormat(String::new())
            } else {
                ImageAssetError::Decode(detail)
            }
        })?;
        Ok(DecodedImage {
            width: decoded.width,
            height: decoded.height,
            rgba: decoded.rgba,
            content_hash: xy_reader_text::sha256_hex(bytes),
        })
    }

    fn read_disk(&self, cache_key: &str) -> Option<DecodedImage> {
        let entry = self.store.get_cache_entry(cache_key).ok()??;
        let encoded = self.blobs.read(&entry.relative_path).ok()??;
        let bytes = decode_base64(encoded.trim()).ok()?;
        let image = Self::load_from_bytes(&bytes).ok()?;
        let now = self.clock.now_ms();
        let mut updated = entry;
        updated.last_accessed_at = now;
        let _ = self.store.upsert_cache_entry(&updated);
        Some(image)
    }

    fn write_disk(&self, cache_key: &str, bytes: &[u8], image: &DecodedImage) {
        let encoded = encode_base64(bytes);
        let relative_path = cache_path(cache_key.strip_prefix("image:").unwrap_or(cache_key));
        if self.blobs.write(&relative_path, &encoded).is_err() {
            return;
        }
        let now = self.clock.now_ms();
        let entry = CacheEntry {
            cache_key: cache_key.to_string(),
            kind: "image".to_string(),
            book_id: None,
            chapter_id: None,
            relative_path,
            content_hash: Some(image.content_hash.clone()),
            etag: None,
            byte_size: bytes.len() as i64,
            fetched_at: now,
            last_accessed_at: now,
            expires_at: None,
        };
        let _ = self.store.upsert_cache_entry(&entry);
    }

    fn fetch_http(
        &self,
        request: &ImageAssetRequest,
        cancel: &SourceCancel,
    ) -> Result<Vec<u8>, ImageAssetError> {
        let mut req = NetRequest::get(request.url.clone()).with_timeout_ms(10_000);
        req.max_bytes = MAX_IMAGE_BYTES.saturating_add(1);
        req.enabled_cookie_jar = true;
        if !request.referer.trim().is_empty() {
            req.headers
                .push(("Referer".into(), request.referer.trim().to_string()));
        }
        for (key, value) in &request.headers {
            if !key.trim().is_empty() && !value.contains(['\r', '\n']) {
                req.headers
                    .push((key.trim().to_string(), value.trim().to_string()));
            }
        }
        let response = self.http.fetch_net(&req, cancel).map_err(|error| {
            let lower = error.message.to_ascii_lowercase();
            if cancel.is_cancelled() || lower.contains("cancel") {
                ImageAssetError::Cancelled
            } else {
                ImageAssetError::Http(error.message)
            }
        })?;
        if !response.is_success() {
            return Err(ImageAssetError::Http(format!("HTTP {}", response.status)));
        }
        if response.truncated || response.raw_bytes.len() > MAX_IMAGE_BYTES {
            return Err(ImageAssetError::TooLarge);
        }
        if response.raw_bytes.is_empty() {
            return Err(ImageAssetError::Decode("响应体为空".into()));
        }
        let content_type = response.content_type.to_ascii_lowercase();
        if !content_type.is_empty() && !content_type.starts_with("image/") {
            return Err(ImageAssetError::UnsupportedFormat(content_type));
        }
        Ok(response.raw_bytes)
    }
}

impl ImageAssetPort for ImageAssetService {
    fn load_image(
        &self,
        request: &ImageAssetRequest,
        cancel: &SourceCancel,
    ) -> Result<DecodedImage, ImageAssetError> {
        if cancel.is_cancelled() {
            return Err(ImageAssetError::Cancelled);
        }
        let url = request.url.trim();
        if url.is_empty()
            || url.len() > 4096
            || url.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(ImageAssetError::InvalidUrl);
        }
        let key = cache_key(url, &request.referer);
        let mem_key = key.clone();
        if let Ok(mut memory) = self.memory.lock() {
            if let Some(hit) = memory.get(&mem_key) {
                return Ok(hit);
            }
        }
        let (bytes, cacheable) =
            if request.decode_kind == "base64" || url.starts_with("data:image/") {
                if url.len() > MAX_DATA_URL_BYTES {
                    return Err(ImageAssetError::TooLarge);
                }
                let (meta, data) = url.split_once(',').ok_or(ImageAssetError::InvalidUrl)?;
                if !meta.to_ascii_lowercase().contains(";base64") {
                    return Err(ImageAssetError::UnsupportedFormat(meta.to_string()));
                }
                (decode_base64(data).map_err(ImageAssetError::Decode)?, false)
            } else {
                let scheme = url.split(':').next().unwrap_or("").to_ascii_lowercase();
                if scheme != "http" && scheme != "https" {
                    return Err(ImageAssetError::InvalidUrl);
                }
                let disk_key = format!("image:{key}");
                if let Some(hit) = self.read_disk(&disk_key) {
                    if let Ok(mut memory) = self.memory.lock() {
                        memory.insert(mem_key, Arc::new(hit.clone()));
                    }
                    return Ok(hit);
                }
                (self.fetch_http(request, cancel)?, true)
            };
        if cancel.is_cancelled() {
            return Err(ImageAssetError::Cancelled);
        }
        let image = Self::load_from_bytes(&bytes)?;
        if cacheable {
            self.write_disk(&format!("image:{key}"), &bytes, &image);
        }
        if let Ok(mut memory) = self.memory.lock() {
            memory.insert(mem_key, Arc::new(image.clone()));
        }
        Ok(image)
    }
}

/// 生产装配：与书源/词典/订阅共享全局代理与可选浏览器验证组件。
pub fn build_image_asset_service(
    proxy: &xy_reader_net::ProxyHandle,
    browser_assist: &xy_reader_platform::BrowserAssistControl,
    blobs: Arc<dyn BlobStore>,
    store: Arc<dyn CacheStore>,
    clock: Arc<dyn Clock>,
) -> Result<Arc<dyn ImageAssetPort>, xy_reader_app::HostError> {
    let client = xy_reader_net::NetClient::new_with_proxy(
        xy_reader_net::NetConfig::source_compat(),
        Arc::new(xy_reader_net::MemoryCookieStore::new()),
        proxy.clone(),
    )
    .map_err(|error| {
        xy_reader_app::HostError::Source(format!("初始化图片网络客户端失败：{error}"))
    })?
    .with_challenge_solver(browser_assist.solver());
    let http = Arc::new(NetHttpFetcher::new(client).map_err(|error| {
        xy_reader_app::HostError::Source(format!("初始化图片网络适配器失败：{error}"))
    })?);
    Ok(Arc::new(ImageAssetService::new(http, blobs, store, clock)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png() -> Vec<u8> {
        // 1x1 RGBA PNG（签名 + IHDR + IDAT + IEND），由标准最小结构手写。
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(b"IHDR");
        ihdr.extend_from_slice(&[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]);
        bytes.extend_from_slice(&(13u32).to_be_bytes());
        bytes.extend_from_slice(&ihdr);
        bytes.extend_from_slice(&crc32(b"IHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0").to_be_bytes());
        let idat = [
            0x08, 0x1d, 0x01, 0x04, 0x00, 0xfa, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        bytes.extend_from_slice(&(idat.len() as u32).to_be_bytes());
        bytes.extend_from_slice(b"IDAT");
        bytes.extend_from_slice(&idat);
        let mut crc_input = b"IDAT".to_vec();
        crc_input.extend_from_slice(&idat);
        bytes.extend_from_slice(&crc32(&crc_input).to_be_bytes());
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(b"IEND");
        bytes.extend_from_slice(&crc32(b"IEND").to_be_bytes());
        bytes
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xffff_ffffu32;
        for byte in data {
            crc ^= *byte as u32;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xedb8_8320 & mask);
            }
        }
        !crc
    }

    #[test]
    fn cache_key_is_stable_and_referer_sensitive() {
        let a = cache_key("https://example.com/a.png", "");
        let b = cache_key("https://example.com/a.png", "");
        let c = cache_key("https://example.com/a.png", "https://example.com/chapter");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn load_from_bytes_rejects_empty_large_and_non_png() {
        assert!(matches!(
            ImageAssetService::load_from_bytes(&[]),
            Err(ImageAssetError::Decode(_))
        ));
        let huge = vec![0u8; MAX_IMAGE_BYTES + 1];
        assert!(matches!(
            ImageAssetService::load_from_bytes(&huge),
            Err(ImageAssetError::TooLarge)
        ));
        assert!(matches!(
            ImageAssetService::load_from_bytes(b"not an image"),
            Err(ImageAssetError::Decode(_))
        ));
    }

    #[test]
    fn memory_cache_evicts_oldest_entry_by_entry_limit() {
        let mut memory = MemoryCache::default();
        let image = Arc::new(DecodedImage {
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255],
            content_hash: "h".into(),
        });
        for index in 0..=MEMORY_ENTRIES {
            memory.insert(format!("k{index}"), image.clone());
        }
        assert!(memory.get("k0").is_none());
        assert!(memory.get(&format!("k{MEMORY_ENTRIES}")).is_some());
        assert_eq!(memory.entries.len(), MEMORY_ENTRIES);
        assert_eq!(memory.bytes, image.rgba.len() * MEMORY_ENTRIES);
    }

    #[test]
    fn encoded_base64_data_url_roundtrip_uses_png_decoder() {
        let png = tiny_png();
        assert!(ImageAssetService::load_from_bytes(&png).is_ok());
        let decoded = decode_base64(&encode_base64(&png)).unwrap();
        assert_eq!(decoded, png);
    }
}
