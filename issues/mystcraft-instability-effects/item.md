---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-decay-effects
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-decay-2', '@mystcraft-contracts-b-10']
---

# mystcraft: Instability effects: decay providers

Register the black, blue, purple, red and white decay effects with their trigger, cost and level rules from the effect table. Done: levels 3 and 4 pass; rates match the effect part.

Size: ~120k tokens.
Covers: instability_decay_effects
Read first: spec Instability
Java: ProviderDecayBlack#addEffects, ProviderDecayWhite#addEffects, ProviderDecayBlue#addEffects, ProviderDecayRed#addEffects, ProviderDecayPurple#addEffects, DecayHandler
Files: mods/mystcraft/src/instability/decay.rs
