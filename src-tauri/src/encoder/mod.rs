//! Video encoding helpers (FFmpeg CLI)
//!
//! This module shells out to the system `ffmpeg` binary to avoid bundling
//! FFmpeg libraries during development. It provides a small wrapper for
//! streaming raw BGRA frames into an H.264 MP4 file.

use crate::{Error, Result};
use once_cell::sync::Lazy;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum H264Encoder {
    Nvenc,
    Qsv,
    Amf,
    X264,
}

static BEST_H264_ENCODER: Lazy<H264Encoder> = Lazy::new(detect_best_h264_encoder);

fn detect_best_h264_encoder() -> H264Encoder {
    // Order: prefer hardware, fallback to software.
    let candidates = [
        (H264Encoder::Nvenc, "h264_nvenc"),
        (H264Encoder::Qsv, "h264_qsv"),
        (H264Encoder::Amf, "h264_amf"),
        (H264Encoder::X264, "libx264"),
    ];

    for (kind, name) in candidates {
        if test_encoder(name) {
            tracing::info!("Selected H.264 encoder: {}", name);
            return kind;
        }
        tracing::debug!("H.264 encoder not usable: {}", name);
    }

    H264Encoder::X264
}

fn test_encoder(encoder_name: &str) -> bool {
    // Use a tiny synthetic source so the test is fast and does not require any real inputs.
    let output = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=64x64:r=30:d=0.2",
            "-an",
            "-c:v",
            encoder_name,
            "-f",
            "null",
            "-",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output();

    match output {
        Ok(out) => out.status.success(),
        Err(_) => false,
    }
}

fn run_ffmpeg_and_capture_error(mut cmd: Command) -> Result<Output> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let output = cmd.output()?;
    Ok(output)
}

fn bitrate_for_dimensions(width: u32, height: u32) -> u32 {
    // Rough presets from docs/implementation-plan.md.
    if width <= 1280 && height <= 720 {
        6_000_000
    } else if width <= 1920 && height <= 1080 {
        12_000_000
    } else {
        20_000_000
    }
}

/// Streaming encoder that writes BGRA frames to an MP4 file.
pub struct FfmpegVideoEncoder {
    output_path: PathBuf,
    child: Child,
    stdin: ChildStdin,
}

impl FfmpegVideoEncoder {
    /// Start an `ffmpeg` process that accepts raw BGRA frames on stdin.
    pub fn start_h264_mp4(output_path: &Path, width: u32, height: u32, fps: u32) -> Result<Self> {
        Self::start_h264_mp4_with_pix_fmt(output_path, width, height, fps, "bgra")
    }

    /// Start an `ffmpeg` process that accepts raw RGBA frames on stdin.
    pub fn start_h264_mp4_rgba(
        output_path: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<Self> {
        Self::start_h264_mp4_with_pix_fmt(output_path, width, height, fps, "rgba")
    }

    fn start_h264_mp4_with_pix_fmt(
        output_path: &Path,
        width: u32,
        height: u32,
        fps: u32,
        input_pix_fmt: &'static str,
    ) -> Result<Self> {
        if fps == 0 {
            return Err(Error::Internal("fps must be > 0".to_string()));
        }

        let bitrate = bitrate_for_dimensions(width, height);
        let (codec, extra_args) = h264_codec_args(*BEST_H264_ENCODER, bitrate);

        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            input_pix_fmt,
            "-s",
            &format!("{width}x{height}"),
            "-r",
            &fps.to_string(),
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            codec,
        ]);

        cmd.args(extra_args);

        cmd.args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
        cmd.arg(output_path.as_os_str());

        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error::Internal("Failed to open ffmpeg stdin".to_string()))?;

        Ok(Self {
            output_path: output_path.to_path_buf(),
            child,
            stdin,
        })
    }

    pub fn write_frame(&mut self, bgra: &[u8]) -> Result<()> {
        self.stdin.write_all(bgra)?;
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        // Closing stdin signals EOF to ffmpeg.
        drop(self.stdin);

        let output = self.child.wait_with_output()?;
        if output.status.success() {
            return Ok(());
        }

        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(Error::EncodingError(format!(
            "ffmpeg encode failed for {}: {}",
            self.output_path.display(),
            stderr.trim()
        )))
    }

    pub fn abort(mut self) -> Result<()> {
        let _ = self.stdin.flush();
        drop(self.stdin);
        let _ = self.child.kill();
        let _ = self.child.wait();
        Ok(())
    }

    /// Extract a single PNG frame at `time_seconds` from a video.
    pub fn extract_png_frame(
        input_path: &Path,
        time_seconds: f64,
        max_width: u32,
        max_height: u32,
    ) -> Result<Vec<u8>> {
        let time_seconds = if time_seconds.is_finite() && time_seconds >= 0.0 {
            time_seconds
        } else {
            0.0
        };

        let scale_filter = format!(
            "scale='min(iw,{})':'min(ih,{})':force_original_aspect_ratio=decrease",
            max_width.max(1),
            max_height.max(1)
        );

        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{:.3}", time_seconds),
            "-i",
        ]);
        cmd.arg(input_path.as_os_str());
        cmd.args([
            "-frames:v",
            "1",
            "-vf",
            &scale_filter,
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "pipe:1",
        ]);

        let output = run_ffmpeg_and_capture_error(cmd)?;
        if output.status.success() {
            return Ok(output.stdout);
        }

        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(Error::EncodingError(format!(
            "ffmpeg extract failed for {}: {}",
            input_path.display(),
            stderr.trim()
        )))
    }
}

fn h264_codec_args(encoder: H264Encoder, bitrate: u32) -> (&'static str, Vec<&'static str>) {
    // Keep args conservative so they work across different FFmpeg builds.
    match encoder {
        H264Encoder::Nvenc => (
            "h264_nvenc",
            vec![
                "-preset",
                "p4",
                "-rc",
                "cbr",
                "-b:v",
                bitrate_arg(bitrate),
                "-maxrate",
                bitrate_arg(bitrate),
                "-bufsize",
                bitrate_arg(bitrate * 2),
            ],
        ),
        H264Encoder::Qsv => (
            "h264_qsv",
            vec![
                "-b:v",
                bitrate_arg(bitrate),
                "-maxrate",
                bitrate_arg(bitrate),
                "-bufsize",
                bitrate_arg(bitrate * 2),
            ],
        ),
        H264Encoder::Amf => (
            "h264_amf",
            vec![
                "-quality",
                "speed",
                "-b:v",
                bitrate_arg(bitrate),
                "-maxrate",
                bitrate_arg(bitrate),
                "-bufsize",
                bitrate_arg(bitrate * 2),
            ],
        ),
        H264Encoder::X264 => (
            "libx264",
            vec![
                "-preset",
                "veryfast",
                "-crf",
                "20",
                "-tune",
                "zerolatency",
            ],
        ),
    }
}

fn bitrate_arg(bits_per_second: u32) -> &'static str {
    // FFmpeg accepts plain integer or with suffix; use `k` to keep it readable.
    // We return a &'static str by leaking a small allocation (invoked a handful of times).
    let kbps = (bits_per_second / 1000).max(1);
    Box::leak(format!("{kbps}k").into_boxed_str())
}

#[allow(dead_code)]
fn _ensure_encoder_binary_exists() -> Result<()> {
    if which("ffmpeg").is_some() {
        Ok(())
    } else {
        Err(Error::EncodingError(
            "ffmpeg binary not found in PATH".to_string(),
        ))
    }
}

fn which<S: AsRef<OsStr>>(name: S) -> Option<PathBuf> {
    let name = name.as_ref();
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.exists() {
            return Some(candidate);
        }
        // Windows: try .exe
        if cfg!(windows) {
            let candidate = dir.join(format!("{}.exe", name.to_string_lossy()));
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}
