use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use image::ImageFormat;

use crate::error::GalleryError;

const SMALL_PASSTHROUGH_BYTES: u64 = 153_600;
const PASSTHROUGH_EXTENSIONS: &[&str] = &["svg", "gif", "ico", "avif", "heic", "heif"];

static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageServeMode {
    Thumb { max_edge: u32 },
    Full,
}

/// 依檔案副檔名回傳對應 MIME 類型
pub fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "avif" => "image/avif",
        "heic" | "heif" => "image/heic",
        _ => "application/octet-stream",
    }
}

/// 計算確定性的 FNV-1a 64-bit 雜湊鍵值
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn cache_key(canonical_path: &Path, size: u64, modified_ms: u64, max_edge: u32) -> String {
    let input = format!(
        "{}|{}|{}|{}",
        canonical_path.to_string_lossy(),
        size,
        modified_ms,
        max_edge
    );
    format!("{:016x}.jpg", fnv1a_64(input.as_bytes()))
}

fn is_passthrough_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| PASSTHROUGH_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// 依請求模式提供原圖或快取 JPEG 縮圖
pub fn serve_image_bytes(
    path: &Path,
    mode: ImageServeMode,
    cache_dir: &Path,
) -> Result<(Vec<u8>, &'static str), GalleryError> {
    let canonical =
        fs::canonicalize(path).map_err(|_| GalleryError::NotFound(path.display().to_string()))?;
    if !canonical.is_file() {
        return Err(GalleryError::NotFound(canonical.display().to_string()));
    }

    let metadata = fs::metadata(&canonical)?;
    let size = metadata.len();
    let max_edge = match mode {
        ImageServeMode::Full => {
            let bytes = fs::read(&canonical)?;
            return Ok((bytes, mime_for_path(&canonical)));
        }
        ImageServeMode::Thumb { max_edge } => max_edge,
    };

    if is_passthrough_extension(&canonical) || size < SMALL_PASSTHROUGH_BYTES {
        let bytes = fs::read(&canonical)?;
        return Ok((bytes, mime_for_path(&canonical)));
    }

    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0);

    let key = cache_key(&canonical, size, modified_ms, max_edge);
    let cache_path = cache_dir.join(&key);

    if cache_path.is_file()
        && let Ok(cached) = fs::read(&cache_path)
    {
        return Ok((cached, "image/jpeg"));
    }

    let Ok(decoded) = image::open(&canonical) else {
        // 若遇到特殊編碼或 macOS 原生格式，優雅降級直傳原圖位元組
        let raw = fs::read(&canonical)?;
        return Ok((raw, mime_for_path(&canonical)));
    };

    let thumb = decoded.thumbnail(max_edge, max_edge);
    let rgb = thumb.to_rgb8();
    let mut out_buf = Vec::new();
    let encoded_img = image::DynamicImage::ImageRgb8(rgb);
    if encoded_img
        .write_to(&mut Cursor::new(&mut out_buf), ImageFormat::Jpeg)
        .is_err()
    {
        let raw = fs::read(&canonical)?;
        return Ok((raw, mime_for_path(&canonical)));
    }

    if fs::create_dir_all(cache_dir).is_ok() {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp_path = cache_dir.join(format!("{key}.{seq}.tmp"));
        if fs::write(&tmp_path, &out_buf).is_ok() && fs::rename(&tmp_path, &cache_path).is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
    }

    Ok((out_buf, "image/jpeg"))
}

/// 清除縮圖磁碟快取並回傳刪除的檔案數量
pub fn clear_cache(cache_dir: &Path) -> Result<usize, GalleryError> {
    if !cache_dir.exists() {
        return Ok(0);
    }
    let mut removed = 0_usize;
    for entry_res in fs::read_dir(cache_dir)? {
        let entry = entry_res?;
        let path = entry.path();
        if path.is_file() {
            fs::remove_file(path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use image::{ImageFormat, Rgba, RgbaImage};
    use tempfile::tempdir;

    use super::{ImageServeMode, clear_cache, mime_for_path, serve_image_bytes};

    fn write_large_noisy_png(path: &Path, width: u32, height: u32) {
        let mut img = RgbaImage::new(width, height);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            let r = ((x.wrapping_mul(37) ^ y.wrapping_mul(17)) & 0xff) as u8;
            let g = ((x.wrapping_mul(13) + y.wrapping_mul(53)) & 0xff) as u8;
            let b = ((x ^ y).wrapping_mul(29) & 0xff) as u8;
            *pixel = Rgba([r, g, b, 255]);
        }
        img.save_with_format(path, ImageFormat::Png)
            .expect("save large png");
    }

    #[test]
    fn generates_and_caches_thumbnail_and_clears_cache() {
        let dir = tempdir().expect("tempdir");
        let img_path = dir.path().join("photo.png");
        let cache_dir = dir.path().join("cache");

        // 產出大於 150 KiB 的高頻雜訊 PNG 觸發真實縮圖壓縮與快取
        write_large_noisy_png(&img_path, 480, 320);
        let file_len = fs::metadata(&img_path).expect("meta").len();
        assert!(file_len >= 153_600);

        let (bytes_first, mime_first) = serve_image_bytes(
            &img_path,
            ImageServeMode::Thumb { max_edge: 200 },
            &cache_dir,
        )
        .expect("serve thumb 1");
        assert_eq!(mime_first, "image/jpeg");
        let thumb_img = image::load_from_memory(&bytes_first).expect("load generated jpeg");
        assert!(thumb_img.width() <= 200 && thumb_img.height() <= 200);

        // 快取目錄應已產生恰好 1 個 .jpg 檔
        let cached_files: Vec<_> = fs::read_dir(&cache_dir)
            .expect("read cache")
            .filter_map(Result::ok)
            .collect();
        assert_eq!(cached_files.len(), 1);

        // 第二次請求應直接命中快取
        let (bytes_second, mime_second) = serve_image_bytes(
            &img_path,
            ImageServeMode::Thumb { max_edge: 200 },
            &cache_dir,
        )
        .expect("serve thumb 2");
        assert_eq!(mime_second, "image/jpeg");
        assert_eq!(bytes_first, bytes_second);

        // Full 模式應回傳原檔 PNG
        let (full_bytes, full_mime) =
            serve_image_bytes(&img_path, ImageServeMode::Full, &cache_dir).expect("serve full");
        assert_eq!(full_mime, "image/png");
        assert_eq!(full_bytes.len() as u64, file_len);

        // 清除快取應回傳 1
        let cleared = clear_cache(&cache_dir).expect("clear cache");
        assert_eq!(cleared, 1);
    }

    #[test]
    fn passes_through_svg_without_rasterizing() {
        let dir = tempdir().expect("tempdir");
        let svg_path = dir.path().join("diagram.svg");
        let cache_dir = dir.path().join("cache");
        let raw_svg =
            b"<svg xmlns='http://www.w3.org/2000/svg'><rect width='10' height='10'/></svg>";
        fs::write(&svg_path, raw_svg).expect("write svg");

        let (bytes, mime) = serve_image_bytes(
            &svg_path,
            ImageServeMode::Thumb { max_edge: 200 },
            &cache_dir,
        )
        .expect("serve svg");
        assert_eq!(mime, "image/svg+xml");
        assert_eq!(bytes, raw_svg);
        assert_eq!(mime_for_path(&svg_path), "image/svg+xml");
    }
}
