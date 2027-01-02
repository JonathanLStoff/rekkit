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
- needs-split
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-decay-2', '@mystcraft-contracts-b-10']
---

# mystcraft: Instability effects: decay providers

Register the black, blue, purple, red and white decay effects with their trigger, cost and level rules from the effect table. Done: levels 3 and 4 pass; rates match the effect part.

Size: ~120k tokens.
Covers: instability_decay_effects
Read first: spec Instability
Java: ProviderDecayBlack#addEffects, ProviderDecayWhite#addEffects, ProviderDecayBlue#addEffects, ProviderDecayRed#addEffects, ProviderDecayPurple#addEffects, DecayHandler
Files: mods/mystcraft/src/instability/decay.rs

## Comments

### 2026-12-31T21:07:09Z · @domain-builder

[domain-builder] partial: Decay providers match the excerpt and providers.rs table (blue 3/25, purple 4/25/54, red 1/25, white 6/20). No edits. Mismatch left open: Java EffectExtraTicks(block, 6) for white, but decay::extra_ticks uses EXTRA_TICKS_PER_SECTION=3 from tuning.rs, which the orchestrator marked right. Decay green provider class not found in the brief.
Files: mods/mystcraft/src/instability/decay.rs, mods/mystcraft/src/instability/providers.rs, mods/mystcraft/src/instability/mod.rs
Excerpt wins per brief: EffectExtraTicks count is 6 at ProviderDecayWhite.java:22. Clippy core clean; hooks clippy fails at linkbook_entity.rs:254 (not owned).

### 2026-12-31T21:07:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
