---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-incense
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-self', '@blood-magic-altar-6', '@blood-magic-altar-5', '@blood-magic-acts', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Incense crucible and the five incense items

src/altar/incense.rs and hooks/src/glue/incense.rs: crucible radius 5. Slot 0 takes an incense item; when the timer is empty it takes one and copies colour, duration (1000 ticks), min, max and tick rate. Each tick each player in range below max gains min(tickRate, max - incense) and the timer drops 1 per player. State 2 if any player gained, 1 if all are at max, 0 if none or the timer ends. Tiers: Woodash 0-200 (rate 1.0), Red 200-600 (1.5), Blue 600-1200 (3.0), Green 1200-2000 (4.0), Purple 2000-3000 (5.0); the incense value is a float under BM:CurrentIncense. Item metas 0-4 are wood_ash, byrrus, livens, viridis, purpura in that tier order; confirm each meta in its contract. Decay: read it in the Java (not in the incense classes). Done: contract-check is clean for the six ids and their scenarios at their levels pass.

Size: ~150k tokens.
Covers: incense_crucible, wood_ash, byrrus, livens, viridis, purpura
Read first: spec Incense crucible (TECrucible, PlayerSacrificeHandler), Incense (`common/items/ItemIncense.java`, enum EnumIncense; registry "bloodMagicIncenseItem", field itemIncense; our id "incense"), Gap fill: incense
Files: mods/blood_magic/src/altar/incense.rs, mods/blood_magic/src/altar/mod.rs, mods/blood_magic/hooks/src/glue/incense.rs
