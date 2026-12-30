# Nova Replay roadmap

## Milestone 0 — project scaffold
- [x] Create a Horizon-native Rust mod project.
- [x] Pin the project to the official Horizon SDK build used by the starter template.
- [x] Register the client camera-pose hook.
- [ ] Build and validate the first `.hmod` against the pinned SDK.

## Milestone 1 — camera prototype
- [ ] Confirm input/key-binding APIs in the pinned SDK.
- [ ] Add a toggle for cinematic camera mode.
- [ ] Add a basic camera path with smooth interpolation.
- [ ] Test first-person and third-person camera behavior.

## Milestone 2 — recording
- [ ] Identify supported client tick/entity observation hooks.
- [ ] Record timestamped player position and rotation samples.
- [ ] Add bounded recording duration and memory limits.
- [ ] Add a local recording format and versioning.

## Milestone 3 — playback
- [ ] Replay recorded camera paths without changing server state.
- [ ] Add pause, seek, speed and reset controls.
- [ ] Test single-player and multiplayer spectator-safe behavior.

## Current limitations

This repository is a starter scaffold, not a playable Replay Mod replacement.
The first commit does not yet record gameplay, export video, or provide a free
camera UI. Those features depend on API support and successful builds/tests.
