//! PNG 解码与 RGBA8 资源（CHAIN-05 Wave 2）：复用 `vello_cpu` 同源锁定的 `png` crate，无新增 crate 包。

use std::io::Cursor;

pub const MAX_IMAGE_DIMENSION: u32 = 8192;
pub const MAX_IMAGE_PIXELS: u64 = 16_000_000;

/// 已解码图片（RGBA8、直通 alpha）；供页图合成使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImageAsset {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub content_hash: String,
}

fn hash_hex(bytes: &[u8]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// 解码 PNG 为 RGBA8，校验格式签名/尺寸/像素上限/缓冲区长度（不 panic）。
pub fn decode_png(bytes: &[u8]) -> Result<RgbaImageAsset, String> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("仅支持 PNG 图片".into());
    }
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("PNG 头解析失败：{e}"))?;
    let info = reader.info();
    let (width, height) = (info.width, info.height);
    if width == 0 || height == 0 || width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err("图片尺寸超限".into());
    }
    if u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS {
        return Err("图片像素数超限".into());
    }
    let expected = reader
        .output_buffer_size()
        .ok_or_else(|| "PNG 输出尺寸无法计算".to_string())?;
    let mut buf = vec![0u8; expected];
    let frame = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("PNG 解码失败：{e}"))?;
    let data = &buf[..frame.buffer_size()];
    let pixels = (width as usize) * (height as usize);
    let mut rgba = Vec::with_capacity(pixels * 4);
    match frame.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => {
            for p in data.chunks_exact(3) {
                rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in data {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in data.chunks_exact(2) {
                rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
        }
        png::ColorType::Indexed => return Err("PNG 索引色未被展开".into()),
    }
    if rgba.len() != pixels * 4 {
        return Err("图片像素数据长度异常".into());
    }
    Ok(RgbaImageAsset {
        width,
        height,
        rgba,
        content_hash: hash_hex(bytes),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(rgba).unwrap();
        }
        out
    }

    #[test]
    fn decodes_rgba_png_and_rejects_bad_input() {
        let png = encode_png(2, 1, &[255, 0, 0, 255, 0, 255, 0, 128]);
        let asset = decode_png(&png).unwrap();
        assert_eq!((asset.width, asset.height), (2, 1));
        assert_eq!(asset.rgba, vec![255, 0, 0, 255, 0, 255, 0, 128]);
        assert!(decode_png(b"not png").is_err());
        assert!(decode_png(&png[..12]).is_err());
    }
}
