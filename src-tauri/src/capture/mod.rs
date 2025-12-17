//! Screen capture module
//!
//! Platform-specific screen capture implementations.

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "windows")]
pub mod wgc;

#[cfg(target_os = "macos")]
pub mod macos;

pub mod session;

use crate::types::WindowInfo;
use crate::Result;

pub use session::{CapturedFrame, RecordingSession, SessionConfig, SessionStats};

/// Trait for screen capture implementations
pub trait ScreenCapture {
    /// List all capturable windows
    fn list_windows(&self) -> Result<Vec<WindowInfo>>;

    /// Get a thumbnail for a specific window
    fn get_thumbnail(&self, window_id: &str, max_width: u32, max_height: u32) -> Result<Vec<u8>>;

    /// Start capturing a window
    fn start_capture(&mut self, window_id: &str) -> Result<()>;

    /// Stop capturing
    fn stop_capture(&mut self) -> Result<()>;

    /// Check if currently capturing
    fn is_capturing(&self) -> bool;
}

/// Recording state machine
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingState {
    Idle,
    Recording,
    Paused,
    Stopping,
}

impl Default for RecordingState {
    fn default() -> Self {
        RecordingState::Idle
    }
}
