//! Tauri IPC command handlers

use crate::capture::{RecordingSession, SessionConfig};
use crate::capture::ScreenCapture;
use crate::project;
use crate::types::*;
use crate::Result;
use base64::Engine;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::Emitter;

// Global recording state
struct RecordingSessionState {
    project_id: Option<String>,
    window_id: Option<String>,
    window_title: String,
    app_name: String,
    width: u32,
    height: u32,
    start_time_ns: i64,
    audio_config: AudioConfig,
    /// The actual recording session
    session: Option<RecordingSession>,
    /// Recording tick thread stop flag
    tick_stop: Option<Arc<AtomicBool>>,
    /// Recording tick thread
    tick_thread: Option<std::thread::JoinHandle<()>>,
    /// Mouse event recorder (Windows)
    #[cfg(target_os = "windows")]
    mouse_recorder: Option<crate::events::mouse_windows::MouseEventRecorder>,
}

impl Default for RecordingSessionState {
    fn default() -> Self {
        Self {
            project_id: None,
            window_id: None,
            window_title: String::new(),
            app_name: String::new(),
            width: 0,
            height: 0,
            start_time_ns: 0,
            audio_config: AudioConfig::default(),
            session: None,
            tick_stop: None,
            tick_thread: None,
            #[cfg(target_os = "windows")]
            mouse_recorder: None,
        }
    }
}

static RECORDING_STATE: Lazy<Mutex<RecordingSessionState>> = Lazy::new(|| {
    Mutex::new(RecordingSessionState::default())
});

#[derive(Debug, Clone, serde::Serialize)]
struct RecordingTickPayload {
    elapsed_ns: i64,
    project_id: String,
}

// ============================================================================
// Window Management Commands
// ============================================================================

/// List all capturable windows
#[tauri::command]
pub async fn list_windows() -> Result<Vec<WindowInfo>> {
    tracing::debug!("list_windows called");

    #[cfg(target_os = "windows")]
    {
        let capture = crate::capture::windows::WindowsCapture::new();
        capture.list_windows()
    }

    #[cfg(target_os = "macos")]
    {
        let capture = crate::capture::macos::MacOSCapture::new();
        capture.list_windows()
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(vec![])
    }
}

/// Get a window thumbnail
#[tauri::command]
pub async fn get_window_thumbnail(params: GetThumbnailParams) -> Result<Thumbnail> {
    tracing::debug!("get_window_thumbnail called for window: {}", params.window_id);

    #[cfg(target_os = "windows")]
    {
        let capture = crate::capture::windows::WindowsCapture::new();
        let png_data = capture.get_thumbnail(&params.window_id, params.max_width, params.max_height)?;

        if png_data.is_empty() {
            return Ok(Thumbnail {
                data: String::new(),
                width: 0,
                height: 0,
            });
        }

        let base64_data = crate::capture::windows::encode_base64(&png_data);
        Ok(Thumbnail {
            data: base64_data,
            width: params.max_width,
            height: params.max_height,
        })
    }

    #[cfg(target_os = "macos")]
    {
        let capture = crate::capture::macos::MacOSCapture::new();
        let png_data = capture.get_thumbnail(&params.window_id, params.max_width, params.max_height)?;
        Ok(Thumbnail {
            data: String::new(), // TODO: base64 encode
            width: 0,
            height: 0,
        })
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(Thumbnail {
            data: String::new(),
            width: 0,
            height: 0,
        })
    }
}

// ============================================================================
// Recording Commands
// ============================================================================

/// Start recording a window
#[tauri::command]
pub async fn start_recording(app: tauri::AppHandle, params: StartRecordingParams) -> Result<RecordingStarted> {
    tracing::info!("start_recording called for window: {}", params.window_id);

    // Get window info
    let windows = list_windows().await?;
    let window_info = windows
        .iter()
        .find(|w| w.id == params.window_id)
        .ok_or_else(|| crate::Error::WindowNotFound(params.window_id.clone()))?;

    // Create project
    let project = Project::new(
        window_info.title.clone(),
        window_info.app_name.clone(),
        window_info.width,
        window_info.height,
        &params.audio,
    );

    let project_id = project.project_id.clone();
    let start_time_ns = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);

    // Create project directory and save
    let project_path = project::create_project_dir(&project_id)?;
    project::save_project(&project)?;

    // Save initial thumbnail
    if let Some(ref thumb) = window_info.thumbnail {
        let thumb_path = project_path.join("thumbnail.png");
        if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(thumb) {
            let _ = std::fs::write(&thumb_path, decoded);
        }
    }

    tracing::info!("Created project at: {:?}", project_path);

    // Ensure dimensions are divisible by 2 (required by H.264 encoder)
    let width = (window_info.width / 2) * 2;
    let height = (window_info.height / 2) * 2;

    // Create and start recording session
    let session_config = SessionConfig {
        window_id: params.window_id.clone(),
        output_dir: project_path.join("raw"),
        target_fps: 60,
        width,
        height,
    };

    let mut session = RecordingSession::new(session_config);
    session.start()?;

    let clock = session.clock_handle();

    // Start mouse event recording (Windows)
    #[cfg(target_os = "windows")]
    let mouse_recorder = {
        let events_path = project_path.join("meta").join("events.jsonl");
        let state_handle = session.state_handle();
        Some(crate::events::mouse_windows::MouseEventRecorder::start(
            &params.window_id,
            events_path,
            clock.clone(),
            state_handle,
        )?)
    };

    // Start recording tick events (UI timer).
    let tick_stop = Arc::new(AtomicBool::new(false));
    let tick_stop_thread = tick_stop.clone();
    let app_tick = app.clone();
    let project_id_tick = project_id.clone();
    let clock_tick = clock.clone();
    let tick_thread = std::thread::spawn(move || {
        while !tick_stop_thread.load(Ordering::SeqCst) {
            let elapsed_ns = clock_tick.lock().elapsed_ns();
            let _ = app_tick.emit(
                "recording_tick",
                RecordingTickPayload {
                    elapsed_ns,
                    project_id: project_id_tick.clone(),
                },
            );
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    // Store recording state
    {
        let mut state = RECORDING_STATE.lock();
        state.project_id = Some(project_id.clone());
        state.window_id = Some(params.window_id.clone());
        state.window_title = window_info.title.clone();
        state.app_name = window_info.app_name.clone();
        state.width = window_info.width;
        state.height = window_info.height;
        state.start_time_ns = start_time_ns;
        state.audio_config = params.audio.clone();
        state.session = Some(session);
        state.tick_stop = Some(tick_stop);
        state.tick_thread = Some(tick_thread);
        #[cfg(target_os = "windows")]
        {
            state.mouse_recorder = mouse_recorder;
        }
    }

    tracing::info!("Recording session started for project: {}", project_id);

    Ok(RecordingStarted {
        project_id,
        start_time_ns,
    })
}

/// Stop the current recording
#[tauri::command]
pub async fn stop_recording() -> Result<RecordingStopped> {
    tracing::info!("stop_recording called");

    // Get recording state and stop session
    let (project_id, duration_ns, stats) = {
        let mut state = RECORDING_STATE.lock();
        let project_id = state.project_id.take().unwrap_or_default();

        if project_id.is_empty() {
            return Err(crate::Error::Internal("No active recording".to_string()));
        }

        // Stop mouse recorder first so it flushes before we compute camera track/export.
        #[cfg(target_os = "windows")]
        if let Some(mut recorder) = state.mouse_recorder.take() {
            recorder.stop();
        }

        // Stop recording tick thread.
        if let Some(flag) = state.tick_stop.take() {
            flag.store(true, Ordering::SeqCst);
        }
        if let Some(handle) = state.tick_thread.take() {
            let _ = handle.join();
        }

        // Stop the recording session
        let stats = if let Some(ref mut session) = state.session {
            match session.stop() {
                Ok(s) => Some(s),
                Err(e) => {
                    tracing::warn!("Error stopping session: {}", e);
                    None
                }
            }
        } else {
            None
        };

        let duration_ns = stats.as_ref().map(|s| s.duration_ns).unwrap_or_else(|| {
            let end_time_ns = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
            end_time_ns - state.start_time_ns
        });

        // Reset state
        *state = RecordingSessionState::default();

        (project_id, duration_ns, stats)
    };

    // Update project with duration and stats
    let mut proj = project::load_project(&project_id)?;
    proj.recording.duration_ns = duration_ns;
    proj.updated_at = chrono::Utc::now().to_rfc3339();

    // Add recording stats if available
    if let Some(ref s) = stats {
        tracing::info!(
            "Recording stats - Frames: {}, Dropped: {}, FPS: {:.2}",
            s.frames_captured,
            s.frames_dropped,
            s.current_fps
        );
    }

    project::save_project(&proj)?;

    let project_path = project::get_project_path(&project_id);

    // Pre-compute camera track for export.
    if let Err(e) = crate::camera::generate_camera_track(&proj, &project_path) {
        tracing::warn!("Failed to generate camera track: {}", e);
    }

    tracing::info!("Recording stopped, duration: {}ms", duration_ns / 1_000_000);

    Ok(RecordingStopped {
        project_id,
        duration_ns,
        project_path: project_path.to_string_lossy().to_string(),
    })
}

/// Pause the current recording
#[tauri::command]
pub async fn pause_recording() -> Result<()> {
    tracing::info!("pause_recording called");

    let mut state = RECORDING_STATE.lock();
    if let Some(ref mut session) = state.session {
        session.pause()?;
    } else {
        return Err(crate::Error::Internal("No active recording".to_string()));
    }

    Ok(())
}

/// Resume the current recording
#[tauri::command]
pub async fn resume_recording() -> Result<()> {
    tracing::info!("resume_recording called");

    let mut state = RECORDING_STATE.lock();
    if let Some(ref mut session) = state.session {
        session.resume()?;
    } else {
        return Err(crate::Error::Internal("No active recording".to_string()));
    }

    Ok(())
}

/// Get the current recording status
#[tauri::command]
pub async fn get_recording_status() -> Result<RecordingStatus> {
    tracing::debug!("get_recording_status called");

    let state = RECORDING_STATE.lock();
    if let Some(ref session) = state.session {
        let session_state = session.state();
        let stats = session.stats();

        match session_state {
            crate::capture::RecordingState::Idle | crate::capture::RecordingState::Stopping => {
                Ok(RecordingStatus::Idle)
            }
            crate::capture::RecordingState::Recording => Ok(RecordingStatus::Recording {
                project_id: state.project_id.clone().unwrap_or_default(),
                start_time_ns: state.start_time_ns,
                elapsed_ns: stats.duration_ns,
                is_paused: false,
            }),
            crate::capture::RecordingState::Paused => Ok(RecordingStatus::Recording {
                project_id: state.project_id.clone().unwrap_or_default(),
                start_time_ns: state.start_time_ns,
                elapsed_ns: stats.duration_ns,
                is_paused: true,
            }),
        }
    } else {
        Ok(RecordingStatus::Idle)
    }
}

// ============================================================================
// Project Management Commands
// ============================================================================

/// List all projects
#[tauri::command]
pub async fn list_projects() -> Result<Vec<ProjectSummary>> {
    tracing::debug!("list_projects called");

    let project_ids = project::list_all_projects()?;
    let mut summaries = Vec::new();

    for project_id in project_ids {
        match project::load_project(&project_id) {
            Ok(proj) => {
                // Load thumbnail if exists
                let thumb_path = project::get_project_path(&project_id).join("thumbnail.png");
                let thumbnail = if thumb_path.exists() {
                    std::fs::read(&thumb_path)
                        .ok()
                        .map(|data| base64::engine::general_purpose::STANDARD.encode(&data))
                } else {
                    None
                };

                // Calculate disk size
                let project_path = project::get_project_path(&project_id);
                let disk_size = calculate_dir_size_safe(&project_path);

                summaries.push(ProjectSummary {
                    project_id: proj.project_id,
                    created_at: proj.created_at,
                    updated_at: proj.updated_at,
                    duration_ns: proj.recording.duration_ns,
                    window_title: proj.recording.window_title,
                    app_name: proj.recording.app_name,
                    thumbnail,
                    has_exports: !proj.exports.is_empty(),
                    disk_size_bytes: disk_size,
                });
            }
            Err(e) => {
                tracing::warn!("Failed to load project {}: {}", project_id, e);
            }
        }
    }

    Ok(summaries)
}

/// Open a project
#[tauri::command]
pub async fn open_project(project_id: String) -> Result<Project> {
    tracing::debug!("open_project called for: {}", project_id);
    project::load_project(&project_id)
}

/// Delete a project
#[tauri::command]
pub async fn delete_project(project_id: String) -> Result<u64> {
    tracing::info!("delete_project called for: {}", project_id);
    project::delete_project_dir(&project_id)
}

/// Open project folder in system file explorer
#[tauri::command]
pub async fn open_project_folder(project_id: String) -> Result<()> {
    tracing::debug!("open_project_folder called for: {}", project_id);
    let project_path = project::get_project_path(&project_id);

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(project_path.as_os_str())
            .spawn()?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(project_path.as_os_str())
            .spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(project_path.as_os_str())
            .spawn()?;
    }

    Ok(())
}

/// Save project settings
#[tauri::command]
pub async fn save_project_settings(params: SaveSettingsParams) -> Result<()> {
    tracing::debug!("save_project_settings called for: {}", params.project_id);
    let mut proj = project::load_project(&params.project_id)?;

    if let Some(edit) = params.edit {
        proj.edit = edit;
    }
    if let Some(render) = params.render {
        proj.render = render;
    }

    proj.updated_at = chrono::Utc::now().to_rfc3339();
    project::save_project(&proj)?;
    Ok(())
}

// ============================================================================
// Preview Commands
// ============================================================================

/// Get a preview frame at a specific time
#[tauri::command]
pub async fn get_preview_frame(params: GetFrameParams) -> Result<PreviewFrame> {
    tracing::debug!(
        "get_preview_frame called for project: {}, time: {}",
        params.project_id,
        params.time_ns
    );

    let project_path = project::get_project_path(&params.project_id);
    let raw_video = project_path.join("raw").join("raw.mp4");

    if raw_video.exists() {
        let time_seconds = (params.time_ns.max(0) as f64) / 1_000_000_000.0;
        let png_data = crate::encoder::FfmpegVideoEncoder::extract_png_frame(
            &raw_video,
            time_seconds,
            params.width,
            params.height,
        )?;

        let base64_data = base64::engine::general_purpose::STANDARD.encode(&png_data);
        if let Ok(img) = image::load_from_memory(&png_data) {
            return Ok(PreviewFrame {
                data: base64_data,
                width: img.width(),
                height: img.height(),
                time_ns: params.time_ns,
            });
        }

        return Ok(PreviewFrame {
            data: base64_data,
            width: params.width,
            height: params.height,
            time_ns: params.time_ns,
        });
    }

    // Fallback: return the thumbnail if we don't have a video yet.
    let thumb_path = project_path.join("thumbnail.png");
    if thumb_path.exists() {
        if let Ok(data) = std::fs::read(&thumb_path) {
            let base64_data = base64::engine::general_purpose::STANDARD.encode(&data);
            if let Ok(img) = image::open(&thumb_path) {
                return Ok(PreviewFrame {
                    data: base64_data,
                    width: img.width(),
                    height: img.height(),
                    time_ns: params.time_ns,
                });
            }
        }
    }

    Ok(PreviewFrame {
        data: String::new(),
        width: 0,
        height: 0,
        time_ns: params.time_ns,
    })
}

// ============================================================================
// Export Commands
// ============================================================================

/// Start an export
#[tauri::command]
pub async fn start_export(app: tauri::AppHandle, params: StartExportParams) -> Result<ExportStarted> {
    tracing::info!("start_export called for project: {}", params.project_id);
    crate::export::start_export(app, params)
}

/// Cancel an export
#[tauri::command]
pub async fn cancel_export(export_id: String) -> Result<()> {
    tracing::info!("cancel_export called for: {}", export_id);
    crate::export::cancel_export(&export_id)
}

/// Get export status
#[tauri::command]
pub async fn get_export_status(export_id: String) -> Result<ExportStatus> {
    tracing::debug!("get_export_status called for: {}", export_id);
    crate::export::get_export_status(&export_id)
}

// ============================================================================
// Permission Commands (macOS)
// ============================================================================

/// Check all permission statuses
#[tauri::command]
pub async fn check_permissions() -> Result<PermissionStatus> {
    tracing::debug!("check_permissions called");
    // TODO: Implement platform-specific permission checking
    Ok(PermissionStatus {
        screen_recording: PermissionState::NotDetermined,
        microphone: PermissionState::NotDetermined,
        input_monitoring: PermissionState::NotDetermined,
    })
}

/// Request a specific permission
#[tauri::command]
pub async fn request_permission(permission: PermissionType) -> Result<PermissionRequestResult> {
    tracing::info!("request_permission called for: {:?}", permission);
    // TODO: Implement permission request
    Ok(PermissionRequestResult { granted: false })
}

/// Open system settings for a specific permission
#[tauri::command]
pub async fn open_permission_settings(permission: PermissionType) -> Result<()> {
    tracing::debug!("open_permission_settings called for: {:?}", permission);
    // TODO: Implement settings opening
    Ok(())
}

// ============================================================================
// Audio Device Commands
// ============================================================================

/// List available audio devices
#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<AudioDevice>> {
    tracing::debug!("list_audio_devices called");
    // TODO: Implement audio device listing
    Ok(vec![])
}

// ============================================================================
// Settings Commands
// ============================================================================

/// Get the settings file path
fn get_settings_file_path() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(video_dir) = dirs::video_dir() {
            return video_dir.join("智录屏").join("settings.json");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            return home.join("Movies").join("智录屏").join("settings.json");
        }
    }
    std::path::PathBuf::from("settings.json")
}

/// Get the default output path
fn get_default_output_path() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Some(video_dir) = dirs::video_dir() {
            return video_dir.join("智录屏").join("Exports").to_string_lossy().to_string();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            return home
                .join("Movies")
                .join("智录屏")
                .join("Exports")
                .to_string_lossy()
                .to_string();
        }
    }
    "Exports".to_string()
}

/// Load settings from file
fn load_settings_from_file() -> AppSettings {
    let settings_path = get_settings_file_path();
    if settings_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&settings_path) {
            if let Ok(settings) = serde_json::from_str::<AppSettings>(&content) {
                return settings;
            }
        }
    }
    // Return default settings if file doesn't exist or parse fails
    AppSettings {
        shortcuts: ShortcutsConfig::default(),
        default_render: RenderSettings::default(),
        projects_path: get_default_projects_path(),
        default_output_path: get_default_output_path(),
    }
}

/// Save settings to file
fn save_settings_to_file(settings: &AppSettings) -> crate::Result<()> {
    let settings_path = get_settings_file_path();
    // Ensure parent directory exists
    if let Some(parent) = settings_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| crate::Error::Internal(format!("Failed to serialize settings: {}", e)))?;
    std::fs::write(&settings_path, content)?;
    Ok(())
}

/// Get application settings
#[tauri::command]
pub async fn get_settings() -> Result<AppSettings> {
    tracing::debug!("get_settings called");
    Ok(load_settings_from_file())
}

/// Update application settings
#[tauri::command]
pub async fn update_settings(params: UpdateSettingsParams) -> Result<()> {
    tracing::debug!("update_settings called");
    let mut settings = load_settings_from_file();

    if let Some(shortcuts) = params.shortcuts {
        settings.shortcuts = shortcuts;
    }
    if let Some(default_render) = params.default_render {
        settings.default_render = default_render;
    }
    if let Some(projects_path) = params.projects_path {
        settings.projects_path = projects_path;
    }
    if let Some(default_output_path) = params.default_output_path {
        settings.default_output_path = default_output_path;
    }

    save_settings_to_file(&settings)?;
    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn get_default_projects_path() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Some(home) = dirs::video_dir() {
            return home.join("智录屏").join("Projects").to_string_lossy().to_string();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            return home
                .join("Movies")
                .join("智录屏")
                .join("Projects")
                .to_string_lossy()
                .to_string();
        }
    }
    "Projects".to_string()
}

/// Calculate directory size, returning 0 on error
fn calculate_dir_size_safe(path: &Path) -> u64 {
    fn calc_recursive(path: &Path) -> u64 {
        let mut size = 0;
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_file() {
                    size += std::fs::metadata(&entry_path).map(|m| m.len()).unwrap_or(0);
                } else if entry_path.is_dir() {
                    size += calc_recursive(&entry_path);
                }
            }
        }
        size
    }
    calc_recursive(path)
}
