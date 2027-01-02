---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:mobs-loot-sounds
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-blizz']
---

# thermal_foundation: Mob loot, eggs, sounds and lang

Loot tables, spawn eggs, sound event names and the mob lang keys for the three mobs. Lang edits are shared, so they follow the lexicon lang ticket. Done: make contract-check clean for the mob loot and egg ids; their level 1, 3 and 5 scenarios pass.

Size: ~90k tokens.
Read first: spec Sounds, Drops (`func_70628_a`, on death when killed by a player or recently hit; looting level `var2`), Open (NOT READ)
Files: mods/thermal_foundation/content/data/thermal_foundation/loot_table/entities/blizz.json, planning/mods/thermal_foundation.contract/blizz.json
