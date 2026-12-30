# Nova Replay

A replay and cinematic-camera mod project for Horizon (Minecraft Java Edition rewritten in Rust).

## Project status

Early research and design stage. The target is Horizon's native mod system, not Fabric or NeoForge.

## Compatibility

Horizon does not load Fabric/NeoForge Java `.jar` mods directly. Horizon mods use the `.hmod` package format and the Horizon mod API. Compatibility must be checked against the exact Horizon game and mod API version before a release is built.

## Planned features

- Record local gameplay events and player movement where the public mod API permits.
- Replay recorded sessions.
- Free-camera and cinematic camera paths, if supported by the available camera/render hooks.
- Export or share recordings, subject to the API's storage and capability limits.

## Next steps

1. Inspect the current Horizon mod API and official example mods.
2. Confirm which recording, entity, camera, rendering, and storage hooks are available.
3. Build a minimal compatible prototype before implementing the full replay system.

No playable `.hmod` release is available yet.