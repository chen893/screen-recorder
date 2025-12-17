//! Event tracking module
//!
//! Captures and stores mouse events, clicks, and window geometry changes.

pub mod mouse;

#[cfg(target_os = "windows")]
pub mod mouse_windows;
pub mod window;

use serde::{Deserialize, Serialize};

/// Mouse move event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseMoveEvent {
    /// Timestamp in nanoseconds relative to recording start
    pub t_ns: i64,
    /// Event type identifier
    #[serde(rename = "type")]
    pub event_type: String,
    /// Whether mouse is inside target window
    pub in_window: bool,
    /// Normalized X coordinate [0, 1]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_norm: Option<f64>,
    /// Normalized Y coordinate [0, 1]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_norm: Option<f64>,
}

/// Mouse button event (down/up)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseButtonEvent {
    pub t_ns: i64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub button: String,
    pub in_window: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_norm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_norm: Option<f64>,
}

/// Scroll event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollEvent {
    pub t_ns: i64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub delta_x: f64,
    pub delta_y: f64,
    pub in_window: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_norm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_norm: Option<f64>,
}

/// All event types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Event {
    MouseMove(MouseMoveEvent),
    MouseButton(MouseButtonEvent),
    Scroll(ScrollEvent),
}

impl MouseMoveEvent {
    pub fn new(t_ns: i64, in_window: bool, x_norm: Option<f64>, y_norm: Option<f64>) -> Self {
        MouseMoveEvent {
            t_ns,
            event_type: "mouse_move".to_string(),
            in_window,
            x_norm,
            y_norm,
        }
    }
}

impl MouseButtonEvent {
    pub fn mouse_down(
        t_ns: i64,
        button: &str,
        in_window: bool,
        x_norm: Option<f64>,
        y_norm: Option<f64>,
    ) -> Self {
        MouseButtonEvent {
            t_ns,
            event_type: "mouse_down".to_string(),
            button: button.to_string(),
            in_window,
            x_norm,
            y_norm,
        }
    }

    pub fn mouse_up(
        t_ns: i64,
        button: &str,
        in_window: bool,
        x_norm: Option<f64>,
        y_norm: Option<f64>,
    ) -> Self {
        MouseButtonEvent {
            t_ns,
            event_type: "mouse_up".to_string(),
            button: button.to_string(),
            in_window,
            x_norm,
            y_norm,
        }
    }
}
