---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:mobs-rules
- mod:thermal_foundation
- role:domain-builder
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Mob attack and spawn rules

Pure attack pattern, targeting and spawn-rule tables in src/mobs.rs for Blizz, Blitz and Basalz, with no hook calls. Done: make contract-check clean once the mob tickets close; the rule level 1 scenarios pass.

Size: ~120k tokens.
Read first: spec Mob stats, Attack pattern (`func_70785_a`, identical in all three; read in Blitz and Basalz, Blizz by earlier pass), Targeting (`func_70782_k`), Spawning (`initialize`)
Java: func_70785_a, func_70782_k, initialize
Files: mods/thermal_foundation/src/mobs.rs

## Comments

### 2026-12-31T20:55:00Z · @domain-builder

[domain-builder] done: Mob stats, attack state machine, targeting table and spawn light rule checked against spec; no change needed.
Files: mods/thermal_foundation/src/mobs.rs
Hooks must call step, SpawnRule::light_passes, clamp_group, clamp_light_level, BoltSpec::damage. Target choice (blaze preference for Blizz, nearest villager otherwise) and bolt spawn height are not in the table. Blitz PLAINS and Basalz MOUNTAIN biomes stay NOT READ.

## Resolution

### 2026-12-31T20:55:00Z · @conductor

Mob stats, attack state machine, targeting table and spawn light rule checked against spec; no change needed.
