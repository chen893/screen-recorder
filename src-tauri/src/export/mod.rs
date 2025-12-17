//! Export pipeline
//!
//! Takes a recorded raw video (`raw/raw.mp4`) plus event/camera tracks and produces
//! a final templated MP4 under `exports/`.

use crate::camera::{camera_track_path, generate_camera_track, CameraKeyframe};
use crate::encoder::FfmpegVideoEncoder;
use crate::project;
use crate::project::storage::read_events;
use crate::types::*;
use crate::{Error, Result};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

#[derive(Clone)]
struct ExportEntry {
    status: ExportStatus,
    cancel: Arc<AtomicBool>,
}

static EXPORTS: Lazy<Mutex<HashMap<String, ExportEntry>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn start_export(app: AppHandle, params: StartExportParams) -> Result<ExportStarted> {
    // Only allow a single export at a time for now.
    {
        let exports = EXPORTS.lock();
        if exports.values().any(|e| matches!(e.status, ExportStatus::Exporting { .. })) {
            return Err(Error::ExportInProgress);
        }
    }

    // Validate project exists and estimate duration.
    let project_data = project::load_project(&params.project_id)?;
    let estimated_duration_seconds = (project_data.recording.duration_ns as f64 / 1_000_000_000.0)
        .max(0.0);

    let export_id = uuid::Uuid::new_v4().to_string();
    let export_id_for_thread = export_id.clone();
    let cancel = Arc::new(AtomicBool::new(false));

    {
        let mut exports = EXPORTS.lock();
        exports.insert(
            export_id.clone(),
            ExportEntry {
                status: ExportStatus::Exporting {
                    progress: 0.0,
                    eta_seconds: estimated_duration_seconds,
                },
                cancel: cancel.clone(),
            },
        );
    }

    let app_clone = app.clone();
    let params_clone = params.clone();
    std::thread::spawn(move || {
        let app_for_emit = app_clone.clone();
        if let Err(e) = run_export_task(app_clone, &export_id_for_thread, params_clone, cancel) {
            let message = e.to_string();
            update_export_status(
                &export_id_for_thread,
                ExportStatus::Error {
                    message: message.clone(),
                },
            );
            let _ = app_for_emit.emit(
                "export_error",
                ExportErrorEvent {
                    export_id: export_id_for_thread.clone(),
                    error: message,
                },
            );
        }
    });

    Ok(ExportStarted {
        export_id,
        estimated_duration_seconds,
    })
}

pub fn cancel_export(export_id: &str) -> Result<()> {
    let mut exports = EXPORTS.lock();
    let Some(entry) = exports.get_mut(export_id) else {
        return Ok(());
    };
    entry.cancel.store(true, Ordering::SeqCst);
    entry.status = ExportStatus::Cancelled;
    Ok(())
}

pub fn get_export_status(export_id: &str) -> Result<ExportStatus> {
    let exports = EXPORTS.lock();
    Ok(exports
        .get(export_id)
        .map(|e| e.status.clone())
        .unwrap_or(ExportStatus::Idle))
}

fn update_export_status(export_id: &str, status: ExportStatus) {
    let mut exports = EXPORTS.lock();
    if let Some(entry) = exports.get_mut(export_id) {
        entry.status = status;
    }
}

fn compute_output_size(preset: ResolutionPreset, in_w: u32, in_h: u32) -> (u32, u32) {
    match preset {
        ResolutionPreset::P720 => (1280, 720),
        ResolutionPreset::P1080 => (1920, 1080),
        ResolutionPreset::Original => {
            // Keep the largest 16:9 rectangle inside the input as the "original" output size.
            let (crop_w, crop_h) = base_crop_size(in_w, in_h);
            (crop_w, crop_h)
        }
    }
}

fn base_crop_size(in_w: u32, in_h: u32) -> (u32, u32) {
    let in_w_f = in_w.max(1) as f32;
    let in_h_f = in_h.max(1) as f32;
    let aspect = 16.0 / 9.0;

    let (w, h) = if in_w_f / in_h_f >= aspect {
        let h = in_h_f;
        let w = (h * aspect).round();
        (w, h)
    } else {
        let w = in_w_f;
        let h = (w / aspect).round();
        (w, h)
    };

    (w as u32, h as u32)
}

fn foreground_rect(out_w: u32, out_h: u32) -> (u32, u32, u32, u32, u32) {
    // Returns (x, y, w, h, radius)
    let margin = ((out_h as f32) * 0.06).round() as u32;
    let avail_w = out_w.saturating_sub(margin * 2);
    let avail_h = out_h.saturating_sub(margin * 2);

    let aspect = 16.0 / 9.0;
    let mut fg_w = avail_w;
    let mut fg_h = (fg_w as f32 / aspect).round() as u32;
    if fg_h > avail_h {
        fg_h = avail_h;
        fg_w = (fg_h as f32 * aspect).round() as u32;
    }

    let x = (out_w.saturating_sub(fg_w)) / 2;
    let y = (out_h.saturating_sub(fg_h)) / 2;
    let radius = ((out_h as f32) * 0.02).round().max(8.0) as u32;
    (x, y, fg_w.max(1), fg_h.max(1), radius)
}

fn read_camera_track(path: &Path) -> Result<Vec<CameraKeyframe>> {
    let content = std::fs::read_to_string(path)?;
    let mut frames = Vec::new();
    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let frame: CameraKeyframe = serde_json::from_str(line)?;
        frames.push(frame);
    }
    Ok(frames)
}

fn run_export_task(
    app: AppHandle,
    export_id: &str,
    params: StartExportParams,
    cancel: Arc<AtomicBool>,
) -> Result<()> {
    let project_id = params.project_id.clone();
    let mut project_data = project::load_project(&project_id)?;
    let project_path = project::get_project_path(&project_id);

    let input_video = project_path.join("raw").join("raw.mp4");
    if !input_video.exists() {
        return Err(Error::EncodingError(format!(
            "Raw video not found: {}",
            input_video.display()
        )));
    }

    // Ensure camera track exists (use current render strength).
    let camera_path = camera_track_path(&project_path.join("meta"));
    if !camera_path.exists() {
        let _ = generate_camera_track(&project_data, &project_path);
    }
    let camera_track = read_camera_track(&camera_path).unwrap_or_default();

    // Load events for cursor/click effects.
    let events_path = project_path.join("meta").join("events.jsonl");
    let events = if events_path.exists() {
        read_events(&events_path).unwrap_or_default()
    } else {
        vec![]
    };

    let in_w = project_data.recording.width.max(1);
    let in_h = project_data.recording.height.max(1);
    let fps = project_data.recording.fps.max(1);
    let duration_ns = project_data.recording.duration_ns.max(0);

    let (out_w, out_h) = compute_output_size(params.preset, in_w, in_h);
    let (fg_x, fg_y, fg_w, fg_h, corner_radius) = foreground_rect(out_w, out_h);

    // Output path.
    let output_path = if let Some(p) = params.output_path.clone() {
        PathBuf::from(p)
    } else {
        std::fs::create_dir_all(project_path.join("exports"))?;
        let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
        project_path.join("exports").join(format!("{ts}.mp4"))
    };

    // Prepare decoder process.
    let mut decoder = spawn_ffmpeg_decoder(&input_video)?;
    let mut decoder_out = decoder
        .stdout
        .take()
        .ok_or_else(|| Error::Internal("Failed to open ffmpeg decoder stdout".to_string()))?;

    // Prepare encoder process.
    let mut encoder = FfmpegVideoEncoder::start_h264_mp4_rgba(&output_path, out_w, out_h, fps)?;

    // Precompute static background layers.
    let template = project_data.render.template_id;
    let base_bg = make_base_background(template, out_w, out_h);
    let shadow_layer = make_shadow_layer(template, out_w, out_h, fg_x, fg_y, fg_w, fg_h, corner_radius);

    // Prepare event cursors.
    let mut click_events = Vec::<(i64, f32, f32)>::new(); // (t_ns, x_norm, y_norm)
    let mut move_events = Vec::<(i64, f32, f32)>::new();
    for e in &events {
        match e {
            crate::events::Event::MouseButton(ev) => {
                if ev.event_type == "mouse_down" && ev.in_window {
                    if let (Some(x), Some(y)) = (ev.x_norm, ev.y_norm) {
                        click_events.push((ev.t_ns, x as f32, y as f32));
                    }
                }
            }
            crate::events::Event::MouseMove(ev) => {
                if ev.in_window {
                    if let (Some(x), Some(y)) = (ev.x_norm, ev.y_norm) {
                        move_events.push((ev.t_ns, x as f32, y as f32));
                    }
                }
            }
            _ => {}
        }
    }

    click_events.sort_by_key(|(t, _, _)| *t);
    move_events.sort_by_key(|(t, _, _)| *t);

    let frame_interval_ns = 1_000_000_000i64 / fps as i64;
    let total_frames = ((duration_ns as f64 / 1_000_000_000.0) * fps as f64)
        .round()
        .max(1.0) as u64;

    let started = Instant::now();
    let mut last_progress_emit = Instant::now();

    let mut frame_buffer = vec![0u8; (in_w * in_h * 4) as usize];
    let mut click_index = 0usize;
    let mut move_index = 0usize;
    let mut last_cursor: Option<(f32, f32)> = None;

    for frame_idx in 0..total_frames {
        if cancel.load(Ordering::SeqCst) {
            let _ = decoder.kill();
            let _ = encoder.abort();
            // Best effort cleanup.
            let _ = std::fs::remove_file(&output_path);
            update_export_status(export_id, ExportStatus::Cancelled);
            return Ok(());
        }

        if let Err(_) = decoder_out.read_exact(&mut frame_buffer) {
            break;
        }

        // Move buffer into an image without allocation; recover vec at the end of the loop.
        let input_img = image::RgbaImage::from_raw(in_w, in_h, std::mem::take(&mut frame_buffer))
            .ok_or_else(|| Error::Internal("Failed to build input frame".to_string()))?;

        let t_ns = frame_idx as i64 * frame_interval_ns;
        let cam = sample_camera(&camera_track, t_ns, in_w, in_h);
        let crop = compute_crop_rect(in_w, in_h, cam.x, cam.y, cam.zoom);

        // Update cursor position.
        while move_index < move_events.len() && move_events[move_index].0 <= t_ns {
            let (_, xn, yn) = move_events[move_index];
            last_cursor = Some((xn, yn));
            move_index += 1;
        }

        // Collect recent clicks.
        while click_index < click_events.len() && click_events[click_index].0 <= t_ns {
            click_index += 1;
        }

        let mut fg = render_foreground(&input_img, crop, fg_w, fg_h);

        if project_data.render.click_effect {
            apply_click_ripples(
                &mut fg,
                &click_events,
                click_index,
                t_ns,
                crop,
                in_w,
                in_h,
                fg_w,
                fg_h,
                project_data.render.cursor_color,
            );
        }

        // Cursor overlay (optional).
        if let Some((xn, yn)) = last_cursor {
            draw_cursor(
                &mut fg,
                xn,
                yn,
                crop,
                in_w,
                in_h,
                fg_w,
                fg_h,
                project_data.render.cursor_size,
                project_data.render.cursor_color,
            );
        }

        apply_rounded_corners(&mut fg, corner_radius);

        let mut out = if template == TemplateId::BlurBackdrop {
            make_blur_backdrop_background(&input_img, crop, out_w, out_h)
        } else {
            base_bg.clone()
        };

        if let Some(ref shadow) = shadow_layer {
            image::imageops::overlay(&mut out, shadow, 0, 0);
        }

        image::imageops::overlay(&mut out, &fg, fg_x as i64, fg_y as i64);

        encoder.write_frame(out.as_raw())?;

        // Recover buffer for next read.
        frame_buffer = input_img.into_raw();

        if last_progress_emit.elapsed() >= std::time::Duration::from_millis(250) {
            let progress = (frame_idx as f64 / total_frames as f64).clamp(0.0, 1.0);
            let elapsed = started.elapsed().as_secs_f64();
            let eta_seconds = if progress > 0.01 {
                (elapsed / progress) - elapsed
            } else {
                estimated_eta_seconds(duration_ns)
            };

            update_export_status(
                export_id,
                ExportStatus::Exporting {
                    progress,
                    eta_seconds,
                },
            );

            let _ = app.emit(
                "export_progress",
                ExportProgressEvent {
                    export_id: export_id.to_string(),
                    progress,
                    eta_seconds,
                    current_frame: frame_idx,
                    total_frames,
                },
            );

            last_progress_emit = Instant::now();
        }
    }

    // Drain/finish processes.
    let _ = decoder.wait();
    encoder.finish()?;

    // Update project export record.
    let file_size = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
    let ts = chrono::Utc::now().to_rfc3339();
    let file_name = output_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "export.mp4".to_string());

    project_data.exports.push(ExportRecord {
        timestamp: ts,
        preset: params.preset,
        file_name: file_name.clone(),
        file_size_bytes: file_size,
        duration_ns,
    });
    project_data.updated_at = chrono::Utc::now().to_rfc3339();
    let _ = project::save_project(&project_data);

    update_export_status(
        export_id,
        ExportStatus::Completed {
            output_path: output_path.to_string_lossy().to_string(),
        },
    );

    let _ = app.emit(
        "export_completed",
        ExportCompletedEvent {
            export_id: export_id.to_string(),
            output_path: output_path.to_string_lossy().to_string(),
            file_size_bytes: file_size,
            duration_seconds: duration_ns as f64 / 1_000_000_000.0,
        },
    );

    Ok(())
}

fn estimated_eta_seconds(duration_ns: i64) -> f64 {
    (duration_ns as f64 / 1_000_000_000.0).max(0.0)
}

fn spawn_ffmpeg_decoder(input_video: &Path) -> Result<Child> {
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
    ]);
    cmd.arg(input_video.as_os_str());
    cmd.args([
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-vsync",
        "0",
        "pipe:1",
    ]);

    let child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    Ok(child)
}

#[derive(Clone, Copy)]
struct CameraSample {
    x: f32,
    y: f32,
    zoom: f32,
}

fn sample_camera(track: &[CameraKeyframe], t_ns: i64, in_w: u32, in_h: u32) -> CameraSample {
    if track.is_empty() {
        return CameraSample {
            x: in_w as f32 / 2.0,
            y: in_h as f32 / 2.0,
            zoom: 1.0,
        };
    }

    let interval_ns = 100_000_000i64;
    let idx = (t_ns / interval_ns).max(0) as usize;
    if idx + 1 >= track.len() {
        let last = &track[track.len() - 1];
        return CameraSample {
            x: last.x,
            y: last.y,
            zoom: last.zoom,
        };
    }

    let a = &track[idx];
    let b = &track[idx + 1];
    let local = (t_ns - a.t_ns).max(0) as f32 / interval_ns as f32;
    let lerp = |u: f32, v: f32| u + (v - u) * local.clamp(0.0, 1.0);
    CameraSample {
        x: lerp(a.x, b.x),
        y: lerp(a.y, b.y),
        zoom: lerp(a.zoom, b.zoom).clamp(1.0, 2.0),
    }
}

#[derive(Clone, Copy)]
struct CropRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

fn compute_crop_rect(in_w: u32, in_h: u32, cam_x: f32, cam_y: f32, zoom: f32) -> CropRect {
    let (base_w, base_h) = base_crop_size(in_w, in_h);
    let z = zoom.max(1.0);
    let mut crop_w = (base_w as f32 / z).round().max(1.0) as u32;
    let mut crop_h = (base_h as f32 / z).round().max(1.0) as u32;

    crop_w = crop_w.min(in_w);
    crop_h = crop_h.min(in_h);

    let max_x = in_w.saturating_sub(crop_w) as f32;
    let max_y = in_h.saturating_sub(crop_h) as f32;

    let mut x = (cam_x - crop_w as f32 / 2.0).round();
    let mut y = (cam_y - crop_h as f32 / 2.0).round();
    x = x.clamp(0.0, max_x);
    y = y.clamp(0.0, max_y);

    CropRect {
        x: x as u32,
        y: y as u32,
        w: crop_w,
        h: crop_h,
    }
}

fn render_foreground(
    input: &image::RgbaImage,
    crop: CropRect,
    fg_w: u32,
    fg_h: u32,
) -> image::RgbaImage {
    let cropped = image::imageops::crop_imm(input, crop.x, crop.y, crop.w, crop.h).to_image();
    image::imageops::resize(&cropped, fg_w, fg_h, image::imageops::FilterType::Triangle)
}

fn make_base_background(template: TemplateId, out_w: u32, out_h: u32) -> image::RgbaImage {
    use image::Rgba;
    let (r, g, b) = match template {
        TemplateId::CleanLight => (247, 248, 250),
        TemplateId::DarkStudio => (14, 15, 20),
        TemplateId::BlurBackdrop => (10, 10, 10),
    };
    image::ImageBuffer::from_pixel(out_w, out_h, Rgba([r, g, b, 255]))
}

fn make_shadow_layer(
    template: TemplateId,
    out_w: u32,
    out_h: u32,
    fg_x: u32,
    fg_y: u32,
    fg_w: u32,
    fg_h: u32,
    radius: u32,
) -> Option<image::RgbaImage> {
    if template == TemplateId::BlurBackdrop {
        return None;
    }

    use image::Rgba;
    let mut layer = image::ImageBuffer::from_pixel(out_w, out_h, Rgba([0, 0, 0, 0]));
    let mut shadow = image::ImageBuffer::from_pixel(fg_w, fg_h, Rgba([0, 0, 0, 120]));
    apply_rounded_corners(&mut shadow, radius);

    // Blur the shadow.
    let shadow = image::imageops::blur(&shadow, 12.0);

    let offset_y = if template == TemplateId::DarkStudio { 8 } else { 6 };
    image::imageops::overlay(
        &mut layer,
        &shadow,
        fg_x as i64,
        (fg_y + offset_y) as i64,
    );
    Some(layer)
}

fn make_blur_backdrop_background(
    input: &image::RgbaImage,
    crop: CropRect,
    out_w: u32,
    out_h: u32,
) -> image::RgbaImage {
    let cropped = image::imageops::crop_imm(input, crop.x, crop.y, crop.w, crop.h).to_image();
    let scaled = image::imageops::resize(&cropped, out_w, out_h, image::imageops::FilterType::Triangle);
    let blurred = image::imageops::blur(&scaled, 10.0);

    // Darken slightly for contrast.
    let mut out = blurred;
    for p in out.pixels_mut() {
        p.0[0] = (p.0[0] as f32 * 0.8) as u8;
        p.0[1] = (p.0[1] as f32 * 0.8) as u8;
        p.0[2] = (p.0[2] as f32 * 0.8) as u8;
    }
    out
}

fn apply_rounded_corners(img: &mut image::RgbaImage, radius: u32) {
    if radius == 0 {
        return;
    }
    let w = img.width();
    let h = img.height();
    let r = radius.min(w / 2).min(h / 2) as i32;
    if r <= 0 {
        return;
    }

    let r_f = r as f32;
    let corners = [
        (0, 0, r - 1, r - 1),
        ((w as i32 - r), 0, (w as i32 - r), r - 1),
        (0, (h as i32 - r), r - 1, (h as i32 - r)),
        ((w as i32 - r), (h as i32 - r), (w as i32 - r), (h as i32 - r)),
    ];

    for (x0, y0, cx, cy) in corners {
        for y in 0..r {
            for x in 0..r {
                let px = x0 + x;
                let py = y0 + y;
                if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                    continue;
                }
                let dx = (px - cx) as f32;
                let dy = (py - cy) as f32;
                if (dx * dx + dy * dy).sqrt() > r_f {
                    let p = img.get_pixel_mut(px as u32, py as u32);
                    p.0[3] = 0;
                }
            }
        }
    }
}

fn apply_click_ripples(
    fg: &mut image::RgbaImage,
    clicks: &[(i64, f32, f32)],
    click_index: usize,
    t_ns: i64,
    crop: CropRect,
    in_w: u32,
    in_h: u32,
    fg_w: u32,
    fg_h: u32,
    cursor_color: CursorColor,
) {
    let window_ns = 300_000_000i64;
    let start = click_index.saturating_sub(32);
    let color = match cursor_color {
        CursorColor::White => [255, 255, 255],
        CursorColor::Black => [0, 0, 0],
    };

    for &(ct, xn, yn) in &clicks[start..click_index] {
        let age = t_ns.saturating_sub(ct);
        if age < 0 || age > window_ns {
            continue;
        }

        let progress = age as f32 / window_ns as f32;
        let radius = (progress * (fg_w.min(fg_h) as f32) * 0.12).max(2.0);
        let thickness = (2.0 + (1.0 - progress) * 3.0).max(1.0);
        let alpha = ((1.0 - progress) * 200.0).clamp(0.0, 200.0) as u8;

        if let Some((cx, cy)) =
            map_norm_to_fg(xn, yn, crop, in_w, in_h, fg_w, fg_h)
        {
            draw_ring(fg, cx, cy, radius, thickness, color, alpha);
        }
    }
}

fn draw_cursor(
    fg: &mut image::RgbaImage,
    xn: f32,
    yn: f32,
    crop: CropRect,
    in_w: u32,
    in_h: u32,
    fg_w: u32,
    fg_h: u32,
    size: CursorSize,
    color: CursorColor,
) {
    let (base, border) = match size {
        CursorSize::Small => (6.0, 2.0),
        CursorSize::Medium => (8.0, 2.0),
        CursorSize::Large => (10.0, 2.5),
    };

    let fill = match color {
        CursorColor::White => [255, 255, 255],
        CursorColor::Black => [0, 0, 0],
    };
    let stroke = match color {
        CursorColor::White => [0, 0, 0],
        CursorColor::Black => [255, 255, 255],
    };

    if let Some((cx, cy)) = map_norm_to_fg(xn, yn, crop, in_w, in_h, fg_w, fg_h) {
        draw_filled_circle(fg, cx, cy, base + border, stroke, 200);
        draw_filled_circle(fg, cx, cy, base, fill, 230);
    }
}

fn map_norm_to_fg(
    xn: f32,
    yn: f32,
    crop: CropRect,
    in_w: u32,
    in_h: u32,
    fg_w: u32,
    fg_h: u32,
) -> Option<(f32, f32)> {
    if xn.is_nan() || yn.is_nan() {
        return None;
    }
    let x_in = (xn * in_w as f32).clamp(0.0, in_w as f32);
    let y_in = (yn * in_h as f32).clamp(0.0, in_h as f32);

    if x_in < crop.x as f32
        || y_in < crop.y as f32
        || x_in > (crop.x + crop.w) as f32
        || y_in > (crop.y + crop.h) as f32
    {
        return None;
    }

    let sx = fg_w as f32 / crop.w as f32;
    let sy = fg_h as f32 / crop.h as f32;
    let x_fg = (x_in - crop.x as f32) * sx;
    let y_fg = (y_in - crop.y as f32) * sy;
    Some((x_fg, y_fg))
}

fn draw_ring(
    img: &mut image::RgbaImage,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    rgb: [u8; 3],
    alpha: u8,
) {
    let r0 = (radius - thickness / 2.0).max(0.0);
    let r1 = radius + thickness / 2.0;
    let x0 = (cx - r1).floor().max(0.0) as i32;
    let y0 = (cy - r1).floor().max(0.0) as i32;
    let x1 = (cx + r1).ceil().min(img.width() as f32 - 1.0) as i32;
    let y1 = (cy + r1).ceil().min(img.height() as f32 - 1.0) as i32;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d >= r0 && d <= r1 {
                blend_pixel(img, x as u32, y as u32, rgb, alpha);
            }
        }
    }
}

fn draw_filled_circle(
    img: &mut image::RgbaImage,
    cx: f32,
    cy: f32,
    radius: f32,
    rgb: [u8; 3],
    alpha: u8,
) {
    let x0 = (cx - radius).floor().max(0.0) as i32;
    let y0 = (cy - radius).floor().max(0.0) as i32;
    let x1 = (cx + radius).ceil().min(img.width() as f32 - 1.0) as i32;
    let y1 = (cy + radius).ceil().min(img.height() as f32 - 1.0) as i32;
    let r2 = radius * radius;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if (dx * dx + dy * dy) <= r2 {
                blend_pixel(img, x as u32, y as u32, rgb, alpha);
            }
        }
    }
}

fn blend_pixel(img: &mut image::RgbaImage, x: u32, y: u32, rgb: [u8; 3], alpha: u8) {
    use image::Rgba;
    let dst = img.get_pixel_mut(x, y);
    let src_a = alpha as f32 / 255.0;
    let dst_a = dst.0[3] as f32 / 255.0;

    let out_a = src_a + dst_a * (1.0 - src_a);
    if out_a <= 0.0 {
        *dst = Rgba([0, 0, 0, 0]);
        return;
    }

    for c in 0..3 {
        let src = rgb[c] as f32 / 255.0;
        let d = dst.0[c] as f32 / 255.0;
        let out = (src * src_a + d * dst_a * (1.0 - src_a)) / out_a;
        dst.0[c] = (out * 255.0).clamp(0.0, 255.0) as u8;
    }
    dst.0[3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
}
