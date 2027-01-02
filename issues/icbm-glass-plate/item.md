---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-glass-spikes-logic
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2', '@icbm-content-glass']
---

# rustbm: Glass plate, glass button and spikes: rules and glue

Pure Rust in src/contraption.rs: the spike support rule (six faces solid or a piston block id: pistonExtension, pistonBase, pistonStickyBase), spikes with no collision and a half-high outline, the 10-tick plate delay, the everything-sensitive plate, the touch effects per metadata (1 damage; poison 140 ticks; fire 7 s). Glue in hooks/src/glue/contraption.rs: the 26.4.1 hooks for the three blocks, the drop when unsupported, and the touch callback that checks the mod namespace first. Done: contract-check is clean for these five ids; their level 1, 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes
Read first: spec Contraption: Glass pressure plate, Contraption: Glass button, Contraption: Spikes
Java: BBuoLiPan, BEnNiu, BZha#d, BZha#a, IBZha
Files: mods/icbm/src/contraption.rs, mods/icbm/hooks/src/glue/contraption.rs
