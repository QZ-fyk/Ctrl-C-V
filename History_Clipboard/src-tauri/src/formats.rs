use sha2::{Sha256, Digest};
use std::path::PathBuf;

use crate::win_ffi;

#[derive(Debug, Clone)]
pub struct ClipContent {
    pub plain_text: Option<String>,
    pub rich_text: Option<String>,
    pub image_path: Option<String>,
    pub thumb_path: Option<String>,
}

pub fn hash_content(plain: Option<&str>, rich: Option<&str>, image_data: Option<&[u8]>) -> String {
    let mut hasher = Sha256::new();
    if let Some(t) = plain { hasher.update(t.as_bytes()); }
    if let Some(r) = rich { hasher.update(r.as_bytes()); }
    if let Some(img) = image_data { hasher.update(img); }
    let hash_bytes = hasher.finalize();
    hash_bytes[..8].iter().map(|b| format!("{:02x}", b)).collect()
}

// ── Clipboard helpers (raw FFI) ──

pub unsafe fn open_clipboard() -> bool {
    win_ffi::OpenClipboard(0) != 0
}

pub unsafe fn close_clipboard() {
    win_ffi::CloseClipboard();
}

pub unsafe fn get_plain_text() -> Option<String> {
    let h = win_ffi::GetClipboardData(win_ffi::CF_UNICODETEXT);
    if h == 0 { return None; }
    let ptr = win_ffi::GlobalLock(h);
    if ptr.is_null() { return None; }
    let len = win_ffi::GlobalSize(h) / 2;
    if len <= 1 {
        win_ffi::GlobalUnlock(h);
        return None;
    }
    let slice = std::slice::from_raw_parts(ptr as *const u16, len);
    let end = slice.iter().position(|&c| c == 0).unwrap_or(len);
    let result = String::from_utf16_lossy(&slice[..end]);
    win_ffi::GlobalUnlock(h);
    Some(result)
}

pub unsafe fn get_html() -> Option<String> {
    let format_name = win_ffi::to_wide("HTML Format");
    let format = win_ffi::RegisterClipboardFormatW(format_name.as_ptr());
    if format == 0 { return None; }
    let h = win_ffi::GetClipboardData(format);
    if h == 0 { return None; }
    let ptr = win_ffi::GlobalLock(h);
    if ptr.is_null() { return None; }
    let len = win_ffi::GlobalSize(h);
    if len == 0 {
        win_ffi::GlobalUnlock(h);
        return None;
    }
    let slice = std::slice::from_raw_parts(ptr as *const u8, len);
    let result = String::from_utf8_lossy(slice).to_string();
    win_ffi::GlobalUnlock(h);
    Some(result)
}

pub unsafe fn get_bitmap_png(images_dir: &PathBuf, id: i64) -> Option<(String, String)> {
    let h = win_ffi::GetClipboardData(win_ffi::CF_DIB);
    if h == 0 { return None; }
    let ptr = win_ffi::GlobalLock(h);
    if ptr.is_null() { return None; }
    let len = win_ffi::GlobalSize(h);
    if len < 40 {
        win_ffi::GlobalUnlock(h);
        return None;
    }

    let dib_data = std::slice::from_raw_parts(ptr as *const u8, len);
    let image_path = images_dir.join(format!("{}.png", id));
    let thumb_path = images_dir.join(format!("{}_thumb.png", id));

    let result = convert_dib_to_png(dib_data, &image_path, &thumb_path);
    win_ffi::GlobalUnlock(h);
    result
}

fn convert_dib_to_png(
    dib_data: &[u8],
    out_path: &PathBuf,
    thumb_path: &PathBuf,
) -> Option<(String, String)> {
    let header_size = u32::from_le_bytes([dib_data[0], dib_data[1], dib_data[2], dib_data[3]]);
    let width = i32::from_le_bytes([dib_data[4], dib_data[5], dib_data[6], dib_data[7]]);
    let height_raw = i32::from_le_bytes([dib_data[8], dib_data[9], dib_data[10], dib_data[11]]);
    let height = height_raw.abs();
    let bit_count = u16::from_le_bytes([dib_data[14], dib_data[15]]);

    if width <= 0 || height <= 0 || width > 8192 || height > 8192 { return None; }

    let row_stride = ((width * bit_count as i32 + 31) / 32 * 4) as usize;
    let data_offset = header_size as usize;

    if dib_data.len() < data_offset + row_stride * height as usize { return None; }

    let pixel_data = if bit_count == 32 {
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        for y in 0..height as usize {
            let src_row = &dib_data[data_offset + (height as usize - 1 - y) * row_stride..];
            let dst_row = &mut rgba[y * width as usize * 4..];
            for x in 0..width as usize {
                dst_row[x * 4] = src_row[x * 4 + 2];
                dst_row[x * 4 + 1] = src_row[x * 4 + 1];
                dst_row[x * 4 + 2] = src_row[x * 4];
                dst_row[x * 4 + 3] = src_row[x * 4 + 3];
            }
        }
        rgba
    } else {
        let file_size = 14 + header_size + (row_stride * height as usize) as u32;
        let mut bmp = Vec::with_capacity(file_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&(14 + header_size).to_le_bytes());
        bmp.extend_from_slice(&dib_data[..header_size as usize]);
        bmp.extend_from_slice(&dib_data[data_offset..data_offset + row_stride * height as usize]);
        bmp
    };

    match image::load_from_memory(&pixel_data) {
        Ok(img) => {
            let _ = img.save(out_path);
            let thumb = img.thumbnail(200, 200);
            let _ = thumb.save(thumb_path);
            Some((out_path.to_string_lossy().to_string(), thumb_path.to_string_lossy().to_string()))
        }
        Err(_) => None,
    }
}
