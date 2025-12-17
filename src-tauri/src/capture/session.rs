//! Recording session management
//!
//! Manages the lifecycle of a screen recording session including
//! frame capture, encoding, and storage.

use crate::capture::RecordingState;
use crate::encoder::FfmpegVideoEncoder;
use crate::Result;
use crossbeam_channel::{bounded, Receiver, Sender};
use parking_lot::{Mutex, RwLock};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Shared clock used to produce timestamps that pause/resume with the session.
pub type SharedRecordingClock = Arc<Mutex<RecordingClock>>;

/// Recording clock that can exclude paused durations.
#[derive(Debug, Default)]
pub struct RecordingClock {
    start_instant: Option<Instant>,
    paused_at: Option<Instant>,
    paused_duration: Duration,
}

impl RecordingClock {
    pub fn start(&mut self) {
        self.start_instant = Some(Instant::now());
        self.paused_at = None;
        self.paused_duration = Duration::ZERO;
    }

    pub fn pause(&mut self) {
        if self.start_instant.is_some() && self.paused_at.is_none() {
            self.paused_at = Some(Instant::now());
        }
    }

    pub fn resume(&mut self) {
        if let Some(paused_at) = self.paused_at.take() {
            self.paused_duration = self.paused_duration.saturating_add(Instant::now() - paused_at);
        }
    }

    pub fn elapsed(&self) -> Duration {
        let Some(start) = self.start_instant else {
            return Duration::ZERO;
        };

        let end = self.paused_at.unwrap_or_else(Instant::now);
        end.saturating_duration_since(start)
            .saturating_sub(self.paused_duration)
    }

    pub fn elapsed_ns(&self) -> i64 {
        self.elapsed().as_nanos().min(i64::MAX as u128) as i64
    }
}

/// A captured frame with timestamp
#[derive(Debug)]
pub struct CapturedFrame {
    /// Frame data in BGRA format
    pub data: Vec<u8>,
    /// Frame width
    pub width: u32,
    /// Frame height
    pub height: u32,
    /// Timestamp in nanoseconds from recording start
    pub timestamp_ns: i64,
    /// Frame number
    pub frame_number: u64,
}

/// Recording session configuration
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Target window handle (as string for cross-platform compat)
    pub window_id: String,
    /// Output directory for the recording
    pub output_dir: PathBuf,
    /// Target frame rate
    pub target_fps: u32,
    /// Window width
    pub width: u32,
    /// Window height
    pub height: u32,
}

/// Recording session statistics
#[derive(Debug, Clone, Default)]
pub struct SessionStats {
    /// Total frames captured
    pub frames_captured: u64,
    /// Frames dropped due to processing delays
    pub frames_dropped: u64,
    /// Current capture FPS
    pub current_fps: f64,
    /// Recording duration in nanoseconds
    pub duration_ns: i64,
}

/// Recording session that manages frame capture
pub struct RecordingSession {
    /// Session configuration
    config: SessionConfig,
    /// Current recording state
    state: Arc<RwLock<RecordingState>>,
    /// Whether the session is running
    running: Arc<AtomicBool>,
    /// Frame counter
    frame_count: Arc<AtomicU64>,
    /// Dropped frame counter
    dropped_count: Arc<AtomicU64>,
    /// Recording clock (pausable)
    clock: SharedRecordingClock,
    /// Channel for sending captured frames
    frame_sender: Option<Sender<CapturedFrame>>,
    /// Channel for receiving captured frames (for processing)
    frame_receiver: Option<Receiver<CapturedFrame>>,
    /// Capture thread handle
    capture_thread: Option<std::thread::JoinHandle<()>>,
    /// Writer thread handle
    writer_thread: Option<std::thread::JoinHandle<()>>,
}

impl RecordingSession {
    /// Create a new recording session
    pub fn new(config: SessionConfig) -> Self {
        let (sender, receiver) = bounded(120); // Buffer ~2 seconds at 60fps

        Self {
            config,
            state: Arc::new(RwLock::new(RecordingState::Idle)),
            running: Arc::new(AtomicBool::new(false)),
            frame_count: Arc::new(AtomicU64::new(0)),
            dropped_count: Arc::new(AtomicU64::new(0)),
            clock: Arc::new(Mutex::new(RecordingClock::default())),
            frame_sender: Some(sender),
            frame_receiver: Some(receiver),
            capture_thread: None,
            writer_thread: None,
        }
    }

    /// Start the recording session
    pub fn start(&mut self) -> Result<()> {
        let current_state = *self.state.read();
        if current_state != RecordingState::Idle {
            return Err(crate::Error::Internal(format!(
                "Cannot start recording from state: {:?}",
                current_state
            )));
        }

        tracing::info!("Starting recording session for window: {}", self.config.window_id);

        // Update state
        *self.state.write() = RecordingState::Recording;
        self.running.store(true, Ordering::SeqCst);
        self.clock.lock().start();

        // Start capture thread
        let frame_sender = self.frame_sender.take().unwrap();
        let running = self.running.clone();
        let frame_count = self.frame_count.clone();
        let dropped_count = self.dropped_count.clone();
        let clock = self.clock.clone();
        let config = self.config.clone();
        let state = self.state.clone();

        self.capture_thread = Some(std::thread::spawn(move || {
            capture_loop(
                config,
                frame_sender,
                running,
                frame_count,
                dropped_count,
                clock,
                state,
            );
        }));

        // Start writer thread
        let frame_receiver = self.frame_receiver.take().unwrap();
        let config = self.config.clone();
        let running_writer = self.running.clone();

        self.writer_thread = Some(std::thread::spawn(move || {
            writer_loop(config, frame_receiver, running_writer);
        }));

        tracing::info!("Recording session started");
        Ok(())
    }

    /// Pause the recording
    pub fn pause(&mut self) -> Result<()> {
        let current_state = *self.state.read();
        if current_state != RecordingState::Recording {
            return Err(crate::Error::Internal(format!(
                "Cannot pause from state: {:?}",
                current_state
            )));
        }

        *self.state.write() = RecordingState::Paused;
        self.clock.lock().pause();
        tracing::info!("Recording paused");
        Ok(())
    }

    /// Resume the recording
    pub fn resume(&mut self) -> Result<()> {
        let current_state = *self.state.read();
        if current_state != RecordingState::Paused {
            return Err(crate::Error::Internal(format!(
                "Cannot resume from state: {:?}",
                current_state
            )));
        }

        *self.state.write() = RecordingState::Recording;
        self.clock.lock().resume();
        tracing::info!("Recording resumed");
        Ok(())
    }

    /// Stop the recording and return statistics
    pub fn stop(&mut self) -> Result<SessionStats> {
        let current_state = *self.state.read();
        if current_state == RecordingState::Idle {
            return Err(crate::Error::Internal("Recording not started".to_string()));
        }

        tracing::info!("Stopping recording session");

        // Signal threads to stop
        *self.state.write() = RecordingState::Stopping;
        self.running.store(false, Ordering::SeqCst);

        // Wait for capture thread
        if let Some(thread) = self.capture_thread.take() {
            let _ = thread.join();
        }

        // Wait for writer thread
        if let Some(thread) = self.writer_thread.take() {
            let _ = thread.join();
        }

        // Calculate stats
        let duration_ns = self.clock.lock().elapsed_ns();

        let frames_captured = self.frame_count.load(Ordering::SeqCst);
        let frames_dropped = self.dropped_count.load(Ordering::SeqCst);

        let current_fps = if duration_ns > 0 {
            frames_captured as f64 / (duration_ns as f64 / 1_000_000_000.0)
        } else {
            0.0
        };

        *self.state.write() = RecordingState::Idle;

        let stats = SessionStats {
            frames_captured,
            frames_dropped,
            current_fps,
            duration_ns,
        };

        tracing::info!(
            "Recording stopped. Frames: {}, Dropped: {}, FPS: {:.2}, Duration: {:.2}s",
            frames_captured,
            frames_dropped,
            current_fps,
            duration_ns as f64 / 1_000_000_000.0
        );

        Ok(stats)
    }

    /// Get current recording state
    pub fn state(&self) -> RecordingState {
        *self.state.read()
    }

    /// Get current statistics
    pub fn stats(&self) -> SessionStats {
        let duration_ns = self.clock.lock().elapsed_ns();

        let frames_captured = self.frame_count.load(Ordering::SeqCst);
        let frames_dropped = self.dropped_count.load(Ordering::SeqCst);

        let current_fps = if duration_ns > 0 {
            frames_captured as f64 / (duration_ns as f64 / 1_000_000_000.0)
        } else {
            0.0
        };

        SessionStats {
            frames_captured,
            frames_dropped,
            current_fps,
            duration_ns,
        }
    }

    /// Get a clone of the shared clock (useful for event capture).
    pub fn clock_handle(&self) -> SharedRecordingClock {
        self.clock.clone()
    }

    /// Get a clone of the shared recording state (useful for event capture).
    pub fn state_handle(&self) -> Arc<RwLock<RecordingState>> {
        self.state.clone()
    }
}

/// Main capture loop running in a separate thread
fn capture_loop(
    config: SessionConfig,
    frame_sender: Sender<CapturedFrame>,
    running: Arc<AtomicBool>,
    frame_count: Arc<AtomicU64>,
    dropped_count: Arc<AtomicU64>,
    clock: SharedRecordingClock,
    state: Arc<RwLock<RecordingState>>,
) {
    tracing::debug!("Capture loop started");

    let frame_interval = std::time::Duration::from_nanos(1_000_000_000 / config.target_fps as u64);
    let mut last_frame_time = Instant::now();

    // Initialize WGC capturer
    #[cfg(target_os = "windows")]
    let capturer = match super::wgc::WgcCapturer::new(
        &config.window_id,
        config.width,
        config.height,
    ) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to create WGC capturer: {}", e);
            return;
        }
    };

    #[cfg(target_os = "windows")]
    if let Err(e) = capturer.start() {
        tracing::error!("Failed to start WGC capture: {}", e);
        return;
    }

    #[cfg(not(target_os = "windows"))]
    {
        tracing::error!("Screen capture not implemented for this platform");
        return;
    }

    while running.load(Ordering::SeqCst) {
        // Check if paused
        if *state.read() == RecordingState::Paused {
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        }

        let now = Instant::now();
        let elapsed = now - last_frame_time;

        if elapsed >= frame_interval {
            last_frame_time = now;

            // Calculate timestamp
            let timestamp_ns = clock.lock().elapsed_ns();

            // Get captured frame from WGC
            #[cfg(target_os = "windows")]
            if let Some(frame_data) = capturer.get_frame() {
                let frame_number = frame_count.fetch_add(1, Ordering::SeqCst);

                let frame = CapturedFrame {
                    data: frame_data,
                    width: config.width,
                    height: config.height,
                    timestamp_ns,
                    frame_number,
                };

                // Try to send frame, drop if channel is full
                if frame_sender.try_send(frame).is_err() {
                    dropped_count.fetch_add(1, Ordering::SeqCst);
                    tracing::warn!("Frame buffer full, dropping frame {}", frame_number);
                }
            }
        } else {
            // Sleep until next frame
            let sleep_time = frame_interval - elapsed;
            if sleep_time.as_micros() > 100 {
                std::thread::sleep(sleep_time - std::time::Duration::from_micros(100));
            }
        }
    }

    #[cfg(target_os = "windows")]
    if let Err(e) = capturer.stop() {
        tracing::warn!("Error stopping WGC capturer: {}", e);
    }

    tracing::debug!("Capture loop ended");
}

/// Frame writer loop running in a separate thread
fn writer_loop(
    config: SessionConfig,
    frame_receiver: Receiver<CapturedFrame>,
    running: Arc<AtomicBool>,
) {
    tracing::debug!("Writer loop started");

    if let Err(e) = std::fs::create_dir_all(&config.output_dir) {
        tracing::error!(
            "Failed to create recording output directory {:?}: {}",
            config.output_dir,
            e
        );
        return;
    }

    // Create frame index file
    let index_path = config.output_dir.join("frames.jsonl");
    let mut index_file = match std::fs::File::create(&index_path) {
        Ok(f) => f,
        Err(e) => {
            tracing::error!("Failed to create index file: {}", e);
            return;
        }
    };

    let video_path = config.output_dir.join("raw.mp4");
    let mut encoder =
        match FfmpegVideoEncoder::start_h264_mp4(&video_path, config.width, config.height, config.target_fps) {
            Ok(enc) => enc,
            Err(e) => {
                tracing::error!("Failed to start video encoder: {}", e);
                return;
            }
        };

    use std::io::Write;

    while running.load(Ordering::SeqCst) || !frame_receiver.is_empty() {
        match frame_receiver.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(frame) => {
                if frame.data.len() != (config.width * config.height * 4) as usize {
                    tracing::warn!(
                        "Frame {} has unexpected size (got {}, expected {})",
                        frame.frame_number,
                        frame.data.len(),
                        (config.width * config.height * 4)
                    );
                    continue;
                }

                if let Err(e) = encoder.write_frame(&frame.data) {
                    tracing::error!("Failed to encode frame {}: {}", frame.frame_number, e);
                    break;
                }

                // Write index entry (nanoseconds relative to recording start)
                let entry = format!(
                    r#"{{"n":{},"t":{},"w":{},"h":{}}}"#,
                    frame.frame_number, frame.timestamp_ns, frame.width, frame.height
                );
                let _ = writeln!(index_file, "{}", entry);
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                // Continue waiting
            }
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    let _ = index_file.flush();
    if let Err(e) = encoder.finish() {
        tracing::error!("Video encoder failed: {}", e);
    }

    tracing::debug!("Writer loop ended");
}
