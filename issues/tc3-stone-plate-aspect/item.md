---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: thaumrust_3: the stone pressure plate lacks its 1 Mechanism

# thaumrust_3: thaumrust_3: the stone pressure plate lacks its 1 Mechanism

Config.java:2001 (Config#initTags): `registerComplexObjectTag(amq.aN.cm, 0, MECHANISM 1)`; amq.aN is the stone pressure plate (amq.aP, the wooden one, is there already). mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json has no entry for minecraft:stone_pressure_plate, so in the game it melts into rock only.

Do: add it like the oak one, and compare every other registerComplexObjectTag line of Config#initTags (1974-2085; java-show in pieces) with the file, so that none is missing. If other 1.4.7 blocks have become several (plates of other stones or woods), do as the file already does for wood.

owns: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/

Acceptance: the aspects scenarios `items made by a recipe also have what the table adds: blocks and devices` and `aspects: entries added to a recipe's aspects: stone_pressure_plate, ...` pass (make e2e-mod MOD=thaumrust_3 ONLY=aspects is long: a content test of the table is enough, the conductor replays them); make check-mods MOD=thaumrust_3.

## Comments

### 2026-12-29T02:23:05Z · @content-author

[content-author] done: minecraft:stone_pressure_plate now adds 1 Mechanism to its recipe's aspects; no other registerComplexObjectTag line of Config 1974-2085 is missing.
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json
STATUS: done. COUNTS: 1 aspect entry (0 blocks, items, recipes, loot tables, lang keys). CHECK: make check-mods MOD=thaumrust_3 pass; contract-check OWNER=content-author pass; content-gen wrote 0 files; cargo test --lib aspects:: 81 passed (they load the file, none asserts the plate's value). The e2e aspects scenarios were NOT run: the conductor replays them. MISSING: none. Compared by reading: lines 1974-2022 with vanilla_complex.json, 2078-2080 with own.json. The file names only the oak form of wooden blocks (door, plate, button, gate, trapdoor, boat), so by that convention no other stone's or wood's plate was added. content-gen still lists tin_nugget, silver_nugget and lead_nugget item data as to write; outside this ticket, and contract-check does not report them.

## Resolution

### 2026-12-29T02:23:05Z · @conductor

minecraft:stone_pressure_plate now adds 1 Mechanism to its recipe's aspects; no other registerComplexObjectTag line of Config 1974-2085 is missing.
