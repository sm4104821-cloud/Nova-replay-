//! Nova Replay — early Horizon client-mod scaffold.
//!
//! This first milestone only registers the camera hook. It deliberately does
//! not claim to record or replay gameplay yet. Recording requires verified
//! entity/tick data hooks and a bounded storage format; playback needs a safe
//! camera-control design and must be tested against the pinned Horizon build.

use mod_api::{self, ClientHost, CameraPoseEvent, Hooks};

#[derive(Default)]
struct NovaReplay;

#[mod_api::horizon_mod]
impl Hooks for NovaReplay {
    /// Camera callback used by the future cinematic camera controller.
    ///
    /// The initial prototype leaves vanilla's camera unchanged. Keeping this
    /// hook in place gives the project a verified integration point to build on.
    fn camera_pose(&self, _host: &dyn ClientHost, _event: &mut CameraPoseEvent<'_>) {
        // TODO: Add user-controlled camera path playback after input and
        // camera placement APIs are confirmed for the pinned SDK.
    }
}
