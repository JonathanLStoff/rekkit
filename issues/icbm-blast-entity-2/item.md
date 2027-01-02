---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:carriers-blast
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-lit-explosive', '@icbm-contracts-carriers', '@icbm-contracts-carriers-2', '@icbm-blast-core']
---

# rustbm: Blast entity: procedural tick loop over the kind's doBaoZha

Build the blast entity (id 52): the tick order (ban check, mobile move, pre-explosion at tick 1, call counter against proceduralInterval, doBaoZha, post-explosion, gengXin), the NBT fields. The kind's doBaoZha work is the blasts slices. Done: make contract-check clean for blast; its L3 and L5 scenarios pass.

Size: ~100k tokens.
Covers: blast
Read first: spec Carriers: blast entity
Java: EZhaPin#j_, EZhaPin#endExplosion, ZhaPin#createBaoZha
Files: mods/icbm/src/blasts/mod.rs, mods/icbm/hooks/src/glue/blast.rs
