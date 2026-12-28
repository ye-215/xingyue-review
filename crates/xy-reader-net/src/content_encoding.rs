//! 响应压缩能力守卫（XY-PLAN-023 Wave 5B Step 0）：未启用 zstd feature 时显式拒绝，
//! 不把压缩字节交给文本解码/正文抽取当作正常内容。

/// 返回首个当前构建不支持的 `Content-Encoding` 中文原因；已支持 gzip/br/deflate 由 reqwest 解压。
pub(crate) fn unsupported_content_encoding(headers: &[(String, String)]) -> Option<&'static str> {
    for (name, value) in headers {
        if !name.eq_ignore_ascii_case("content-encoding") {
            continue;
        }
        for token in value.split(',') {
            if token.trim().eq_ignore_ascii_case("zstd") {
                return Some("zstd 响应压缩暂不支持");
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::unsupported_content_encoding;

    fn header(name: &str, value: &str) -> Vec<(String, String)> {
        vec![(name.to_string(), value.to_string())]
    }

    #[test]
    fn detects_zstd_case_insensitively_and_in_comma_list() {
        assert_eq!(
            unsupported_content_encoding(&header("Content-Encoding", "ZSTD")),
            Some("zstd 响应压缩暂不支持")
        );
        assert_eq!(
            unsupported_content_encoding(&header("content-encoding", "gzip, zstd")),
            Some("zstd 响应压缩暂不支持")
        );
        assert_eq!(
            unsupported_content_encoding(&header("Content-Encoding", "gzip, br")),
            None
        );
        assert_eq!(
            unsupported_content_encoding(&header("Content-Type", "text/html")),
            None
        );
    }
}
