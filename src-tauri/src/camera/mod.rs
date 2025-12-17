//! Camera track generation (auto-follow)
//!
//! Generates a smooth virtual camera trajectory from recorded mouse events.

use crate::project::storage::read_events;
use crate::types::{CameraStrength, Project};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

const SAMPLE_INTERVAL_NS: i64 = 100_000_000; // 100ms
const CLICK_BOOST_WINDOW_NS: i64 = 500_000_000; // 500ms
const MOVE_RECENT_WINDOW_NS: i64 = 250_000_000; // 250ms
const CLICK_RIPPLE_WINDOW_NS: i64 = 300_000_000; // 300ms

#[derive(Debug, Clone, Copy, Default)]
struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn clamp(self, min: Vec2, max: Vec2) -> Vec2 {
        Vec2 {
            x: self.x.clamp(min.x, max.x),
            y: self.y.clamp(min.y, max.y),
        }
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl std::ops::Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

#[derive(Debug, Clone, Copy)]
struct SpringDamper {
    position: Vec2,
    velocity: Vec2,
    stiffness: f32,
    damping: f32,
}

impl SpringDamper {
    fn new(initial: Vec2, strength: CameraStrength) -> Self {
        let (stiffness, damping) = match strength {
            CameraStrength::Soft => (2.0, 0.8),
            CameraStrength::Balanced => (4.0, 0.6),
            CameraStrength::Strong => (8.0, 0.4),
        };

        Self {
            position: initial,
            velocity: Vec2::default(),
            stiffness,
            damping,
        }
    }

    fn step(&mut self, target: Vec2, dt: f32) {
        let displacement = target - self.position;
        let acceleration = displacement * self.stiffness - self.velocity * self.damping;
        self.velocity = self.velocity + acceleration * dt;
        self.position = self.position + self.velocity * dt;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraKeyframe {
    pub t_ns: i64,
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

pub fn camera_track_path(meta_dir: &Path) -> PathBuf {
    meta_dir.join("camera.jsonl")
}

/// Generate a camera track based on recorded mouse events.
pub fn generate_camera_track(project: &Project, project_dir: &Path) -> Result<PathBuf> {
    let events_path = project_dir.join("meta").join("events.jsonl");
    if !events_path.exists() {
        return Err(Error::Internal("events.jsonl not found".to_string()));
    }

    let duration_ns = project.recording.duration_ns.max(0);
    let width = project.recording.width.max(1) as f32;
    let height = project.recording.height.max(1) as f32;

    let events = read_events(&events_path)?;

    let mut latest_move: Option<(i64, Vec2)> = None;
    let mut latest_click: Option<(i64, Vec2)> = None;

    let mut i = 0usize;
    let mut target = Vec2::new(width / 2.0, height / 2.0);
    let mut spring = SpringDamper::new(target, project.render.camera_strength);

    let bounds_min = Vec2::new(0.0, 0.0);
    let bounds_max = Vec2::new(width, height);

    let out_path = camera_track_path(&project_dir.join("meta"));
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut file = std::io::BufWriter::new(std::fs::File::create(&out_path)?);

    let dt = SAMPLE_INTERVAL_NS as f32 / 1_000_000_000.0;
    let mut t_ns = 0i64;
    while t_ns <= duration_ns {
        while i < events.len() {
            let t = match &events[i] {
                crate::events::Event::MouseMove(e) => e.t_ns,
                crate::events::Event::MouseButton(e) => e.t_ns,
                crate::events::Event::Scroll(e) => e.t_ns,
            };

            if t > t_ns {
                break;
            }

            match &events[i] {
                crate::events::Event::MouseMove(e) => {
                    if e.in_window {
                        if let (Some(xn), Some(yn)) = (e.x_norm, e.y_norm) {
                            latest_move = Some((
                                e.t_ns,
                                Vec2::new(xn as f32 * width, yn as f32 * height),
                            ));
                        }
                    }
                }
                crate::events::Event::MouseButton(e) => {
                    if e.event_type == "mouse_down" && e.in_window {
                        if let (Some(xn), Some(yn)) = (e.x_norm, e.y_norm) {
                            latest_click = Some((
                                e.t_ns,
                                Vec2::new(xn as f32 * width, yn as f32 * height),
                            ));
                        }
                    }
                }
                crate::events::Event::Scroll(_) => {}
            }

            i += 1;
        }

        // Choose target point.
        if let Some((click_t, click_pos)) = latest_click {
            if t_ns.saturating_sub(click_t) <= CLICK_BOOST_WINDOW_NS {
                target = click_pos;
            }
        }

        if let Some((move_t, move_pos)) = latest_move {
            if t_ns.saturating_sub(move_t) <= MOVE_RECENT_WINDOW_NS {
                // Mouse move only overrides if we don't have a very recent click.
                let has_recent_click = latest_click
                    .map(|(ct, _)| t_ns.saturating_sub(ct) <= CLICK_BOOST_WINDOW_NS)
                    .unwrap_or(false);
                if !has_recent_click {
                    target = move_pos;
                }
            }
        }

        target = target.clamp(bounds_min, bounds_max);
        spring.step(target, dt);

        // Small zoom boost around clicks.
        let zoom = latest_click
            .map(|(click_t, _)| {
                let age = t_ns.saturating_sub(click_t);
                if age <= CLICK_RIPPLE_WINDOW_NS {
                    let p = 1.0 - (age as f32 / CLICK_RIPPLE_WINDOW_NS as f32);
                    1.0 + 0.1 * p.clamp(0.0, 1.0)
                } else {
                    1.0
                }
            })
            .unwrap_or(1.0);

        let frame = CameraKeyframe {
            t_ns,
            x: spring.position.x.clamp(0.0, width),
            y: spring.position.y.clamp(0.0, height),
            zoom,
        };

        let json = serde_json::to_string(&frame)?;
        writeln!(file, "{}", json)?;

        t_ns = t_ns.saturating_add(SAMPLE_INTERVAL_NS);
    }

    file.flush()?;
    Ok(out_path)
}
