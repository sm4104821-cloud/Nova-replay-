//! Nova Replay — Horizon camera and recording integration prototype.
//!
//! Camera samples are captured from Horizon's rendered camera-pose hook.
//! The free-camera pose can be set/cleared by a future controls/UI layer.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

pub mod replay;

use mod_api::{self, CameraPoseEvent, ClientHost, Hooks};
use replay::{CameraSample, FreeCamera, Recording};

#[derive(Default)]
struct NovaReplay;

static CAMERA_FRAME: AtomicU32 = AtomicU32::new(0);
static RECORDING_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING: Mutex<Option<Recording>> = Mutex::new(None);
static FREE_CAMERA: Mutex<Option<FreeCamera>> = Mutex::new(None);

/// Starts a fresh in-memory capture. Returns false if the recording lock is busy.
pub fn start_recording() -> bool {
    let Ok(mut recording) = RECORDING.lock() else { return false; };
    *recording = Some(Recording::new());
    RECORDING_ACTIVE.store(true, Ordering::Relaxed);
    true
}

/// Stops capture but keeps its samples available for export.
pub fn stop_recording() -> bool {
    RECORDING_ACTIVE.store(false, Ordering::Relaxed);
    RECORDING.lock().is_ok_and(|recording| recording.is_some())
}

/// Returns the current recording as .nrep text, if one exists.
pub fn recording_text() -> Option<String> {
    let recording = RECORDING.lock().ok()?;
    recording.as_ref().map(Recording::to_text)
}

/// Enables the independent rendered free-camera pose.
pub fn set_free_camera(position: [f64; 3], yaw: f32, pitch: f32, speed: f64) -> bool {
    let Some(mut camera) = FreeCamera::new(position, yaw, pitch) else { return false; };
    if !camera.set_speed(speed) { return false; }
    let Ok(mut active) = FREE_CAMERA.lock() else { return false; };
    *active = Some(camera);
    true
}

/// Updates the free-camera pose; movement input can be connected by the controls layer.
pub fn update_free_camera(position: [f64; 3], yaw: f32, pitch: f32) -> bool {
    if !position.iter().all(|v| v.is_finite()) || !yaw.is_finite() || !pitch.is_finite() {
        return false;
    }
    let Ok(mut active) = FREE_CAMERA.lock() else { return false; };
    let Some(camera) = active.as_mut() else { return false; };
    camera.position = position;
    camera.yaw = yaw.rem_euclid(360.0);
    camera.pitch = pitch.clamp(-89.9, 89.9);
    true
}

pub fn clear_free_camera() {
    if let Ok(mut active) = FREE_CAMERA.lock() {
        *active = None;
    }
}

#[mod_api::horizon_mod]
impl Hooks for NovaReplay {
    /// Capture the actual rendered camera pose and, when enabled, override it
    /// with an independent free-camera pose.
    fn camera_pose(&self, _host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        let frame = CAMERA_FRAME.fetch_add(1, Ordering::Relaxed) as u64;

        if RECORDING_ACTIVE.load(Ordering::Relaxed) {
            if let Ok(mut recording) = RECORDING.lock() {
                if let Some(recording) = recording.as_mut() {
                let _ = recording.push(CameraSample {
                    tick: frame,
                    position: event.position,
                    yaw: event.yaw,
                    pitch: event.pitch,
                });
                }
            }
        }

        if let Ok(active) = FREE_CAMERA.lock() {
            if let Some(camera) = active.as_ref() {
                event.position = camera.position;
                event.yaw = camera.yaw;
                event.pitch = camera.pitch;
            }
        }
    }
}
