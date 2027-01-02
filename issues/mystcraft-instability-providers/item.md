---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-instability-providers
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-weather-age', '@mystcraft-contracts-instability', '@mystcraft-contracts-b-8', '@mystcraft-contracts-environment', '@mystcraft-contracts-environment-2']
---

# mystcraft: Instability providers and tuning constants

Register the 19 instability providers with their stabilization, minimum and max level, and the tuning constants (extra score, symbol costs) with their defaults. Keep age instability as the original. Done: make contract-check clean for the instability providers; their level 3 to 5 scenarios pass.

Size: ~140k tokens.
Covers: instability_providers, instability_tuning
Read first: spec 2. Systems
Java: InstabilityData#initialize, InstabilityData#minimum, InstabilityData#stability, InstabilityData#missing, InstabilityData#symbol, ProviderCrumble#addEffects, ProviderDecayBlack#addEffects
Files: mods/mystcraft/src/instability/providers.rs, mods/mystcraft/src/instability/tuning.rs
