//! Error types for the screen recorder application

use serde::Serialize;
use thiserror::Error;

/// Application-wide error type
#[derive(Debug, Error)]
pub enum Error {
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Window not found: {0}")]
    WindowNotFound(String),

    #[error("Project not found: {0}")]
    ProjectNotFound(String),

    #[error("Invalid project: {0}")]
    InvalidProject(String),

    #[error("Already recording")]
    AlreadyRecording,

    #[error("Not recording")]
    NotRecording,

    #[error("Already paused")]
    AlreadyPaused,

    #[error("Not paused")]
    NotPaused,

    #[error("Export in progress")]
    ExportInProgress,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Encoding error: {0}")]
    EncodingError(String),

    #[error("Hardware not available: {0}")]
    HardwareNotAvailable(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Tauri error: {0}")]
    Tauri(#[from] tauri::Error),

    #[error("Windows API error: {0}")]
    #[cfg(target_os = "windows")]
    WindowsApi(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

#[cfg(target_os = "windows")]
impl From<windows::core::Error> for Error {
    fn from(err: windows::core::Error) -> Self {
        Error::WindowsApi(err.to_string())
    }
}

/// Serializable error for IPC
#[derive(Debug, Serialize)]
pub struct IpcError {
    pub code: String,
    pub message: String,
}

impl From<Error> for IpcError {
    fn from(err: Error) -> Self {
        let code = match &err {
            Error::PermissionDenied(_) => "permission_denied",
            Error::WindowNotFound(_) => "window_not_found",
            Error::ProjectNotFound(_) => "project_not_found",
            Error::InvalidProject(_) => "invalid_project",
            Error::AlreadyRecording => "already_recording",
            Error::NotRecording => "not_recording",
            Error::AlreadyPaused => "already_paused",
            Error::NotPaused => "not_paused",
            Error::ExportInProgress => "export_in_progress",
            Error::Io(_) => "io_error",
            Error::EncodingError(_) => "encoding_error",
            Error::HardwareNotAvailable(_) => "hardware_not_available",
            Error::Serialization(_) => "serialization_error",
            Error::Tauri(_) => "tauri_error",
            #[cfg(target_os = "windows")]
            Error::WindowsApi(_) => "windows_api_error",
            Error::Internal(_) => "internal_error",
        };

        IpcError {
            code: code.to_string(),
            message: err.to_string(),
        }
    }
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        IpcError::from(self.clone_error()).serialize(serializer)
    }
}

impl Error {
    fn clone_error(&self) -> Error {
        match self {
            Error::PermissionDenied(s) => Error::PermissionDenied(s.clone()),
            Error::WindowNotFound(s) => Error::WindowNotFound(s.clone()),
            Error::ProjectNotFound(s) => Error::ProjectNotFound(s.clone()),
            Error::InvalidProject(s) => Error::InvalidProject(s.clone()),
            Error::AlreadyRecording => Error::AlreadyRecording,
            Error::NotRecording => Error::NotRecording,
            Error::AlreadyPaused => Error::AlreadyPaused,
            Error::NotPaused => Error::NotPaused,
            Error::ExportInProgress => Error::ExportInProgress,
            Error::Io(e) => Error::Internal(e.to_string()),
            Error::EncodingError(s) => Error::EncodingError(s.clone()),
            Error::HardwareNotAvailable(s) => Error::HardwareNotAvailable(s.clone()),
            Error::Serialization(e) => Error::Internal(e.to_string()),
            Error::Tauri(e) => Error::Internal(e.to_string()),
            #[cfg(target_os = "windows")]
            Error::WindowsApi(s) => Error::WindowsApi(s.clone()),
            Error::Internal(s) => Error::Internal(s.clone()),
        }
    }
}

/// Result type alias using our Error type
pub type Result<T> = std::result::Result<T, Error>;
