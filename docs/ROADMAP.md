# Nova Replay roadmap

## Milestone 0 — project scaffold
- [x] Create a Horizon-native Rust mod project.
- [x] Pin the project to the official Horizon SDK build used by the starter template.
- [x] Register the client camera-pose hook.
- [ ] Build and validate the first `.hmod` against the pinned SDK.

## Milestone 1 — camera prototype
- [x] Add a first visual camera-pose experiment (slow yaw orbit).
- [ ] Confirm input/key-binding APIs in the pinned SDK.
- [ ] Add a user-controlled cinematic camera toggle.
- [ ] Add camera path recording and smooth interpolation.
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

The current source is an early camera experiment, not a playable Replay Mod
replacement. It applies a slowly changing yaw offset in the render camera hook.
It has not yet been built or tested in Horizon Launcher. It does not yet
record gameplay, provide a free-camera toggle, play back recordings, or export
video. Those features depend on further API verification and successful tests.
