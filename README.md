# Nova Replay

A replay and cinematic-camera mod project for Horizon (Minecraft Java Edition rewritten in Rust).

## Current status

This repository now contains:
- A client camera-pose hook experiment.
- Standalone free-camera pose math (movement, look, speed limits and pitch clamp), ready for Horizon hook integration.
- A bounded replay sample buffer (up to 6,000 camera samples).
- Position and rotation interpolation for fractional-tick playback.
- Deterministic playback controls (play, pause, seek, speed and stop-at-end) plus smoothstep easing, with unit tests.
- A versioned text recording format with real line breaks, finite-value checks, sample ordering checks and a bounded file size.
- Unit tests for the replay data core.
- GitHub Actions CI to format, lint, test, build and check the native `.hmod` package against the pinned SDK.

The recording buffer and file format are data-layer components. They are not yet connected to live gameplay or an in-game replay interface.

## Compatibility

Horizon does not load Fabric/NeoForge Java `.jar` mods directly. Horizon code mods use Rust and the Horizon Mod SDK, packaged as `.hmod`. This project is pinned to the Horizon build and SDK recorded in `horizon-mod.toml`.

## Planned features

- User-controlled free camera and movement speed.
- Record camera/player samples from supported client hooks.
- Save and load recordings through the versioned local format (prototype hotkeys implemented).
- In-game playback controls: play, pause, seek, speed and reset.
- Cinematic camera path editing and easing.
- Optional video export, if the Horizon API provides a supported route.

## Build and validation

The GitHub Actions workflow runs the pinned SDK check, Rust formatting, Clippy, unit tests, and native package build/check. A green workflow will be evidence of a successful CI build; it does not replace testing the mod inside the user's Horizon Launcher instance.

No playable release is claimed until the build succeeds and in-game behavior is tested.


## Keyboard prototype

The client registers configurable Horizon key mappings: V toggles the
rendered free camera, R toggles recording, P starts replay playback, K saves
the current recording as `latest.nrep`, and L loads that file from the mod's
data folder. The free camera initializes from the latest live camera pose rather
than world origin. Movement uses elapsed game-clock milliseconds, and replay
advances once per game tick rather than once per render frame, avoiding FPS-
dependent playback speed. WASD and jump/sneak drive movement. Save/load currently use one fixed filename and provide no on-screen error/status UI. SDK CI and in-game testing are still required before calling this a playable release.
