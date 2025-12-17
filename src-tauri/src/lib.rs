// 智录屏 - Screen Recorder Library

mod capture;
mod camera;
mod commands;
mod encoder;
mod error;
mod events;
mod export;
mod project;
mod types;

pub use error::{Error, Result};

use tauri::Manager;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn run() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "screen_recorder=debug,tauri=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting 智录屏...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_windows,
            commands::get_window_thumbnail,
            commands::start_recording,
            commands::stop_recording,
            commands::pause_recording,
            commands::resume_recording,
            commands::get_recording_status,
            commands::list_projects,
            commands::open_project,
            commands::delete_project,
            commands::open_project_folder,
            commands::save_project_settings,
            commands::get_preview_frame,
            commands::start_export,
            commands::cancel_export,
            commands::get_export_status,
            commands::check_permissions,
            commands::request_permission,
            commands::open_permission_settings,
            commands::list_audio_devices,
            commands::get_settings,
            commands::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
