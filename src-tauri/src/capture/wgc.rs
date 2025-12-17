//! Windows Graphics Capture API implementation
//!
//! Uses the modern WGC API to capture window content, which works correctly
//! with hardware-accelerated windows (DirectX, OpenGL, etc.)

use crate::{Error, Result};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows::core::{IInspectable, Interface};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Resource, ID3D11Texture2D,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;

// Import for CreateDirect3D11DeviceFromDXGIDevice
#[link(name = "d3d11")]
extern "system" {
    fn CreateDirect3D11DeviceFromDXGIDevice(
        dxgi_device: *mut std::ffi::c_void,
        graphics_device: *mut *mut std::ffi::c_void,
    ) -> windows::core::HRESULT;
}

/// Create D3D11 device and context
fn create_d3d11_device() -> Result<(ID3D11Device, ID3D11DeviceContext, IDirect3DDevice)> {
    unsafe {
        // Initialize WinRT
        let _ = RoInitialize(RO_INIT_MULTITHREADED);

        // Create D3D11 device
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;

        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            None,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;

        let device = device.ok_or_else(|| Error::Internal("Failed to create D3D11 device".into()))?;
        let context = context.ok_or_else(|| Error::Internal("Failed to create D3D11 context".into()))?;

        // Get DXGI device
        let dxgi_device: IDXGIDevice = device.cast()?;

        // Create Direct3D device from DXGI device
        let mut inspectable_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let dxgi_ptr = std::mem::transmute_copy::<_, *mut std::ffi::c_void>(&dxgi_device);

        let hr = CreateDirect3D11DeviceFromDXGIDevice(dxgi_ptr, &mut inspectable_ptr);
        if hr.is_err() {
            return Err(Error::Internal(format!("CreateDirect3D11DeviceFromDXGIDevice failed: {:?}", hr)));
        }

        let inspectable: IInspectable = std::mem::transmute(inspectable_ptr);
        let d3d_device: IDirect3DDevice = inspectable.cast()?;

        Ok((device, context, d3d_device))
    }
}

/// Create a GraphicsCaptureItem from an HWND
fn create_capture_item_for_window(hwnd: HWND) -> Result<GraphicsCaptureItem> {
    unsafe {
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = interop.CreateForWindow(hwnd)?;
        Ok(item)
    }
}

/// Copy texture data to a byte vector (BGRA format)
unsafe fn copy_texture_to_bytes(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
) -> Result<(Vec<u8>, u32, u32)> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    texture.GetDesc(&mut desc);

    // Create staging texture for CPU access
    let staging_desc = D3D11_TEXTURE2D_DESC {
        Width: desc.Width,
        Height: desc.Height,
        MipLevels: 1,
        ArraySize: 1,
        Format: desc.Format,
        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        BindFlags: Default::default(),
        CPUAccessFlags: 0x20000, // D3D11_CPU_ACCESS_READ
        MiscFlags: Default::default(),
    };

    let mut staging_texture: Option<ID3D11Texture2D> = None;
    device.CreateTexture2D(&staging_desc, None, Some(&mut staging_texture))?;
    let staging_texture = staging_texture.ok_or_else(|| Error::Internal("Failed to create staging texture".into()))?;

    // Copy to staging texture
    let src_resource: ID3D11Resource = texture.cast()?;
    let dst_resource: ID3D11Resource = staging_texture.cast()?;
    context.CopyResource(&dst_resource, &src_resource);

    // Map and read data
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    context.Map(&dst_resource, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

    let row_pitch = mapped.RowPitch as usize;
    let width = desc.Width as usize;
    let height = desc.Height as usize;
    let bytes_per_pixel = 4;

    let mut pixels = vec![0u8; width * height * bytes_per_pixel];

    let src_ptr = mapped.pData as *const u8;
    for y in 0..height {
        let src_row = src_ptr.add(y * row_pitch);
        let dst_row = pixels.as_mut_ptr().add(y * width * bytes_per_pixel);
        std::ptr::copy_nonoverlapping(src_row, dst_row, width * bytes_per_pixel);
    }

    context.Unmap(&dst_resource, 0);

    Ok((pixels, desc.Width, desc.Height))
}

/// Capture a single frame from a window using WGC
pub fn capture_window_frame(hwnd: HWND, max_width: u32, max_height: u32) -> Result<(Vec<u8>, u32, u32)> {
    let (device, context, d3d_device) = create_d3d11_device()?;

    // Create capture item
    let item = create_capture_item_for_window(hwnd)?;
    let size = item.Size()?;

    if size.Width <= 0 || size.Height <= 0 {
        return Err(Error::Internal("Invalid window size".into()));
    }

    // Create frame pool
    let frame_pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
        &d3d_device,
        DirectXPixelFormat::B8G8R8A8UIntNormalized,
        1,
        size,
    )?;

    // Captured frame data
    let captured_data: Arc<Mutex<Option<(Vec<u8>, u32, u32)>>> = Arc::new(Mutex::new(None));
    let captured_data_clone = captured_data.clone();
    let device_clone = device.clone();
    let context_clone = context.clone();

    // Set up frame arrived handler
    let handler = TypedEventHandler::new(
        move |frame_pool: &Option<Direct3D11CaptureFramePool>, _| {
            if let Some(pool) = frame_pool {
                if let Ok(frame) = pool.TryGetNextFrame() {
                    if let Ok(surface) = frame.Surface() {
                        // Get the D3D11 texture from the surface
                        if let Ok(access) = surface.cast::<IDirect3DDxgiInterfaceAccess>() {
                            unsafe {
                                if let Ok(texture) = access.GetInterface::<ID3D11Texture2D>() {
                                    // Read pixels from texture
                                    if let Ok(result) = copy_texture_to_bytes(&device_clone, &context_clone, &texture) {
                                        *captured_data_clone.lock() = Some(result);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Ok(())
        },
    );

    frame_pool.FrameArrived(&handler)?;

    // Create and start capture session
    let session = frame_pool.CreateCaptureSession(&item)?;
    session.StartCapture()?;

    // Wait for frame (with timeout)
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_millis(500);

    while start.elapsed() < timeout {
        if captured_data.lock().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    // Stop capture
    let _ = session.Close();
    let _ = frame_pool.Close();

    // Get captured data
    let data = captured_data.lock().take();

    match data {
        Some((pixels, width, height)) => {
            // Scale if needed
            if width > max_width || height > max_height {
                scale_image(&pixels, width, height, max_width, max_height)
            } else {
                Ok((pixels, width, height))
            }
        }
        None => Err(Error::Internal("Failed to capture frame (timeout)".into())),
    }
}

/// Scale image to fit within max dimensions while maintaining aspect ratio
/// Output dimensions are guaranteed to be divisible by 2 (required by H.264)
fn scale_image(
    pixels: &[u8],
    src_width: u32,
    src_height: u32,
    max_width: u32,
    max_height: u32,
) -> Result<(Vec<u8>, u32, u32)> {
    use image::{ImageBuffer, Rgba};

    let img: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(src_width, src_height, pixels.to_vec())
            .ok_or_else(|| Error::Internal("Failed to create image buffer".into()))?;

    // Calculate new dimensions
    let width_ratio = max_width as f32 / src_width as f32;
    let height_ratio = max_height as f32 / src_height as f32;
    let ratio = width_ratio.min(height_ratio).min(1.0);

    // Ensure dimensions are divisible by 2 (required by H.264)
    let new_width = (((src_width as f32 * ratio) as u32).max(2) / 2) * 2;
    let new_height = (((src_height as f32 * ratio) as u32).max(2) / 2) * 2;

    // Resize using the image crate
    let resized = image::imageops::resize(
        &img,
        new_width,
        new_height,
        image::imageops::FilterType::Triangle,
    );

    Ok((resized.into_raw(), new_width, new_height))
}

/// Resize image to exact target dimensions (ignores aspect ratio)
/// Used for video recording where encoder expects exact frame sizes
fn resize_to_exact(
    pixels: &[u8],
    src_width: u32,
    src_height: u32,
    target_width: u32,
    target_height: u32,
) -> Result<Vec<u8>> {
    use image::{ImageBuffer, Rgba};

    let img: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(src_width, src_height, pixels.to_vec())
            .ok_or_else(|| Error::Internal("Failed to create image buffer".into()))?;

    // Resize to exact target dimensions
    let resized = image::imageops::resize(
        &img,
        target_width,
        target_height,
        image::imageops::FilterType::Triangle,
    );

    Ok(resized.into_raw())
}

/// Encode BGRA pixels to PNG
pub fn encode_to_png(pixels: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    use image::{ImageBuffer, Rgba};

    // WGC outputs BGRA, convert to RGBA for PNG
    let mut rgba_pixels = pixels.to_vec();
    for chunk in rgba_pixels.chunks_mut(4) {
        chunk.swap(0, 2); // Swap B and R
    }

    let img: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(width, height, rgba_pixels)
            .ok_or_else(|| Error::Internal("Failed to create image buffer".into()))?;

    let mut png_data = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png_data);

    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| Error::Internal(format!("PNG encoding failed: {}", e)))?;

    Ok(png_data)
}

/// Streaming WGC capturer for continuous frame capture
pub struct WgcCapturer {
    #[allow(dead_code)]
    d3d_device: IDirect3DDevice,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    frame_pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    capture_width: u32,
    capture_height: u32,
    started: AtomicBool,
}

// Safety: WgcCapturer is only used from a single thread (the capture thread)
unsafe impl Send for WgcCapturer {}

impl WgcCapturer {
    /// Create a new WGC capturer for a window
    pub fn new(window_id: &str, capture_width: u32, capture_height: u32) -> Result<Self> {
        let hwnd = parse_hwnd(window_id)?;
        let (device, context, d3d_device) = create_d3d11_device()?;

        // Create capture item
        let item = create_capture_item_for_window(hwnd)?;
        let size = item.Size()?;

        if size.Width <= 0 || size.Height <= 0 {
            return Err(Error::Internal("Invalid window size".into()));
        }

        // Create frame pool with free-threaded model
        let frame_pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &d3d_device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2, // Double buffering
            size,
        )?;

        // Create capture session
        let session = frame_pool.CreateCaptureSession(&item)?;

        Ok(Self {
            d3d_device,
            device,
            context,
            frame_pool,
            session,
            capture_width,
            capture_height,
            started: AtomicBool::new(false),
        })
    }

    /// Start capturing frames
    pub fn start(&self) -> Result<()> {
        if !self.started.swap(true, Ordering::SeqCst) {
            self.session.StartCapture()?;
            tracing::info!("WGC capture started");
        }
        Ok(())
    }

    /// Get the latest captured frame (BGRA format)
    /// This method actively polls for the next frame
    pub fn get_frame(&self) -> Option<Vec<u8>> {
        if !self.started.load(Ordering::SeqCst) {
            return None;
        }

        // Try to get the next frame from the pool
        let frame = match self.frame_pool.TryGetNextFrame() {
            Ok(f) => f,
            Err(_) => return None,
        };

        let surface = match frame.Surface() {
            Ok(s) => s,
            Err(_) => return None,
        };

        // Get the D3D11 texture from the surface
        let access = match surface.cast::<IDirect3DDxgiInterfaceAccess>() {
            Ok(a) => a,
            Err(_) => return None,
        };

        unsafe {
            let texture: ID3D11Texture2D = match access.GetInterface() {
                Ok(t) => t,
                Err(_) => return None,
            };

            match copy_texture_to_bytes(&self.device, &self.context, &texture) {
                Ok((pixels, w, h)) => {
                    // Resize to exact target size if needed (encoder expects exact dimensions)
                    if w != self.capture_width || h != self.capture_height {
                        resize_to_exact(&pixels, w, h, self.capture_width, self.capture_height)
                            .ok()
                    } else {
                        Some(pixels)
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to copy texture: {}", e);
                    None
                }
            }
        }
    }

    /// Stop capturing
    pub fn stop(&self) -> Result<()> {
        if self.started.swap(false, Ordering::SeqCst) {
            let _ = self.session.Close();
            let _ = self.frame_pool.Close();
            tracing::info!("WGC capture stopped");
        }
        Ok(())
    }
}

impl Drop for WgcCapturer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn parse_hwnd(window_id: &str) -> Result<HWND> {
    let hwnd_value: isize = window_id
        .parse()
        .map_err(|_| Error::Internal(format!("Invalid window ID: {}", window_id)))?;
    Ok(HWND(hwnd_value as *mut std::ffi::c_void))
}

/// Check if Windows Graphics Capture is supported on this system
pub fn is_wgc_supported() -> bool {
    // WGC requires Windows 10 version 1803 (build 17134) or later
    create_d3d11_device().is_ok()
}
