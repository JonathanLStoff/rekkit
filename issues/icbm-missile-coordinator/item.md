---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-missile-coordinator
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-radar', '@icbm-contracts-radar-2', '@icbm-laser-designator', '@icbm-launcher-registry', '@icbm-launcher-screens']
---

# rustbm: Missile coordinator: facing and model

Build the missile coordinator block: six facings stored as a byte (default NORTH), saved in NBT, on/off model textures. No tick and no GUI, as in the Java. Done: contract-check clean for missile_coordinator; its level 1, 5 and 6 scenarios pass.

Size: ~80k tokens.
Covers: missile_coordinator
Read first: spec radar_emp: missile coordinator
Java: TYinDaoQi#a, TYinDaoQi#b, TYinDaoQi#setDirection, RYinDaoQi#renderModelAt
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs
