---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: enchantment tags with optional entries

The game logs errors at start ("Couldn't load tag minecraft:non_treasure as it is missing following references: thaumrust_3:potency ..."): a warm-up step of Horizon reads the
tags before the mod's enchantments exist. The enchantments themselves work in the world.
Write our own entries as optional ones, `{ "id": "thaumrust_3:potency", "required": false }`, in
- `mods/thaumrust_3/content/data/minecraft/tags/enchantment/non_treasure.json` (all six)
- `mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/wand.json` (frugal, charging) and any other enchantment tag naming one of ours.
Done: no enchantment tag of the mod names one of our enchantments as a plain string; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T16:22:01Z · @content-author

[content-author] done: All 8 entries naming our enchantments in the mod's enchantment tags are now optional (required: false); check-mods passes. Not confirmed in a running game. contract-check still fails with 37 problems, none about tags.
Files: mods/thaumrust_3/content/data/minecraft/tags/enchantment/non_treasure.json, mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/wand.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 2 tag files. CHECK: make check-mods MOD=thaumrust_3 pass. content-gen: 0 written, 580 kept. contract-check OWNER=content-author: FAIL, 37 problems (30 'draws nothing' on 5 blocks, 4 'vanilla or unknown model', 1 jar_of_essentia icon, 1 multiblock contract, 1 sounds scenario); this ticket touched no model or contract, so they were left alone. exclusive_set/repair.json names only minecraft:unbreaking and was not changed. The game was not started: that the startup errors are gone is still to be seen in a log. MISSING: none.

## Resolution

### 2026-12-28T16:22:01Z · @conductor

All 8 entries naming our enchantments in the mod's enchantment tags are now optional (required: false); check-mods passes. Not confirmed in a running game. contract-check still fails with 37 problems,
