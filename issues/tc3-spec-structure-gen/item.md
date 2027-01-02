---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec part structure_gen

## Description

Part mode for target/fleet/parts/thaumrust_3/structure_gen.txt: outline planning/mods/thaumrust_3.parts/structure_gen.md, attributes planning/mods/thaumrust_3.parts/structure_gen.features.json, tickets planning/mods/thaumrust_3.tickets/structure_gen.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:43:17Z · @spec-writer

[spec-writer] done: Wizard tower and villager outlined; 9 tickets, 910k.
Files: planning/mods/thaumrust_3.parts/structure_gen.md, planning/mods/thaumrust_3.parts/structure_gen.features.json, planning/mods/thaumrust_3.tickets/structure_gen.json
SPEC: planning/mods/thaumrust_3.parts/structure_gen.md
TICKETS: 9 tickets, 910k tokens; depends on og-modules-sites (ore_gen).
COUNTS (registered, outlined): village pieces 1/1; villager types 1/1; trade handlers 1/1; trade recipes 10/10 (one listed twice, 9 rows); structures outside villages: in ore_gen; blocks, items, GUIs: none.
HOOKS: register_villager_professions, register_entity_renderers, trade_set/villager_trade data.
NOT CONFIRMED: ComponentWizardTower:8-35 and 101-112 (loot entries, bounding box, villager profession id) and the code that reads entWizardId. My call for those ranges together with the build method was refused as piecing a class together, so I did not read them; tickets name the members they need. Obfuscated block and item names (amq.*, up.bH) were matched from id order and context, not from a mapping file: a contract author should confirm a doubtful one. Check: no line of this part; 153 uncovered blocks and items belong to parts not written yet.
OPEN: 1 (adding a village house without replacing vanilla pools).

## Resolution

### 2026-12-27T22:43:17Z · @conductor

Wizard tower and villager outlined; 9 tickets, 910k.
