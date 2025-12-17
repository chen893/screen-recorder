/**
 * Tauri IPC Bridge Service
 *
 * Provides typed wrappers around Tauri invoke calls for communication
 * with the Rust backend.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import type {
  WindowInfo,
  GetThumbnailParams,
  Thumbnail,
  StartRecordingParams,
  RecordingStarted,
  RecordingStopped,
  RecordingStatus,
  ProjectSummary,
  Project,
  SaveSettingsParams,
  GetFrameParams,
  PreviewFrame,
  StartExportParams,
  ExportStarted,
  ExportStatus,
  ExportProgressEvent,
  ExportCompletedEvent,
  ExportErrorEvent,
  PermissionStatus,
  PermissionType,
  PermissionRequestResult,
  AudioDevice,
  AppSettings,
  UpdateSettingsParams,
} from "@/types";

// ============================================================================
// Window Management
// ============================================================================

/**
 * List all capturable windows
 */
export async function listWindows(): Promise<WindowInfo[]> {
  return invoke<WindowInfo[]>("list_windows");
}

/**
 * Get a thumbnail for a specific window
 */
export async function getWindowThumbnail(
  params: GetThumbnailParams
): Promise<Thumbnail> {
  return invoke<Thumbnail>("get_window_thumbnail", { params });
}

// ============================================================================
// Recording Control
// ============================================================================

/**
 * Start recording a window
 */
export async function startRecording(
  params: StartRecordingParams
): Promise<RecordingStarted> {
  return invoke<RecordingStarted>("start_recording", { params });
}

/**
 * Stop the current recording
 */
export async function stopRecording(): Promise<RecordingStopped> {
  return invoke<RecordingStopped>("stop_recording");
}

/**
 * Pause the current recording
 */
export async function pauseRecording(): Promise<void> {
  return invoke<void>("pause_recording");
}

/**
 * Resume the current recording
 */
export async function resumeRecording(): Promise<void> {
  return invoke<void>("resume_recording");
}

/**
 * Get the current recording status
 */
export async function getRecordingStatus(): Promise<RecordingStatus> {
  return invoke<RecordingStatus>("get_recording_status");
}

// ============================================================================
// Project Management
// ============================================================================

/**
 * List all projects
 */
export async function listProjects(): Promise<ProjectSummary[]> {
  return invoke<ProjectSummary[]>("list_projects");
}

/**
 * Open a project by ID
 */
export async function openProject(projectId: string): Promise<Project> {
  return invoke<Project>("open_project", { projectId });
}

/**
 * Delete a project by ID
 * @returns The size of the deleted project in bytes
 */
export async function deleteProject(projectId: string): Promise<number> {
  return invoke<number>("delete_project", { projectId });
}

/**
 * Open project folder in system file explorer
 */
export async function openProjectFolder(projectId: string): Promise<void> {
  return invoke<void>("open_project_folder", { projectId });
}

/**
 * Save project settings
 */
export async function saveProjectSettings(
  params: SaveSettingsParams
): Promise<void> {
  return invoke<void>("save_project_settings", { params });
}

// ============================================================================
// Preview
// ============================================================================

/**
 * Get a preview frame at a specific time
 */
export async function getPreviewFrame(
  params: GetFrameParams
): Promise<PreviewFrame> {
  return invoke<PreviewFrame>("get_preview_frame", { params });
}

// ============================================================================
// Export
// ============================================================================

/**
 * Start an export
 */
export async function startExport(
  params: StartExportParams
): Promise<ExportStarted> {
  return invoke<ExportStarted>("start_export", { params });
}

/**
 * Cancel an export
 */
export async function cancelExport(exportId: string): Promise<void> {
  return invoke<void>("cancel_export", { exportId });
}

/**
 * Get export status
 */
export async function getExportStatus(exportId: string): Promise<ExportStatus> {
  return invoke<ExportStatus>("get_export_status", { exportId });
}

// ============================================================================
// Permissions (macOS)
// ============================================================================

/**
 * Check all permission statuses
 */
export async function checkPermissions(): Promise<PermissionStatus> {
  return invoke<PermissionStatus>("check_permissions");
}

/**
 * Request a specific permission
 */
export async function requestPermission(
  permission: PermissionType
): Promise<PermissionRequestResult> {
  return invoke<PermissionRequestResult>("request_permission", { permission });
}

/**
 * Open system settings for a specific permission
 */
export async function openPermissionSettings(
  permission: PermissionType
): Promise<void> {
  return invoke<void>("open_permission_settings", { permission });
}

// ============================================================================
// Audio Devices
// ============================================================================

/**
 * List available audio devices
 */
export async function listAudioDevices(): Promise<AudioDevice[]> {
  return invoke<AudioDevice[]>("list_audio_devices");
}

// ============================================================================
// Application Settings
// ============================================================================

/**
 * Get application settings
 */
export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

/**
 * Update application settings
 */
export async function updateSettings(
  params: UpdateSettingsParams
): Promise<void> {
  return invoke<void>("update_settings", { params });
}

// ============================================================================
// Event Listeners
// ============================================================================

/**
 * Recording tick event payload
 */
export interface RecordingTickPayload {
  elapsed_ns: number;
  project_id: string;
}

/**
 * Listen for recording tick events
 */
export async function onRecordingTick(
  callback: (payload: RecordingTickPayload) => void
): Promise<UnlistenFn> {
  return listen<RecordingTickPayload>("recording_tick", (event) => {
    callback(event.payload);
  });
}

/**
 * Listen for export progress events
 */
export async function onExportProgress(
  callback: (payload: ExportProgressEvent) => void
): Promise<UnlistenFn> {
  return listen<ExportProgressEvent>("export_progress", (event) => {
    callback(event.payload);
  });
}

/**
 * Listen for export completed events
 */
export async function onExportCompleted(
  callback: (payload: ExportCompletedEvent) => void
): Promise<UnlistenFn> {
  return listen<ExportCompletedEvent>("export_completed", (event) => {
    callback(event.payload);
  });
}

/**
 * Listen for export error events
 */
export async function onExportError(
  callback: (payload: ExportErrorEvent) => void
): Promise<UnlistenFn> {
  return listen<ExportErrorEvent>("export_error", (event) => {
    callback(event.payload);
  });
}

/**
 * Listen for recording stopped events (e.g., when target window closes)
 */
export async function onRecordingStopped(
  callback: (payload: RecordingStopped) => void
): Promise<UnlistenFn> {
  return listen<RecordingStopped>("recording_stopped", (event) => {
    callback(event.payload);
  });
}

// ============================================================================
// Utility Types
// ============================================================================

/**
 * Generic error handler for IPC calls
 */
export function handleIpcError(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    const err = error as { code?: string; message?: string };
    if (err.message) {
      return err.message;
    }
    if (err.code) {
      return `Error: ${err.code}`;
    }
  }
  return String(error);
}
