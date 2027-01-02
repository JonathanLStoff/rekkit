---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:biome_gen-biome-hooks-api
- mod:mystcraft
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@mystcraft-biome-controllers', '@mystcraft-contracts-biome', '@mystcraft-contracts-b']
---

# mystcraft: Biome controller hook wiring

Register the controllers with the Horizon worldgen hook so the age's biome provider is used. Done: the hooks crate builds and the level 4 controller scenario sees the age's biome list applied.

Size: ~60k tokens.
Covers: biome_controller_sized
Read first: spec World generation & resources
Java: symbol_BiomeControllerLarge#setBiomes
Files: mods/mystcraft/hooks/src/lib.rs
