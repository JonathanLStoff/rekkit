---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-environment
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-modifiers-2', '@mystcraft-contracts-environment', '@mystcraft-contracts-environment-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2', '@mystcraft-contracts-instability', '@mystcraft-contracts-b-8']
---

# mystcraft: Environment symbols: accelerated, explosions, lightning, meteors, scorched

Register the five environment symbols with their rarity, poem words and instability cost: accelerated +250, explosions -25, lightning -25, meteors -125, scorched -75 (the negative costs for the first 3 of a kind, then 0). The cost constants come from the instability tuning values in the spec. Done: level 3 scenarios pass for each id; instability scenarios pass at counts 1, 3 and 4. Effect internals are outside this spec and are a follow-up.

Size: ~120k tokens.
Covers: age_symbols, env_accel, env_explosions, env_lightning, env_meteor, env_scorch
Read first: spec 2. Systems
Java: symbol_EnvAccelerated#instabilityModifier, symbol_EnvExplosions#instabilityModifier, symbol_EnvLightning#registerLogic, symbol_EnvLightning#instabilityModifier, symbol_EnvMeteor#instabilityModifier, symbol_EnvScorched#instabilityModifier, InstabilityData
Files: mods/mystcraft/src/symbols/environment.rs
