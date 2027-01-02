---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-age-spawn-saved
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-dimension', '@mystcraft-contracts-age-2', '@mystcraft-contracts-b-14', '@mystcraft-contract-age', '@mystcraft-contract-b-10']
---

# mystcraft: Age spawn point and saved data

Build the spawn search (biome near origin, random fallback with 1000 tries, platform under spawn) and the save and load of the age fields, with resend every 20 ticks. Done: levels 4 and 5 pass for both features.

Size: ~120k tokens.
Covers: age_spawn_point, age_saved_data
Read first: spec Ages
Java: WorldProviderMyst#verifySpawn, AgeData#a, AgeData#b, AgeData#markNeedsResend
Files: mods/mystcraft/src/world/spawn.rs, mods/mystcraft/src/world/age_save.rs
