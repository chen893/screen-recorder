/**
 * Core types for the screen recorder application
 * These types mirror the Rust types defined in src-tauri/src/types.rs
 */

// ============================================================================
// Window Types
// ============================================================================

/** Information about a capturable window */
export interface WindowInfo {
  /** Platform-specific window identifier */
  id: string;
  /** Window title */
  title: string;
  /** Application name */
  app_name: string;
  /** Base64 encoded application icon (PNG) */
  app_icon: string | null;
  /** Base64 encoded window thumbnail (PNG) */
  thumbnail: string | null;
  /** Window width in pixels */
  width: number;
  /** Window height in pixels */
  height: number;
}

/** Window thumbnail request parameters */
export interface GetThumbnailParams {
  window_id: string;
  max_width: number;
  max_height: number;
}

/** Window thumbnail response */
export interface Thumbnail {
  /** Base64 encoded PNG data */
  data: string;
  width: number;
  height: number;
}

// ============================================================================
// Recording Types
// ============================================================================

/** Audio recording configuration */
export interface AudioConfig {
  microphone: boolean;
  microphone_device_id: string | null;
  system_audio: boolean;
}

/** Parameters for starting a recording */
export interface StartRecordingParams {
  window_id: string;
  audio: AudioConfig;
}

/** Response when recording starts */
export interface RecordingStarted {
  project_id: string;
  start_time_ns: number;
}

/** Response when recording stops */
export interface RecordingStopped {
  project_id: string;
  duration_ns: number;
  project_path: string;
}

/** Recording status - idle state */
export interface RecordingStatusIdle {
  status: "idle";
}

/** Recording status - recording state */
export interface RecordingStatusRecording {
  status: "recording";
  project_id: string;
  start_time_ns: number;
  elapsed_ns: number;
  is_paused: boolean;
}

/** Current recording status */
export type RecordingStatus = RecordingStatusIdle | RecordingStatusRecording;

// ============================================================================
// Project Types
// ============================================================================

/** Resolution preset for export */
export type ResolutionPreset = "720p" | "1080p" | "original";

/** Template identifier */
export type TemplateId = "clean_light" | "dark_studio" | "blur_backdrop";

/** Camera follow strength */
export type CameraStrength = "soft" | "balanced" | "strong";

/** Cursor size option */
export type CursorSize = "small" | "medium" | "large";

/** Cursor color option */
export type CursorColor = "white" | "black";

/** Recording information stored in project */
export interface RecordingInfo {
  duration_ns: number;
  fps: number;
  width: number;
  height: number;
  has_cursor: boolean;
  window_title: string;
  app_name: string;
}

/** Audio information stored in project */
export interface AudioInfo {
  has_microphone: boolean;
  microphone_device: string | null;
  has_system_audio: boolean;
  sample_rate: number;
}

/** Edit settings (trim points) */
export interface EditSettings {
  trim_in_ns: number;
  trim_out_ns: number;
}

/** Render settings */
export interface RenderSettings {
  template_id: TemplateId;
  camera_strength: CameraStrength;
  click_effect: boolean;
  cursor_size: CursorSize;
  cursor_color: CursorColor;
}

/** Export record */
export interface ExportRecord {
  timestamp: string;
  preset: ResolutionPreset;
  file_name: string;
  file_size_bytes: number;
  duration_ns: number;
}

/** Complete project data */
export interface Project {
  project_version: string;
  project_id: string;
  created_at: string;
  updated_at: string;
  recording: RecordingInfo;
  audio: AudioInfo;
  edit: EditSettings;
  render: RenderSettings;
  exports: ExportRecord[];
}

/** Project summary for list view */
export interface ProjectSummary {
  project_id: string;
  created_at: string;
  updated_at: string;
  duration_ns: number;
  window_title: string;
  app_name: string;
  thumbnail: string | null;
  has_exports: boolean;
  disk_size_bytes: number;
}

// ============================================================================
// Export Types
// ============================================================================

/** Parameters for starting an export */
export interface StartExportParams {
  project_id: string;
  preset: ResolutionPreset;
  output_path: string | null;
}

/** Response when export starts */
export interface ExportStarted {
  export_id: string;
  estimated_duration_seconds: number;
}

/** Export progress event */
export interface ExportProgressEvent {
  export_id: string;
  progress: number;
  eta_seconds: number;
  current_frame: number;
  total_frames: number;
}

/** Export completed event */
export interface ExportCompletedEvent {
  export_id: string;
  output_path: string;
  file_size_bytes: number;
  duration_seconds: number;
}

/** Export error event */
export interface ExportErrorEvent {
  export_id: string;
  error: string;
}

/** Export status - idle */
export interface ExportStatusIdle {
  status: "idle";
}

/** Export status - exporting */
export interface ExportStatusExporting {
  status: "exporting";
  progress: number;
  eta_seconds: number;
}

/** Export status - completed */
export interface ExportStatusCompleted {
  status: "completed";
  output_path: string;
}

/** Export status - cancelled */
export interface ExportStatusCancelled {
  status: "cancelled";
}

/** Export status - error */
export interface ExportStatusError {
  status: "error";
  message: string;
}

/** Export status */
export type ExportStatus =
  | ExportStatusIdle
  | ExportStatusExporting
  | ExportStatusCompleted
  | ExportStatusCancelled
  | ExportStatusError;

// ============================================================================
// Permission Types (macOS)
// ============================================================================

/** Permission type */
export type PermissionType =
  | "screen_recording"
  | "microphone"
  | "input_monitoring";

/** Permission status */
export type PermissionState = "granted" | "denied" | "not_determined";

/** All permissions status */
export interface PermissionStatus {
  screen_recording: PermissionState;
  microphone: PermissionState;
  input_monitoring: PermissionState;
}

/** Permission request result */
export interface PermissionRequestResult {
  granted: boolean;
}

// ============================================================================
// Audio Device Types
// ============================================================================

/** Audio device type */
export type AudioDeviceType = "microphone" | "system";

/** Audio device information */
export interface AudioDevice {
  id: string;
  name: string;
  is_default: boolean;
  device_type: AudioDeviceType;
}

// ============================================================================
// Settings Types
// ============================================================================

/** Keyboard shortcuts configuration */
export interface ShortcutsConfig {
  start_stop: string;
}

/** Application settings */
export interface AppSettings {
  shortcuts: ShortcutsConfig;
  default_render: RenderSettings;
  projects_path: string;
  default_output_path: string;
}

/** Parameters for updating settings */
export interface UpdateSettingsParams {
  shortcuts?: ShortcutsConfig;
  default_render?: RenderSettings;
  projects_path?: string;
  default_output_path?: string;
}

// ============================================================================
// Preview Types
// ============================================================================

/** Parameters for getting a preview frame */
export interface GetFrameParams {
  project_id: string;
  time_ns: number;
  width: number;
  height: number;
}

/** Preview frame response */
export interface PreviewFrame {
  /** Base64 encoded PNG data */
  data: string;
  width: number;
  height: number;
  time_ns: number;
}

/** Parameters for saving project settings */
export interface SaveSettingsParams {
  project_id: string;
  edit?: EditSettings;
  render?: RenderSettings;
}

// ============================================================================
// IPC Error Types
// ============================================================================

/** IPC error from backend */
export interface IpcError {
  code: string;
  message: string;
}

// ============================================================================
// Event Types (for JSONL event track)
// ============================================================================

/** Mouse move event */
export interface MouseMoveEvent {
  t_ns: number;
  type: "mouse_move";
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

/** Mouse button event */
export interface MouseButtonEvent {
  t_ns: number;
  type: "mouse_down" | "mouse_up";
  button: string;
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

/** Scroll event */
export interface ScrollEvent {
  t_ns: number;
  type: "scroll";
  delta_x: number;
  delta_y: number;
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

/** Window geometry change event */
export interface WindowGeometryEvent {
  t_ns: number;
  type: "window_geometry";
  x: number;
  y: number;
  width: number;
  height: number;
}

/** All event track event types */
export type TrackEvent =
  | MouseMoveEvent
  | MouseButtonEvent
  | ScrollEvent
  | WindowGeometryEvent;

// ============================================================================
// Default Values
// ============================================================================

export const DEFAULT_RENDER_SETTINGS: RenderSettings = {
  template_id: "clean_light",
  camera_strength: "balanced",
  click_effect: true,
  cursor_size: "medium",
  cursor_color: "white",
};

export const DEFAULT_AUDIO_CONFIG: AudioConfig = {
  microphone: false,
  microphone_device_id: null,
  system_audio: false,
};

export const DEFAULT_SHORTCUTS: ShortcutsConfig = {
  start_stop: "Ctrl+Shift+2",
};
