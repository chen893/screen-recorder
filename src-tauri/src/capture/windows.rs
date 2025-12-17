//! Windows screen capture implementation using Windows Graphics Capture API

use crate::types::WindowInfo;
use crate::Result;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, GWL_STYLE,
    WS_DISABLED, WS_EX_TOOLWINDOW, WS_VISIBLE,
};

use super::wgc;

/// Windows screen capture implementation
pub struct WindowsCapture {
    is_capturing: bool,
    target_hwnd: Option<HWND>,
}

impl WindowsCapture {
    pub fn new() -> Self {
        WindowsCapture {
            is_capturing: false,
            target_hwnd: None,
        }
    }
}

impl Default for WindowsCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl super::ScreenCapture for WindowsCapture {
    fn list_windows(&self) -> Result<Vec<WindowInfo>> {
        tracing::debug!("Listing windows on Windows");
        let windows = enumerate_windows();
        Ok(windows)
    }

    fn get_thumbnail(&self, window_id: &str, max_width: u32, max_height: u32) -> Result<Vec<u8>> {
        tracing::debug!(
            "Getting thumbnail for window {} ({}x{})",
            window_id,
            max_width,
            max_height
        );

        let hwnd = parse_hwnd(window_id)?;

        // Try WGC first (works with hardware-accelerated windows)
        match wgc::capture_window_frame(hwnd, max_width, max_height) {
            Ok((pixels, width, height)) => {
                tracing::debug!("WGC capture succeeded: {}x{}", width, height);
                wgc::encode_to_png(&pixels, width, height)
            }
            Err(e) => {
                tracing::warn!("WGC capture failed, falling back to GDI: {}", e);
                // Fallback to GDI for older systems or special cases
                capture_window_thumbnail_gdi(hwnd, max_width, max_height)
            }
        }
    }

    fn start_capture(&mut self, window_id: &str) -> Result<()> {
        tracing::info!("Starting capture for window {}", window_id);
        let hwnd = parse_hwnd(window_id)?;
        self.target_hwnd = Some(hwnd);
        self.is_capturing = true;
        Ok(())
    }

    fn stop_capture(&mut self) -> Result<()> {
        tracing::info!("Stopping capture");
        self.is_capturing = false;
        self.target_hwnd = None;
        Ok(())
    }

    fn is_capturing(&self) -> bool {
        self.is_capturing
    }
}

fn parse_hwnd(window_id: &str) -> Result<HWND> {
    let hwnd_value: isize = window_id
        .parse()
        .map_err(|_| crate::Error::WindowNotFound(window_id.to_string()))?;
    Ok(HWND(hwnd_value as *mut std::ffi::c_void))
}

/// Enumerate all capturable windows
fn enumerate_windows() -> Vec<WindowInfo> {
    let mut windows: Vec<WindowInfo> = Vec::new();

    unsafe {
        let _ = EnumWindows(
            Some(enum_window_proc),
            LPARAM(&mut windows as *mut Vec<WindowInfo> as isize),
        );
    }

    // Capture thumbnails for each window using WGC (limit to first 20 for performance)
    for window in windows.iter_mut().take(20) {
        if let Ok(hwnd) = parse_hwnd(&window.id) {
            // Try WGC first
            match wgc::capture_window_frame(hwnd, 320, 180) {
                Ok((pixels, width, height)) => {
                    if let Ok(png_data) = wgc::encode_to_png(&pixels, width, height) {
                        if !png_data.is_empty() {
                            window.thumbnail = Some(encode_base64(&png_data));
                        }
                    }
                }
                Err(_) => {
                    // Fallback to GDI
                    if let Ok(png_data) = capture_window_thumbnail_gdi(hwnd, 320, 180) {
                        if !png_data.is_empty() {
                            window.thumbnail = Some(encode_base64(&png_data));
                        }
                    }
                }
            }
        }
    }

    windows
}

/// Callback for EnumWindows
unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let windows = &mut *(lparam.0 as *mut Vec<WindowInfo>);

    // Check if window is visible
    if !IsWindowVisible(hwnd).as_bool() {
        return TRUE;
    }

    // Check if window is minimized
    if IsIconic(hwnd).as_bool() {
        return TRUE;
    }

    // Check window styles
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;

    // Skip disabled windows
    if (style & WS_DISABLED.0) != 0 {
        return TRUE;
    }

    // Skip tool windows (they're usually not main windows)
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
        return TRUE;
    }

    // Skip windows without WS_VISIBLE
    if (style & WS_VISIBLE.0) == 0 {
        return TRUE;
    }

    // Check if window is cloaked (hidden by DWM)
    let mut cloaked: u32 = 0;
    let result = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut u32 as *mut std::ffi::c_void,
        std::mem::size_of::<u32>() as u32,
    );
    if result.is_ok() && cloaked != 0 {
        return TRUE;
    }

    // Get window title
    let title_len = GetWindowTextLengthW(hwnd);
    if title_len == 0 {
        return TRUE;
    }

    let mut title_buf = vec![0u16; (title_len + 1) as usize];
    GetWindowTextW(hwnd, &mut title_buf);
    let title = OsString::from_wide(&title_buf[..title_len as usize])
        .to_string_lossy()
        .to_string();

    // Skip certain system windows
    if should_skip_window(&title, hwnd) {
        return TRUE;
    }

    // Get window rect
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return TRUE;
    }

    let width = (rect.right - rect.left) as u32;
    let height = (rect.bottom - rect.top) as u32;

    // Skip very small windows
    if width < 100 || height < 50 {
        return TRUE;
    }

    // Get app name from process
    let app_name = get_process_name(hwnd).unwrap_or_else(|| "Unknown".to_string());

    let window_info = WindowInfo {
        id: format!("{}", hwnd.0 as isize),
        title,
        app_name,
        app_icon: None,
        thumbnail: None,
        width,
        height,
    };

    windows.push(window_info);

    TRUE
}

/// Check if a window should be skipped based on its title or class
fn should_skip_window(title: &str, hwnd: HWND) -> bool {
    // Skip windows with certain titles
    let skip_titles = [
        "Program Manager",
        "Windows Input Experience",
        "Windows Shell Experience Host",
        "Microsoft Text Input Application",
        "Settings",
    ];

    for skip in skip_titles {
        if title == skip {
            return true;
        }
    }

    // Check window class
    let mut class_name = [0u16; 256];
    unsafe {
        let len = GetClassNameW(hwnd, &mut class_name);
        if len > 0 {
            let class = OsString::from_wide(&class_name[..len as usize])
                .to_string_lossy()
                .to_string();

            // Skip certain window classes
            let skip_classes = [
                "Shell_TrayWnd",
                "Shell_SecondaryTrayWnd",
                "Progman",
                "WorkerW",
                "Windows.UI.Core.CoreWindow",
            ];

            for skip in skip_classes {
                if class == skip {
                    return true;
                }
            }
        }
    }

    false
}

/// Get the process name for a window
fn get_process_name(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut process_id: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id));

        if process_id == 0 {
            return None;
        }

        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id).ok()?;

        let mut buffer = [0u16; 260];
        let mut size = buffer.len() as u32;

        let pwstr = windows::core::PWSTR(buffer.as_mut_ptr());
        if QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, pwstr, &mut size).is_ok() {
            let path = OsString::from_wide(&buffer[..size as usize])
                .to_string_lossy()
                .to_string();

            // Extract just the filename without extension
            if let Some(name) = std::path::Path::new(&path)
                .file_stem()
                .and_then(|s| s.to_str())
            {
                return Some(name.to_string());
            }
        }

        None
    }
}

/// Capture a window thumbnail using GDI (fallback method)
fn capture_window_thumbnail_gdi(hwnd: HWND, max_width: u32, max_height: u32) -> Result<Vec<u8>> {
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, StretchBlt, SetStretchBltMode, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS, SRCCOPY, HALFTONE,
    };
    unsafe {
        // Get window rect
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return Err(crate::Error::Internal("Failed to get window rect".to_string()));
        }

        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;

        if width <= 0 || height <= 0 {
            return Err(crate::Error::Internal("Invalid window size".to_string()));
        }

        // Calculate thumbnail dimensions maintaining aspect ratio
        let (thumb_width, thumb_height) = calculate_thumbnail_size(
            width as u32,
            height as u32,
            max_width,
            max_height,
        );

        // Get DC of the window
        let hdc_window = GetDC(hwnd);
        if hdc_window.is_invalid() {
            return Err(crate::Error::Internal("Failed to get window DC".to_string()));
        }

        // Create compatible DC
        let hdc_mem = CreateCompatibleDC(hdc_window);
        if hdc_mem.is_invalid() {
            ReleaseDC(hwnd, hdc_window);
            return Err(crate::Error::Internal("Failed to create compatible DC".to_string()));
        }

        // Create bitmap
        let hbitmap = CreateCompatibleBitmap(hdc_window, thumb_width as i32, thumb_height as i32);
        if hbitmap.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_window);
            return Err(crate::Error::Internal("Failed to create bitmap".to_string()));
        }

        // Select bitmap into DC
        let old_bitmap = SelectObject(hdc_mem, hbitmap);

        // Set stretch mode for better quality
        SetStretchBltMode(hdc_mem, HALFTONE);

        // Copy and scale window content using StretchBlt
        let result = StretchBlt(
            hdc_mem,
            0,
            0,
            thumb_width as i32,
            thumb_height as i32,
            hdc_window,
            0,
            0,
            width,
            height,
            SRCCOPY,
        );

        if !result.as_bool() {
            SelectObject(hdc_mem, old_bitmap);
            let _ = DeleteObject(hbitmap);
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_window);
            return Err(crate::Error::Internal("StretchBlt failed".to_string()));
        }

        // Get bitmap data
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: thumb_width as i32,
                biHeight: -(thumb_height as i32), // Negative for top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default(); 1],
        };

        let mut pixels = vec![0u8; (thumb_width * thumb_height * 4) as usize];

        GetDIBits(
            hdc_mem,
            hbitmap,
            0,
            thumb_height,
            Some(pixels.as_mut_ptr() as *mut std::ffi::c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        // Cleanup
        SelectObject(hdc_mem, old_bitmap);
        let _ = DeleteObject(hbitmap);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(hwnd, hdc_window);

        // Convert BGRA to RGBA and create PNG
        for chunk in pixels.chunks_mut(4) {
            chunk.swap(0, 2); // Swap B and R
        }

        // Encode as PNG
        let png_data = encode_png(&pixels, thumb_width, thumb_height)?;

        Ok(png_data)
    }
}

/// Calculate thumbnail size maintaining aspect ratio
fn calculate_thumbnail_size(
    src_width: u32,
    src_height: u32,
    max_width: u32,
    max_height: u32,
) -> (u32, u32) {
    let width_ratio = max_width as f64 / src_width as f64;
    let height_ratio = max_height as f64 / src_height as f64;
    let ratio = width_ratio.min(height_ratio).min(1.0);

    let new_width = (src_width as f64 * ratio) as u32;
    let new_height = (src_height as f64 * ratio) as u32;

    (new_width.max(1), new_height.max(1))
}

/// Encode raw RGBA pixels as PNG
fn encode_png(pixels: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    use image::{ImageBuffer, Rgba};

    let img: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(width, height, pixels.to_vec())
            .ok_or_else(|| crate::Error::Internal("Failed to create image buffer".to_string()))?;

    let mut png_data = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png_data);

    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| crate::Error::Internal(format!("PNG encoding failed: {}", e)))?;

    Ok(png_data)
}

/// Encode image data as base64
pub fn encode_base64(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}
