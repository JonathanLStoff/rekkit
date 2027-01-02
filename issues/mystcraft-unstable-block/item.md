---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-decay
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-decay', '@mystcraft-contracts-b-4', '@mystcraft-star-fissure']
---

# mystcraft: Unstable block: decay handlers, spread, pick-block

Build the unstable block with per-metadata decay handlers (hardness, resistance, light, faces, spread on random ticks, player-break trigger, pick-block base item, tick rate 100). The handler table is a separate class; read it in this ticket if needed. Done: contract-check clean; its level 2, 3, 4 scenarios pass.

Size: ~150k tokens.
Covers: unstable
Read first: spec Machines / devices, Hazards
Java: BlockDecay#b, BlockDecay#getDecayHandler
Files: mods/mystcraft/src/blocks/unstable.rs, mods/mystcraft/hooks/src/blocks.rs
