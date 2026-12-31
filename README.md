# Nova Replay

Nova Replay is a client-side camera recording and replay prototype for Horizon (Minecraft Java Edition rewritten in Rust).

## Implemented in the current prototype

- Camera-pose capture through Horizon's client camera hook.
- Recording toggle (R), with a bounded buffer of up to 6,000 samples.
- Replay playback (P), pause/resume (O), and smoothstep camera interpolation.
- Free-camera toggle (V) with keyboard movement using the current camera pose as its starting point.
- Save (K) and load (L) the current recording as `latest.nrep` in the mod's data folder.
- Versioned recording format with validation for malformed, non-finite, and unordered samples.
- Unit tests for recording, interpolation, playback controls, and free-camera math.

## Controls

| Key | Action |
|---|---|
| V | Toggle free camera |
| R | Start/stop recording |
| P | Play the current recording |
| O | Pause/resume replay |
| K | Save as `latest.nrep` |
| L | Load `latest.nrep` |

Free-camera movement uses the game's forward/back/left/right and jump/sneak mappings. The current prototype does not yet implement mouse-look input, a replay timeline/editor, multiple recording slots, or video export.

## Compatibility

Horizon does not load Fabric/NeoForge Java `.jar` mods directly. Horizon code mods use Rust and the Horizon Mod SDK, packaged as `.hmod`. This project is pinned to the Horizon build and SDK recorded in `horizon-mod.toml`.

## Validation status

GitHub Actions is configured to install the pinned SDK, run formatting, Clippy and unit tests, build the native `.hmod` package, and check the resulting package. The latest workflow run is still in progress at the SDK-tool installation step. A successful CI build and an in-game test are still required before this can be called a verified playable release.

## Not yet implemented

- Mouse-look for free camera.
- On-screen recording/playback status and error messages.
- Replay timeline, scrubbing UI, and camera-path editing.
- Multiple named recordings and file selection.
- Video export.
- Verified in-game compatibility testing.
