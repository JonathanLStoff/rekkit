---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-4
labels:
- key:ritual_core-content
- mod:blood_magic
- role:content-author
- step:4
- ticket
blocked_by: ['@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-ritual-4']
---

# blood_magic: Content of the ritual_core ids: recipes, lang, creative tab

Crafting recipes for the ritual_core ids (exact item stacks, minecraft or c: tags as the spec's crafting section) and their lang names. Lang and creative tab files are shared: ordered by the chain. Done: make contract-check clean for these ids.

Size: ~120k tokens.
Covers: ritual_stone, master_ritual_stone, imperfect_ritual_stone, weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal, elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn, ritual_diviner, ritual_dismantler
Read first: spec Blood Magic 1.3.3-17 (1.7.10): crafting recipes, smelting, fuel, loot, bindings, compression
Java: ModItems#init
Files: mods/blood_magic/content/data/blood_magic/recipes/ritual_core.json, mods/blood_magic/content/assets/blood_magic/lang/en_us.json
