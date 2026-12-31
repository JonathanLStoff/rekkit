---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-4
labels:
- key:ritual_core-content
- mod:blood_magic
- role:content-author
- step:4
- ticket
blocked_by: ['@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-ritual-4']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Content of the ritual_core ids: recipes, lang, creative tab

Crafting recipes for the ritual_core ids (exact item stacks, minecraft or c: tags as the spec's crafting section) and their lang names. Lang and creative tab files are shared: ordered by the chain. Done: make contract-check clean for these ids.

Size: ~120k tokens.
Covers: ritual_stone, master_ritual_stone, imperfect_ritual_stone, weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal, elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn, ritual_diviner, ritual_dismantler
Read first: spec Blood Magic 1.3.3-17 (1.7.10): crafting recipes, smelting, fuel, loot, bindings, compression
Java: ModItems#init
Files: mods/blood_magic/content/data/blood_magic/recipes/ritual_core.json, mods/blood_magic/content/assets/blood_magic/lang/en_us.json

## Comments

### 2026-12-30T07:19:33Z · @content-author

[content-author] done: The ritual_core content already existed after the merge. Checked for all 14 ids: lang name, creative tab entry, registry JSON, item model and its texture reference; plus blockstate, block models and loot table for the 3 blocks. The 7 crafting recipes match planning/mods/blood_magic.recipes.json (orb tiers through the mod's orb tags). The 6 inscription tools and the weak crystal are blood altar rows and the awakened crystal an alchemy recipe, all present in mods/blood_magic/src (inputs and outputs read there); the creative crystal has no recipe. One fix: the dusk diviner and ritual dismantler recipes accepted a diviner of any tier; they now accept the plain one only, as in the original.
Files: mods/blood_magic/content/data/blood_magic/recipe/ritual_dismantler.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner_dusk.json
make contract-check and make check-mods pass after the edit. Not run: native build, game. The two recipes use neoforge:difference with a nested neoforge:compound; the engine's ingredient code handles both kinds, but this combination was not tried in game. Decision: a dusk or dawn diviner is refused by both recipes, so a higher tier is not lost by accident. The brief was cut at 12,000 tokens (mostly master_ritual_stone's contract and scenarios).

## Resolution

### 2026-12-30T07:19:33Z · @conductor

The ritual_core content already existed after the merge. Checked for all 14 ids: lang name, creative tab entry, registry JSON, item model and its texture reference; plus blockstate, block models and l
