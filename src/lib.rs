//! Nova Replay — first cinematic-camera experiment for Horizon.
//!
//! This is a visual proof of the camera-pose hook, not a finished replay
//! system. It applies a small, smooth yaw offset to the rendered camera.
//! Player movement and server-side player rotation are left untouched.

use std::sync::atomic::{AtomicU32, Ordering};

pub mod replay;

use mod_api::{self, CameraPoseEvent, ClientHost, Hooks};

#[derive(Default)]
struct NovaReplay;

// Count rendered camera frames without locking or allocating in the render hook.
static CAMERA_FRAME: AtomicU32 = AtomicU32::new(0);

#[mod_api::horizon_mod]
impl Hooks for NovaReplay {
    /// First camera prototype: slowly orbit the rendered view.
    ///
    /// Horizon's camera-pose event exposes yaw and pitch in degrees. The
    /// offset is deliberately limited to the visual camera pose; it does not
    /// call set_local_rotation and therefore does not steer the player.
    fn camera_pose(&self, _host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        let frame = CAMERA_FRAME.fetch_add(1, Ordering::Relaxed) % 2400;
        let yaw_offset = frame as f32 * 0.15;
        event.yaw += yaw_offset;
    }
}
