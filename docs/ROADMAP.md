# Nova Replay roadmap

## Done in the repository
- [x] Create a Horizon-native Rust mod project and pin the SDK build.
- [x] Register the client camera-pose hook.
- [x] Add a first visual camera-pose experiment.
- [x] Add a bounded replay sample buffer (6,000 samples).
- [x] Add finite-value validation and position/rotation interpolation.
- [x] Add unit tests for interpolation, invalid samples, playback bounds and buffer limits.

## Remaining implementation
- [ ] Replace the temporary camera experiment with a real free-camera controller.
- [ ] Add a reliable user toggle and configurable movement speed.
- [ ] Read the actual frame delta / tick timing so movement is independent of FPS.
- [ ] Wire camera samples to live player/camera data and a record/stop control.
- [ ] Add local recording save/load with a versioned, validated file format.
- [ ] Wire playback controls (play, pause, seek, speed, reset) to the camera pose hook.
- [ ] Add camera-path keyframe editing and easing.
- [ ] Add an in-game UI or documented key controls.
- [ ] Build and run tests against the pinned Horizon SDK.
- [ ] Test in Horizon Launcher and package a verified `.hmod`.

## API facts checked
- Horizon's pinned camera-pose hook exposes a mutable camera position, yaw and pitch.
- The client host documentation describes reading vanilla movement mappings such as
  `key.forward`, `key.left`, `key.back`, `key.right`, `key.jump` and `key.sneak`.
- The SDK documentation describes camera placement and perspective helpers.
- These facts are not a substitute for compiling and testing the actual mod.

## Current limitations

The repository contains a camera hook experiment and a unit-testable replay-data
core. It is not yet a complete or playable Replay Mod replacement. The sample
buffer is not yet connected to live gameplay, there is no user-facing toggle or
free-camera movement, and no recording file is saved or loaded. Video export is
also not implemented. A successful SDK build and in-game test have not yet been
performed.
