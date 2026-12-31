---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-chunks-sky
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-dimension', '@mystcraft-contracts-chunks', '@mystcraft-contracts-b-15']
---

# mystcraft: Age chunks, sky, light and weather

Build the per-chunk terrain and populate steps seeded from the age seed, the sky, fog and cloud colour rules with rain and storm tints, and the freeze and snow rule. Done: levels 3 and 4 pass for both features.

Size: ~200k tokens.
Covers: age_chunk_generation, age_sky_light_weather
Read first: spec Chunk generation, Sky, light and weather
Java: ChunkProviderMyst#d, ChunkProviderMyst#a, WorldProviderMyst#drawClouds, WorldProviderMyst#getSkyColor, WorldProviderMyst#canBlockFreeze, SkyRendererMyst
Files: mods/mystcraft/src/world/chunks.rs, mods/mystcraft/src/world/sky.rs
