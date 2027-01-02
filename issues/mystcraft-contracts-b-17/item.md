---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-effects-a-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
closed: 2026-12-31
---

# mystcraft: Contracts B: Potion and block symbols: blindness, confusion, enemy regeneration, crumble, erosion

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: effect_blindness (Blindness symbol: blinds entities in the chunk): L3: chunk ticks blind a random entity in the age's chunks | L4: blindness lasts 200 ticks at level 0, applies to players too; effect_confusion (Confusion symbol: confuses entities in the chunk): L3: chunk ticks confuse a random entity in the age's chunks; effect_enemy_regeneration (Enemy regeneration symbol: regenerates non-player entities): L3: chunk ticks give regeneration to a random non-player entity that passes the open-sky check | L4: players are never affected; effect_crumble (Crumble symbol: ore and stone blocks crumble to plain stone): L3: chunk ticks replace a random mapped block with its mapping, 1 roll in 2 | L4: ore-dictionary ore, gem and dust block items register to stone at load; effect_erosion (Erosion symbol: blocks next to liquid melt into it): L3: chunk ticks, 1 roll in 100, turn a non-solid block next to a fluid into that fluid | L4: air and plants are never changed. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: effect_blindness, effect_confusion, effect_enemy_regeneration, effect_crumble, effect_erosion
Read first: spec Environmental effects
Files: planning/mods/mystcraft.contract_b/effect_blindness.json, planning/mods/mystcraft.contract_b/effect_confusion.json, planning/mods/mystcraft.contract_b/effect_enemy_regeneration.json, planning/mods/mystcraft.contract_b/effect_crumble.json, planning/mods/mystcraft.contract_b/effect_erosion.json

## Resolution

### 2026-12-31T22:32:08Z · @issuectl

Every file the ticket names exists and make contract-check MOD=mystcraft reports none missing. Scenario results in the running game are tracked in tmp/qa/swarm-journal.md, not by this ticket.
