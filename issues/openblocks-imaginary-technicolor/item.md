---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-loot
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@openblocks-pencil-crayon-3', '@openblocks-imaginary-pencil', '@openblocks-config-table', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: technicolor glasses in chests

loot.rs: loot_table_load adds technicolor glasses (min 1, max 2, weight 1) to chests/simple_dungeon and chests/abandoned_mineshaft, only when loot/technicolorGlasses is on (true, from base's settings). No loot for serious glasses. Done: in the game the entries appear in both chests when the setting is on and not when it is off (level 4).

Size: ~30k tokens.
Covers: imaginary_loot
Read first: spec imaginary_loot, technicolor_glasses
Files: mods/openblocks/hooks/src/imaginary/loot.rs

## Comments

### 2026-12-30T12:07:44Z · @domain-builder

[domain-builder] done: Technicolor glasses are found in dungeon and mineshaft chests, and not when the setting is off.
Files: mods/openblocks/hooks/src/imaginary/loot.rs, mods/openblocks/src/imaginary/glasses.rs, mods/openblocks/hooks/src/lib.rs
TEST, own steps, img17: 200 rolls of each chest with loot.technicolorGlasses on gave at least one pair in both; after turning it off and /reload, 200 rolls of each gave none. The odds themselves were not measured. The entry is weight 2, count 1 (Config.java 684), not the ticket's count 1 to 2 and weight 1. A change of the setting counts from the next /reload. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:44Z · @conductor

Technicolor glasses are found in dungeon and mineshaft chests, and not when the setting is off.
