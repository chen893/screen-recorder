//! Window geometry tracking module

use serde::{Deserialize, Serialize};

/// Window geometry event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowGeometryEvent {
    pub t_ns: i64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f64,
}

/// Window closed event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowClosedEvent {
    pub t_ns: i64,
    #[serde(rename = "type")]
    pub event_type: String,
}

/// All window events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WindowEvent {
    Geometry(WindowGeometryEvent),
    Closed(WindowClosedEvent),
}

impl WindowGeometryEvent {
    pub fn new(t_ns: i64, x: i32, y: i32, width: u32, height: u32, dpi_scale: f64) -> Self {
        WindowGeometryEvent {
            t_ns,
            event_type: "window_geometry".to_string(),
            x,
            y,
            width,
            height,
            dpi_scale,
        }
    }
}

impl WindowClosedEvent {
    pub fn new(t_ns: i64) -> Self {
        WindowClosedEvent {
            t_ns,
            event_type: "window_closed".to_string(),
        }
    }
}

/// Window geometry tracker
pub struct WindowTracker {
    last_geometry: Option<WindowGeometryEvent>,
}

impl WindowTracker {
    pub fn new() -> Self {
        WindowTracker {
            last_geometry: None,
        }
    }

    /// Update geometry and return event if changed
    pub fn update(
        &mut self,
        t_ns: i64,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        dpi_scale: f64,
    ) -> Option<WindowGeometryEvent> {
        let should_emit = match &self.last_geometry {
            Some(last) => {
                last.x != x
                    || last.y != y
                    || last.width != width
                    || last.height != height
                    || (last.dpi_scale - dpi_scale).abs() > 0.001
            }
            None => true,
        };

        if should_emit {
            let event = WindowGeometryEvent::new(t_ns, x, y, width, height, dpi_scale);
            self.last_geometry = Some(event.clone());
            Some(event)
        } else {
            None
        }
    }

    /// Get the last known geometry
    pub fn last_geometry(&self) -> Option<&WindowGeometryEvent> {
        self.last_geometry.as_ref()
    }
}

impl Default for WindowTracker {
    fn default() -> Self {
        Self::new()
    }
}
