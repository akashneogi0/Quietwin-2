use eframe::egui::Color32;

/// Extracts the primary icon from a Windows executable as 32-bit RGBA pixels.
/// Returns None if the file has no embedded icon or cannot be read.
#[cfg(windows)]
pub fn load_exe_icon_rgba(exe_path: &str, size: i32) -> Option<(usize, usize, Vec<u8>)> {
    use core::ffi::c_void;
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::UI::Shell::{
        ExtractIconExW, SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, DrawIconEx, DI_NORMAL, HICON};

    if exe_path.trim().is_empty() || size <= 0 {
        return None;
    }

    let wide: Vec<u16> = exe_path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        // 1) Try direct embedded .exe icon first (sharpest native logo)
        let mut hicon: HICON = std::ptr::null_mut();
        let extracted = ExtractIconExW(wide.as_ptr(), 0, &mut hicon, std::ptr::null_mut(), 1);

        // 2) Fall back to Windows Shell icon (same icon Explorer & Taskbar show)
        if extracted == 0 || hicon.is_null() {
            let mut sfi: SHFILEINFOW = std::mem::zeroed();
            let res = SHGetFileInfoW(
                wide.as_ptr(),
                0,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            );
            if res != 0 && !sfi.hIcon.is_null() {
                hicon = sfi.hIcon;
            }
        }

        if hicon.is_null() {
            return None;
        }

        let hdc = CreateCompatibleDC(std::ptr::null_mut());
        if hdc.is_null() {
            DestroyIcon(hicon);
            return None;
        }

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let hbmp = CreateDIBSection(
            hdc,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            std::ptr::null_mut(),
            0,
        );
        if hbmp.is_null() || bits_ptr.is_null() {
            if !hbmp.is_null() {
                DeleteObject(hbmp);
            }
            DeleteDC(hdc);
            DestroyIcon(hicon);
            return None;
        }

        let old_obj = SelectObject(hdc, hbmp);
        let _ = DrawIconEx(
            hdc,
            0,
            0,
            hicon,
            size,
            size,
            0,
            std::ptr::null_mut(),
            DI_NORMAL,
        );

        let pixel_count = (size * size) as usize;
        let bgra = std::slice::from_raw_parts(bits_ptr as *const u8, pixel_count * 4);
        let mut rgba = vec![0u8; pixel_count * 4];
        let mut any_alpha = false;
        let mut any_rgb = false;

        for i in 0..pixel_count {
            let b = bgra[i * 4];
            let g = bgra[i * 4 + 1];
            let r = bgra[i * 4 + 2];
            let a = bgra[i * 4 + 3];
            rgba[i * 4] = r;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = b;
            rgba[i * 4 + 3] = a;
            if a != 0 {
                any_alpha = true;
            }
            if r != 0 || g != 0 || b != 0 {
                any_rgb = true;
            }
        }

        if !any_alpha && any_rgb {
            for i in 0..pixel_count {
                if rgba[i * 4] != 0 || rgba[i * 4 + 1] != 0 || rgba[i * 4 + 2] != 0 {
                    rgba[i * 4 + 3] = 255;
                }
            }
        }

        SelectObject(hdc, old_obj);
        DeleteObject(hbmp);
        DeleteDC(hdc);
        DestroyIcon(hicon);

        if any_rgb || any_alpha {
            Some((size as usize, size as usize, rgba))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
pub fn load_exe_icon_rgba(_exe_path: &str, _size: i32) -> Option<(usize, usize, Vec<u8>)> {
    None
}

pub fn app_monogram(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('A');
        let b = words[1].chars().next().unwrap_or('P');
        format!("{}{}", a.to_ascii_uppercase(), b.to_ascii_uppercase())
    } else {
        name.chars()
            .filter(|c| c.is_alphanumeric())
            .take(2)
            .collect::<String>()
            .to_ascii_uppercase()
    }
}

pub fn app_badge_color(id: &str) -> Color32 {
    let palette = [
        Color32::from_rgb(51, 65, 85),
        Color32::from_rgb(37, 99, 235),
        Color32::from_rgb(13, 148, 136),
        Color32::from_rgb(124, 58, 237),
        Color32::from_rgb(180, 76, 30),
        Color32::from_rgb(22, 163, 74),
        Color32::from_rgb(202, 138, 4),
        Color32::from_rgb(190, 24, 93),
    ];
    let hash: usize = id.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    palette[hash % palette.len()]
}
