//! Nova Replay — Horizon camera and recording integration prototype.
//!
//! Camera samples are captured from Horizon's rendered camera-pose hook.
//! The free-camera pose can be set/cleared by a future controls/UI layer.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

pub mod replay;

use mod_api::{self, CameraPoseEvent, ClientHost, Hooks};
use replay::{CameraSample, FreeCamera, Playback, Recording};

#[derive(Default)]
struct NovaReplay;

static CAMERA_FRAME: AtomicU32 = AtomicU32::new(0);
static RECORDING_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING: Mutex<Option<Recording>> = Mutex::new(None);
static FREE_CAMERA: Mutex<Option<FreeCamera>> = Mutex::new(None);
static PLAYBACK: Mutex<Option<Playback>> = Mutex::new(None);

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
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        registrar.register_key_mapping(mod_api::KeyRegistration::new("toggle_camera", "key.keyboard.v").label("Toggle Free Camera"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("toggle_record", "key.keyboard.r").label("Toggle Recording"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("play_replay", "key.keyboard.p").label("Play Replay"));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        if host.consume_click("nova_replay", "toggle_record") {
            if RECORDING_ACTIVE.load(Ordering::Relaxed) { let _ = stop_recording(); } else { let _ = start_recording(); }
        }
        if host.consume_click("nova_replay", "toggle_camera") {
            if let Ok(mut camera) = FREE_CAMERA.lock() {
                if camera.is_some() { *camera = None; }
                else { *camera = Some(FreeCamera::new([0.0; 3], 0.0, 0.0).unwrap()); }
            }
        }
        if host.consume_click("nova_replay", "play_replay") {
            if let Ok(recording) = RECORDING.lock() {
                if let Some(recording) = recording.as_ref() {
                    if !recording.is_empty() {
                        let mut playback = Playback::default();
                        let _ = playback.seek(recording.samples()[0].tick as f64, recording);
                        playback.play();
                        if let Ok(mut active) = PLAYBACK.lock() { *active = Some(playback); }
                    }
                }
            }
        }
    }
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

        if let Ok(mut active) = FREE_CAMERA.lock() {
            if let Some(camera) = active.as_mut() {
                let held = |name: &str| host.mapping(name).ok().flatten().is_some_and(|mapping| mapping.down);
                let forward = (if held("key.forward") { 1.0 } else { 0.0 }) - (if held("key.back") { 1.0 } else { 0.0 });
                let right = (if held("key.right") { 1.0 } else { 0.0 }) - (if held("key.left") { 1.0 } else { 0.0 });
                let up = (if held("key.jump") { 1.0 } else { 0.0 }) - (if held("key.sneak") { 1.0 } else { 0.0 });
                let _ = camera.move_local(forward, right, up, 0.05);
                event.position = camera.position;
                event.yaw = camera.yaw;
                event.pitch = camera.pitch;
            }
        }

        if let (Ok(recording), Ok(mut playback)) = (RECORDING.lock(), PLAYBACK.lock()) {
            if let (Some(recording), Some(playback)) = (recording.as_ref(), playback.as_mut()) {
                if let Some(sample) = playback.advance(1.0, recording) {
                    event.position = sample.position;
                    event.yaw = sample.yaw;
                    event.pitch = sample.pitch;
                } else {
                    playback.pause();
                }
            }
        }
    }
}
