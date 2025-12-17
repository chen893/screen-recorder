//! macOS screen capture implementation using ScreenCaptureKit

use crate::types::WindowInfo;
use crate::Result;

/// macOS screen capture implementation
pub struct MacOSCapture {
    is_capturing: bool,
}

impl MacOSCapture {
    pub fn new() -> Self {
        MacOSCapture {
            is_capturing: false,
        }
    }
}

impl super::ScreenCapture for MacOSCapture {
    fn list_windows(&self) -> Result<Vec<WindowInfo>> {
        // TODO: Implement using ScreenCaptureKit
        tracing::debug!("Listing windows on macOS");
        Ok(vec![])
    }

    fn get_thumbnail(&self, window_id: &str, max_width: u32, max_height: u32) -> Result<Vec<u8>> {
        // TODO: Implement thumbnail capture
        tracing::debug!(
            "Getting thumbnail for window {} ({}x{})",
            window_id,
            max_width,
            max_height
        );
        Ok(vec![])
    }

    fn start_capture(&mut self, window_id: &str) -> Result<()> {
        // TODO: Implement capture start
        tracing::info!("Starting capture for window {}", window_id);
        self.is_capturing = true;
        Ok(())
    }

    fn stop_capture(&mut self) -> Result<()> {
        // TODO: Implement capture stop
        tracing::info!("Stopping capture");
        self.is_capturing = false;
        Ok(())
    }

    fn is_capturing(&self) -> bool {
        self.is_capturing
    }
}
