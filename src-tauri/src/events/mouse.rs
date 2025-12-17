//! Mouse event capture module

use std::time::{Duration, Instant};

/// Mouse sampler with rate limiting
pub struct MouseSampler {
    last_sample_time: Option<Instant>,
    min_interval: Duration,
}

impl MouseSampler {
    /// Create a new sampler with 120Hz sampling rate
    pub fn new() -> Self {
        MouseSampler {
            last_sample_time: None,
            min_interval: Duration::from_micros(8333), // ~120Hz
        }
    }

    /// Check if enough time has passed to sample again
    pub fn should_sample(&mut self) -> bool {
        let now = Instant::now();
        match self.last_sample_time {
            Some(last) => {
                if now.duration_since(last) >= self.min_interval {
                    self.last_sample_time = Some(now);
                    true
                } else {
                    false
                }
            }
            None => {
                self.last_sample_time = Some(now);
                true
            }
        }
    }

    /// Reset the sampler
    pub fn reset(&mut self) {
        self.last_sample_time = None;
    }
}

impl Default for MouseSampler {
    fn default() -> Self {
        Self::new()
    }
}

/// Normalize screen coordinates to window coordinates
pub fn normalize_coordinates(
    global_x: i32,
    global_y: i32,
    window_x: i32,
    window_y: i32,
    window_width: u32,
    window_height: u32,
) -> Option<(f64, f64)> {
    let local_x = global_x - window_x;
    let local_y = global_y - window_y;

    // Check if inside window
    if local_x < 0 || local_y < 0 {
        return None;
    }
    if local_x as u32 >= window_width || local_y as u32 >= window_height {
        return None;
    }

    // Normalize to [0, 1]
    let x_norm = local_x as f64 / window_width as f64;
    let y_norm = local_y as f64 / window_height as f64;

    Some((x_norm, y_norm))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_coordinates() {
        // Inside window
        let result = normalize_coordinates(150, 150, 100, 100, 200, 200);
        assert!(result.is_some());
        let (x, y) = result.unwrap();
        assert!((x - 0.25).abs() < 0.001);
        assert!((y - 0.25).abs() < 0.001);

        // Outside window (left)
        let result = normalize_coordinates(50, 150, 100, 100, 200, 200);
        assert!(result.is_none());

        // Outside window (below)
        let result = normalize_coordinates(150, 350, 100, 100, 200, 200);
        assert!(result.is_none());
    }
}
