//! Windows global mouse event capture (WH_MOUSE_LL)

#![cfg(target_os = "windows")]

use crate::capture::session::SharedRecordingClock;
use crate::capture::RecordingState;
use crate::events::mouse::normalize_coordinates;
use crate::events::{MouseButtonEvent, MouseMoveEvent, ScrollEvent};
use crate::project::storage::EventWriter;
use crate::{Error, Result};
use crossbeam_channel::{Receiver, Sender};
use once_cell::sync::Lazy;
use parking_lot::{Mutex, RwLock};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, GetWindowRect, PeekMessageW, PostThreadMessageW,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, HHOOK, MSG, MSLLHOOKSTRUCT,
    PM_NOREMOVE, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

const MOVE_SAMPLE_INTERVAL_NS: i64 = 8_333_000; // ~120Hz

#[derive(Debug, Clone, Copy)]
enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy)]
enum RawMouseEventKind {
    Move,
    ButtonDown(MouseButton),
    ButtonUp(MouseButton),
    Wheel { delta_x: i32, delta_y: i32 },
}

#[derive(Debug, Clone, Copy)]
struct RawMouseEvent {
    t_ns: i64,
    x: i32,
    y: i32,
    kind: RawMouseEventKind,
}

struct HookContext {
    sender: Sender<RawMouseEvent>,
    stop_flag: Arc<AtomicBool>,
    clock: SharedRecordingClock,
    recording_state: Arc<RwLock<RecordingState>>,
    last_move_sample_ns: AtomicI64,
}

static HOOK_CONTEXT: Lazy<Mutex<Option<HookContext>>> = Lazy::new(|| Mutex::new(None));

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    let guard = HOOK_CONTEXT.lock();
    let Some(ctx) = guard.as_ref() else {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    };

    if ctx.stop_flag.load(Ordering::SeqCst) {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    // Only record while actively recording.
    let state = *ctx.recording_state.read();
    if state != RecordingState::Recording {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
    let x = info.pt.x;
    let y = info.pt.y;
    let t_ns = ctx.clock.lock().elapsed_ns();

    let msg = wparam.0 as u32;
    let kind = match msg {
        WM_MOUSEMOVE => {
            let last = ctx.last_move_sample_ns.load(Ordering::Relaxed);
            if last >= 0 && t_ns.saturating_sub(last) < MOVE_SAMPLE_INTERVAL_NS {
                return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
            }
            ctx.last_move_sample_ns.store(t_ns, Ordering::Relaxed);
            RawMouseEventKind::Move
        }
        WM_LBUTTONDOWN => RawMouseEventKind::ButtonDown(MouseButton::Left),
        WM_LBUTTONUP => RawMouseEventKind::ButtonUp(MouseButton::Left),
        WM_RBUTTONDOWN => RawMouseEventKind::ButtonDown(MouseButton::Right),
        WM_RBUTTONUP => RawMouseEventKind::ButtonUp(MouseButton::Right),
        WM_MBUTTONDOWN => RawMouseEventKind::ButtonDown(MouseButton::Middle),
        WM_MBUTTONUP => RawMouseEventKind::ButtonUp(MouseButton::Middle),
        WM_MOUSEWHEEL => {
            let delta = ((info.mouseData >> 16) as i16) as i32;
            RawMouseEventKind::Wheel {
                delta_x: 0,
                delta_y: delta,
            }
        }
        WM_MOUSEHWHEEL => {
            let delta = ((info.mouseData >> 16) as i16) as i32;
            RawMouseEventKind::Wheel {
                delta_x: delta,
                delta_y: 0,
            }
        }
        _ => {
            return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
        }
    };

    let _ = ctx.sender.try_send(RawMouseEvent { t_ns, x, y, kind });
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

fn parse_hwnd(window_id: &str) -> Result<HWND> {
    let hwnd_value: isize = window_id
        .parse()
        .map_err(|_| Error::WindowNotFound(window_id.to_string()))?;
    Ok(HWND(hwnd_value as *mut std::ffi::c_void))
}

fn get_window_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            Some(rect)
        } else {
            None
        }
    }
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

/// Handle for a running mouse event recorder.
pub struct MouseEventRecorder {
    stop_flag: Arc<AtomicBool>,
    hook_thread_id: u32,
    hook_thread: Option<std::thread::JoinHandle<()>>,
    writer_thread: Option<std::thread::JoinHandle<()>>,
}

impl MouseEventRecorder {
    pub fn start(
        window_id: &str,
        output_path: PathBuf,
        clock: SharedRecordingClock,
        recording_state: Arc<RwLock<RecordingState>>,
    ) -> Result<Self> {
        ensure_parent_dir(&output_path)?;

        let target_hwnd = parse_hwnd(window_id)?;
        let target_hwnd_raw = target_hwnd.0 as isize;
        let stop_flag = Arc::new(AtomicBool::new(false));

        let (event_tx, event_rx) = crossbeam_channel::unbounded::<RawMouseEvent>();
        let (thread_id_tx, thread_id_rx) = crossbeam_channel::bounded::<u32>(1);

        // Hook thread installs the global hook and runs a message loop.
        let stop_flag_hook = stop_flag.clone();
        let clock_hook = clock.clone();
        let state_hook = recording_state.clone();
        let event_tx_hook = event_tx.clone();

        let hook_thread = std::thread::spawn(move || unsafe {
            // Prepare context for callback.
            *HOOK_CONTEXT.lock() = Some(HookContext {
                sender: event_tx_hook,
                stop_flag: stop_flag_hook.clone(),
                clock: clock_hook,
                recording_state: state_hook,
                last_move_sample_ns: AtomicI64::new(-1),
            });

            let hook = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), None, 0) {
                Ok(h) => h,
                Err(e) => {
                    tracing::error!("SetWindowsHookExW(WH_MOUSE_LL) failed: {}", e);
                    *HOOK_CONTEXT.lock() = None;
                    let _ = thread_id_tx.send(0);
                    return;
                }
            };

            if hook.is_invalid() {
                tracing::error!("SetWindowsHookExW returned invalid hook handle");
                *HOOK_CONTEXT.lock() = None;
                let _ = thread_id_tx.send(0);
                return;
            }

            // Ensure the thread has a message queue.
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);

            let thread_id = GetCurrentThreadId();
            let _ = thread_id_tx.send(thread_id);

            while !stop_flag_hook.load(Ordering::SeqCst) {
                let result: BOOL = GetMessageW(&mut msg, None, 0, 0);
                if result.0 == 0 {
                    // WM_QUIT
                    break;
                }
                if result.0 < 0 {
                    break;
                }

                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = UnhookWindowsHookEx(hook);
            *HOOK_CONTEXT.lock() = None;
        });

        let hook_thread_id = thread_id_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap_or(0);

        if hook_thread_id == 0 {
            let _ = hook_thread.join();
            return Err(Error::Internal("Failed to start mouse hook thread".to_string()));
        }

        // Writer thread persists events to JSONL.
        let stop_flag_writer = stop_flag.clone();
        let writer_thread = std::thread::spawn(move || {
            let target_hwnd = HWND(target_hwnd_raw as *mut std::ffi::c_void);
            if let Err(e) = writer_loop(output_path, target_hwnd, event_rx, stop_flag_writer) {
                tracing::error!("Mouse event writer failed: {}", e);
            }
        });

        Ok(Self {
            stop_flag,
            hook_thread_id,
            hook_thread: Some(hook_thread),
            writer_thread: Some(writer_thread),
        })
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        unsafe {
            let _ = PostThreadMessageW(self.hook_thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }

        if let Some(handle) = self.hook_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.writer_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for MouseEventRecorder {
    fn drop(&mut self) {
        self.stop();
    }
}

fn writer_loop(
    output_path: PathBuf,
    target_hwnd: HWND,
    receiver: Receiver<RawMouseEvent>,
    stop_flag: Arc<AtomicBool>,
) -> Result<()> {
    let mut writer = EventWriter::new(&output_path)?;
    let mut last_flush = Instant::now();

    while !stop_flag.load(Ordering::SeqCst) || !receiver.is_empty() {
        match receiver.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(event) => {
                let rect = get_window_rect(target_hwnd);

                let (in_window, x_norm, y_norm) = match rect {
                    Some(r) => {
                        let window_x = r.left;
                        let window_y = r.top;
                        let window_w = (r.right - r.left).max(1) as u32;
                        let window_h = (r.bottom - r.top).max(1) as u32;

                        match normalize_coordinates(event.x, event.y, window_x, window_y, window_w, window_h) {
                            Some((x, y)) => (true, Some(x), Some(y)),
                            None => (false, None, None),
                        }
                    }
                    None => (false, None, None),
                };

                match event.kind {
                    RawMouseEventKind::Move => {
                        let ev = MouseMoveEvent::new(event.t_ns, in_window, x_norm, y_norm);
                        let _ = writer.write_mouse_move(&ev);
                    }
                    RawMouseEventKind::ButtonDown(btn) => {
                        let button = match btn {
                            MouseButton::Left => "left",
                            MouseButton::Right => "right",
                            MouseButton::Middle => "middle",
                        };
                        let ev = MouseButtonEvent::mouse_down(event.t_ns, button, in_window, x_norm, y_norm);
                        let _ = writer.write_mouse_button(&ev);
                    }
                    RawMouseEventKind::ButtonUp(btn) => {
                        let button = match btn {
                            MouseButton::Left => "left",
                            MouseButton::Right => "right",
                            MouseButton::Middle => "middle",
                        };
                        let ev = MouseButtonEvent::mouse_up(event.t_ns, button, in_window, x_norm, y_norm);
                        let _ = writer.write_mouse_button(&ev);
                    }
                    RawMouseEventKind::Wheel { delta_x, delta_y } => {
                        let ev = ScrollEvent {
                            t_ns: event.t_ns,
                            event_type: "scroll".to_string(),
                            delta_x: delta_x as f64,
                            delta_y: delta_y as f64,
                            in_window,
                            x_norm,
                            y_norm,
                        };
                        let _ = writer.write_scroll(&ev);
                    }
                }

                if last_flush.elapsed() >= std::time::Duration::from_millis(100) {
                    let _ = writer.flush();
                    last_flush = Instant::now();
                }
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
        }
    }

    writer.flush()?;
    Ok(())
}
