//! Nova Replay — Horizon camera and recording integration prototype.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

pub mod replay;

use mod_api::{self, CameraPoseEvent, ClientHost, Hooks};
use replay::{CameraSample, FreeCamera, Playback, Recording};

const MOD_ID: &str = "nova_replay";
#[derive(Default)]
struct NovaReplay;

static TICK: AtomicU64 = AtomicU64::new(0);
static RECORDING_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING: Mutex<Option<Recording>> = Mutex::new(None);
static LAST_POSE: Mutex<Option<CameraSample>> = Mutex::new(None);
static FREE_CAMERA: Mutex<Option<FreeCamera>> = Mutex::new(None);
static FREE_CAMERA_MILLIS: AtomicU64 = AtomicU64::new(0);
static PLAYBACK: Mutex<Option<Playback>> = Mutex::new(None);
static PLAYBACK_POSE: Mutex<Option<CameraSample>> = Mutex::new(None);

pub fn start_recording() -> bool {
    let Ok(mut recording) = RECORDING.lock() else { return false };
    *recording = Some(Recording::new());
    RECORDING_ACTIVE.store(true, Ordering::Relaxed);
    true
}
pub fn stop_recording() -> bool {
    RECORDING_ACTIVE.store(false, Ordering::Relaxed);
    RECORDING.lock().is_ok_and(|r| r.is_some())
}
pub fn recording_text() -> Option<String> {
    RECORDING.lock().ok()?.as_ref().map(Recording::to_text)
}
pub fn set_free_camera(position: [f64; 3], yaw: f32, pitch: f32, speed: f64) -> bool {
    let Some(mut camera) = FreeCamera::new(position, yaw, pitch) else { return false };
    if !camera.set_speed(speed) { return false; }
    let Ok(mut active) = FREE_CAMERA.lock() else { return false };
    *active = Some(camera);
    true
}
pub fn update_free_camera(position: [f64; 3], yaw: f32, pitch: f32) -> bool {
    if !position.iter().all(|v| v.is_finite()) || !yaw.is_finite() || !pitch.is_finite() { return false; }
    let Ok(mut active) = FREE_CAMERA.lock() else { return false };
    let Some(camera) = active.as_mut() else { return false };
    camera.position = position;
    camera.yaw = yaw.rem_euclid(360.0);
    camera.pitch = pitch.clamp(-89.9, 89.9);
    true
}
pub fn clear_free_camera() {
    if let Ok(mut active) = FREE_CAMERA.lock() { *active = None; }
}

#[mod_api::horizon_mod]
impl Hooks for NovaReplay {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        registrar.register_key_mapping(mod_api::KeyRegistration::new("toggle_camera", "key.keyboard.v").label("Toggle Free Camera"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("toggle_record", "key.keyboard.r").label("Toggle Recording"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("play_replay", "key.keyboard.p").label("Play Replay"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("save_replay", "key.keyboard.k").label("Save Replay"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("load_replay", "key.keyboard.l").label("Load Replay"));
        registrar.register_key_mapping(mod_api::KeyRegistration::new("pause_replay", "key.keyboard.o").label("Pause or Resume Replay"));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        let tick = TICK.fetch_add(1, Ordering::Relaxed);
        if host.consume_click(MOD_ID, "toggle_record") {
            if RECORDING_ACTIVE.load(Ordering::Relaxed) { let _ = stop_recording(); }
            else { let _ = start_recording(); }
        }
        if host.consume_click(MOD_ID, "toggle_camera") {
            if let Ok(mut active) = FREE_CAMERA.lock() {
                if active.is_some() { *active = None; }
                else if let Ok(last) = LAST_POSE.lock() {
                    if let Some(pose) = *last {
                        *active = FreeCamera::new(pose.position, pose.yaw, pose.pitch);
                        FREE_CAMERA_MILLIS.store(host.millis(), Ordering::Relaxed);
                    }
                }
            }
        }
        // Save and load the latest recording through Horizon's checked mod data store.
        if host.consume_click(MOD_ID, "save_replay") {
            let text = RECORDING.lock().ok().and_then(|recording| recording.as_ref().map(Recording::to_text));
            if let Some(text) = text {
                if let Ok(path) = mod_api::ConfigPath::new("latest.nrep") {
                    let _ = host.data_files().write(&path, text.as_bytes());
                }
            }
        }
        if host.consume_click(MOD_ID, "load_replay") {
            if let Ok(path) = mod_api::ConfigPath::new("latest.nrep") {
                if let Ok(bytes) = host.data_files().read(&path) {
                    if let Ok(text) = String::from_utf8(bytes) {
                        if let Ok(loaded) = Recording::from_text(&text) {
                            if let Ok(mut recording) = RECORDING.lock() { *recording = Some(loaded); }
                            RECORDING_ACTIVE.store(false, Ordering::Relaxed);
                            if let Ok(mut playback) = PLAYBACK.lock() { *playback = None; }
                            if let Ok(mut pose) = PLAYBACK_POSE.lock() { *pose = None; }
                        }
                    }
                }
            }
        }

        if host.consume_click(MOD_ID, "play_replay") {
            if let Ok(recording) = RECORDING.lock() {
                if let Some(recording) = recording.as_ref() {
                    if let Some(first) = recording.samples().first() {
                        let mut playback = Playback::default();
                        let _ = playback.seek(first.tick as f64, recording);
                        playback.play();
                        if let Ok(mut active) = PLAYBACK.lock() { *active = Some(playback); }
                    }
                }
            }
        }

        if host.consume_click(MOD_ID, "pause_replay") {
            if let Ok(mut playback) = PLAYBACK.lock() {
                if let Some(active) = playback.as_mut() {
                    if active.is_playing() { active.pause(); } else { active.play(); }
                }
            }
        }

        // Capture exactly once per game tick, using the latest rendered camera pose.
        if RECORDING_ACTIVE.load(Ordering::Relaxed) {
            if let (Ok(last), Ok(mut recording)) = (LAST_POSE.lock(), RECORDING.lock()) {
                if let (Some(pose), Some(recording)) = (*last, recording.as_mut()) {
                    let _ = recording.push(CameraSample { tick, ..pose });
                }
            }
        }

        // Advance playback by game ticks, not render frames, so speed is FPS-independent.
        if let (Ok(recording), Ok(mut playback)) = (RECORDING.lock(), PLAYBACK.lock()) {
            if let (Some(recording), Some(playback)) = (recording.as_ref(), playback.as_mut()) {
                if let Some(sample) = playback.advance_cinematic(1.0, recording) {
                    if let Ok(mut pose) = PLAYBACK_POSE.lock() { *pose = Some(sample); }
                } else if let Ok(mut pose) = PLAYBACK_POSE.lock() {
                    *pose = None;
                }
            }
        }
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        let current = CameraSample {
            tick: TICK.load(Ordering::Relaxed),
            position: *event.position,
            yaw: event.yaw,
            pitch: event.pitch,
        };
        if let Ok(mut last) = LAST_POSE.lock() { *last = Some(current); }

        if let Ok(mut active) = FREE_CAMERA.lock() {
            if let Some(camera) = active.as_mut() {
                let now = host.millis();
                let previous = FREE_CAMERA_MILLIS.swap(now, Ordering::Relaxed);
                let elapsed = (now.saturating_sub(previous).min(100) as f64) / 1000.0;
                let held = |name: &str| host.mapping(name).ok().flatten().is_some_and(|mapping| mapping.down);
                let forward = (if held("key.forward") { 1.0 } else { 0.0 }) - (if held("key.back") { 1.0 } else { 0.0 });
                let right = (if held("key.right") { 1.0 } else { 0.0 }) - (if held("key.left") { 1.0 } else { 0.0 });
                let up = (if held("key.jump") { 1.0 } else { 0.0 }) - (if held("key.sneak") { 1.0 } else { 0.0 });
                let _ = camera.move_local(forward, right, up, elapsed);
                *event.position = camera.position;
                event.yaw = camera.yaw;
                event.pitch = camera.pitch;
            }
        }

        if let Ok(pose) = PLAYBACK_POSE.lock() {
            if let Some(sample) = *pose {
                *event.position = sample.position;
                event.yaw = sample.yaw;
                event.pitch = sample.pitch;
            }
        }
    }
}
