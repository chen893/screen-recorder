//! Core types for the screen recorder application

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Window Types
// ============================================================================

/// Information about a capturable window
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowInfo {
    /// Platform-specific window identifier
    pub id: String,
    /// Window title
    pub title: String,
    /// Application name
    pub app_name: String,
    /// Base64 encoded application icon (PNG)
    pub app_icon: Option<String>,
    /// Base64 encoded window thumbnail (PNG)
    pub thumbnail: Option<String>,
    /// Window width in pixels
    pub width: u32,
    /// Window height in pixels
    pub height: u32,
}

/// Window thumbnail request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetThumbnailParams {
    pub window_id: String,
    pub max_width: u32,
    pub max_height: u32,
}

/// Window thumbnail response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thumbnail {
    /// Base64 encoded PNG data
    pub data: String,
    pub width: u32,
    pub height: u32,
}

// ============================================================================
// Recording Types
// ============================================================================

/// Audio recording configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub microphone: bool,
    pub microphone_device_id: Option<String>,
    pub system_audio: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        AudioConfig {
            microphone: false,
            microphone_device_id: None,
            system_audio: true,
        }
    }
}

/// Parameters for starting a recording
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartRecordingParams {
    pub window_id: String,
    pub audio: AudioConfig,
}

/// Response when recording starts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingStarted {
    pub project_id: String,
    pub start_time_ns: i64,
}

/// Response when recording stops
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingStopped {
    pub project_id: String,
    pub duration_ns: i64,
    pub project_path: String,
}

/// Current recording status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum RecordingStatus {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "recording")]
    Recording {
        project_id: String,
        start_time_ns: i64,
        elapsed_ns: i64,
        is_paused: bool,
    },
}

// ============================================================================
// Project Types
// ============================================================================

/// Resolution preset for export
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionPreset {
    #[serde(rename = "720p")]
    P720,
    #[serde(rename = "1080p")]
    P1080,
    #[serde(rename = "original")]
    Original,
}

/// Template identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateId {
    CleanLight,
    DarkStudio,
    BlurBackdrop,
}

impl Default for TemplateId {
    fn default() -> Self {
        TemplateId::CleanLight
    }
}

/// Camera follow strength
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraStrength {
    Soft,
    Balanced,
    Strong,
}

impl Default for CameraStrength {
    fn default() -> Self {
        CameraStrength::Balanced
    }
}

/// Cursor size option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorSize {
    Small,
    Medium,
    Large,
}

impl Default for CursorSize {
    fn default() -> Self {
        CursorSize::Medium
    }
}

/// Cursor color option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorColor {
    White,
    Black,
}

impl Default for CursorColor {
    fn default() -> Self {
        CursorColor::White
    }
}

/// Recording information stored in project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingInfo {
    pub duration_ns: i64,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub has_cursor: bool,
    pub window_title: String,
    pub app_name: String,
}

/// Audio information stored in project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioInfo {
    pub has_microphone: bool,
    pub microphone_device: Option<String>,
    pub has_system_audio: bool,
    pub sample_rate: u32,
}

/// Edit settings (trim points)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditSettings {
    pub trim_in_ns: i64,
    pub trim_out_ns: i64,
}

/// Render settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderSettings {
    pub template_id: TemplateId,
    pub camera_strength: CameraStrength,
    pub click_effect: bool,
    pub cursor_size: CursorSize,
    pub cursor_color: CursorColor,
}

impl Default for RenderSettings {
    fn default() -> Self {
        RenderSettings {
            template_id: TemplateId::default(),
            camera_strength: CameraStrength::default(),
            click_effect: true,
            cursor_size: CursorSize::default(),
            cursor_color: CursorColor::default(),
        }
    }
}

/// Export record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRecord {
    pub timestamp: String,
    pub preset: ResolutionPreset,
    pub file_name: String,
    pub file_size_bytes: u64,
    pub duration_ns: i64,
}

/// Complete project data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub project_version: String,
    pub project_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub recording: RecordingInfo,
    pub audio: AudioInfo,
    pub edit: EditSettings,
    pub render: RenderSettings,
    pub exports: Vec<ExportRecord>,
}

impl Project {
    pub fn new(
        window_title: String,
        app_name: String,
        width: u32,
        height: u32,
        audio_config: &AudioConfig,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Project {
            project_version: "1.0".to_string(),
            project_id: Uuid::new_v4().to_string(),
            created_at: now.clone(),
            updated_at: now,
            recording: RecordingInfo {
                duration_ns: 0,
                fps: 60,
                width,
                height,
                has_cursor: false,
                window_title,
                app_name,
            },
            audio: AudioInfo {
                has_microphone: audio_config.microphone,
                microphone_device: audio_config.microphone_device_id.clone(),
                has_system_audio: audio_config.system_audio,
                sample_rate: 48000,
            },
            edit: EditSettings {
                trim_in_ns: 0,
                trim_out_ns: 0,
            },
            render: RenderSettings::default(),
            exports: vec![],
        }
    }
}

/// Project summary for list view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub project_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub duration_ns: i64,
    pub window_title: String,
    pub app_name: String,
    pub thumbnail: Option<String>,
    pub has_exports: bool,
    pub disk_size_bytes: u64,
}

// ============================================================================
// Export Types
// ============================================================================

/// Parameters for starting an export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartExportParams {
    pub project_id: String,
    pub preset: ResolutionPreset,
    pub output_path: Option<String>,
}

/// Response when export starts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportStarted {
    pub export_id: String,
    pub estimated_duration_seconds: f64,
}

/// Export progress event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProgressEvent {
    pub export_id: String,
    pub progress: f64,
    pub eta_seconds: f64,
    pub current_frame: u64,
    pub total_frames: u64,
}

/// Export completed event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportCompletedEvent {
    pub export_id: String,
    pub output_path: String,
    pub file_size_bytes: u64,
    pub duration_seconds: f64,
}

/// Export error event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportErrorEvent {
    pub export_id: String,
    pub error: String,
}

/// Export status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ExportStatus {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "exporting")]
    Exporting {
        progress: f64,
        eta_seconds: f64,
    },
    #[serde(rename = "completed")]
    Completed {
        output_path: String,
    },
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "error")]
    Error {
        message: String,
    },
}

// ============================================================================
// Permission Types (macOS)
// ============================================================================

/// Permission type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionType {
    ScreenRecording,
    Microphone,
    InputMonitoring,
}

/// Permission status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionState {
    Granted,
    Denied,
    NotDetermined,
}

/// All permissions status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionStatus {
    pub screen_recording: PermissionState,
    pub microphone: PermissionState,
    pub input_monitoring: PermissionState,
}

/// Permission request result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequestResult {
    pub granted: bool,
}

// ============================================================================
// Audio Device Types
// ============================================================================

/// Audio device type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioDeviceType {
    Microphone,
    System,
}

/// Audio device information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub device_type: AudioDeviceType,
}

// ============================================================================
// Settings Types
// ============================================================================

/// Keyboard shortcuts configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutsConfig {
    pub start_stop: String,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        ShortcutsConfig {
            start_stop: "Ctrl+Shift+2".to_string(),
        }
    }
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub shortcuts: ShortcutsConfig,
    pub default_render: RenderSettings,
    pub projects_path: String,
    pub default_output_path: String,
}

/// Parameters for updating settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSettingsParams {
    pub shortcuts: Option<ShortcutsConfig>,
    pub default_render: Option<RenderSettings>,
    pub projects_path: Option<String>,
    pub default_output_path: Option<String>,
}

// ============================================================================
// Preview Types
// ============================================================================

/// Parameters for getting a preview frame
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFrameParams {
    pub project_id: String,
    pub time_ns: i64,
    pub width: u32,
    pub height: u32,
}

/// Preview frame response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewFrame {
    /// Base64 encoded PNG data
    pub data: String,
    pub width: u32,
    pub height: u32,
    pub time_ns: i64,
}

/// Parameters for saving project settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSettingsParams {
    pub project_id: String,
    pub edit: Option<EditSettings>,
    pub render: Option<RenderSettings>,
}
