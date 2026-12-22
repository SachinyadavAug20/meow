//! Pure-Rust base64 encoding for multimodal image attachments.
//!
//! Zero new crate dependencies: a small RFC 4648 standard encoder plus
//! [`load_image_part`] which reads an image file, validates its size and
//! media type, and returns a [`crate::types::ContentPart::ImageBase64`] ready
//! to send to a vision-capable model such as
//! `nvidia/nemotron-3.5-super-vl-120b-a12b`.

use std::fs;
use std::path::Path;

use crate::types::ContentPart;

/// Maximum image size accepted for attachment: 8 MiB.
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode `bytes` as RFC 4648 standard base64 (with padding).
pub fn encode_base64(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let chunks = bytes.len() / 3;
    for i in 0..chunks {
        let b0 = bytes[i * 3];
        let b1 = bytes[i * 3 + 1];
        let b2 = bytes[i * 3 + 2];
        let triple = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 6) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[(triple & 0x3f) as usize] as char);
    }
    let rem = bytes.len() % 3;
    if rem == 1 {
        let b0 = bytes[chunks * 3];
        let triple = (b0 as u32) << 16;
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3f) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem == 2 {
        let b0 = bytes[chunks * 3];
        let b1 = bytes[chunks * 3 + 1];
        let triple = ((b0 as u32) << 16) | ((b1 as u32) << 8);
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3f) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 6) & 0x3f) as usize] as char);
        out.push('=');
    }
    out
}

/// Load an image file at `path` as a multimodal `ContentPart::ImageBase64`.
///
/// Rejects files larger than 8 MiB with a clear error. The media type is
/// inferred from the extension (`png`, `jpg`/`jpeg`, `webp`; defaults to
/// `image/png`).
pub fn load_image_part(path: &Path) -> Result<ContentPart, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("cannot read {path:?}: {e}"))?;
    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "image {path:?} is {} bytes, exceeds the 8 MiB attachment limit",
            metadata.len()
        ));
    }
    let bytes = fs::read(path).map_err(|e| format!("cannot read {path:?}: {e}"))?;
    let media_type = media_type_from_extension(path);
    let data = encode_base64(&bytes);
    Ok(ContentPart::ImageBase64 {
        mime: media_type.to_string(),
        data,
    })
}

fn media_type_from_extension(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 4648 test vectors (https://datatracker.ietf.org/doc/html/rfc4648#section-10).
    #[test]
    fn encode_empty() {
        assert_eq!(encode_base64(b""), "");
    }

    #[test]
    fn encode_rfc4648_vectors() {
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foob"), "Zm9vYg==");
        assert_eq!(encode_base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn encode_multiple_of_three_has_no_padding() {
        assert_eq!(encode_base64(b"foobarfoobar"), "Zm9vYmFyZm9vYmFy");
    }

    #[test]
    fn load_image_part_media_type_png() {
        let dir = temp_dir();
        let path = dir.join("screenshot.png");
        std::fs::write(&path, b"PNG-FAKE").unwrap();
        let part = load_image_part(&path).unwrap();
        assert!(matches!(part, ContentPart::ImageBase64 { mime, .. } if mime == "image/png"));
    }

    #[test]
    fn load_image_part_media_type_jpeg() {
        let dir = temp_dir();
        let path = dir.join("photo.jpeg");
        std::fs::write(&path, b"JPEG-FAKE").unwrap();
        let part = load_image_part(&path).unwrap();
        assert!(matches!(part, ContentPart::ImageBase64 { mime, .. } if mime == "image/jpeg"));
    }

    #[test]
    fn load_image_part_media_type_webp_default_png() {
        let dir = temp_dir();
        let path = dir.join("drawing.webp");
        std::fs::write(&path, b"WEBP-FAKE").unwrap();
        let part = load_image_part(&path).unwrap();
        assert!(matches!(part, ContentPart::ImageBase64 { mime, .. } if mime == "image/webp"));
    }

    #[test]
    fn load_image_part_unknown_extension_defaults_to_png() {
        let dir = temp_dir();
        let path = dir.join("file.unknown");
        std::fs::write(&path, b"data").unwrap();
        let part = load_image_part(&path).unwrap();
        assert!(matches!(part, ContentPart::ImageBase64 { mime, .. } if mime == "image/png"));
    }

    #[test]
    fn load_image_part_rejects_over_8mb() {
        let dir = temp_dir();
        let path = dir.join("big.png");
        // Write a sparse-ish large file: 8 MiB + 1 byte of zeros.
        let buf = vec![0u8; (MAX_IMAGE_BYTES + 1) as usize];
        std::fs::write(&path, &buf).unwrap();
        let err = load_image_part(&path).unwrap_err();
        assert!(err.contains("8 MiB"));
        assert!(err.contains("exceeds"));
    }

    #[test]
    fn load_image_part_missing_file_errors() {
        let err = load_image_part(Path::new("/does/not/exist.png")).unwrap_err();
        assert!(err.contains("cannot read"));
    }

    fn temp_dir() -> std::path::PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("meow-base64-test-{}-{}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
