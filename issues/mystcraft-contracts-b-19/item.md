---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-config-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
---

# mystcraft: Contracts B: Config categories and recipe toggles

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: mystcraft_config (Config file with categories texture, entity, debug, symbol, instability): L2: one config file, read once, with the five categories | L3: recipe toggles under general read from it; recipe_toggles (Recipes: ink vial always, seven toggleable crafting recipes): L3: ink vial recipe is always registered | L3: linkbook, notebook, receptacle, lectern, bookstand, desk and binder recipes register only while their toggle is on | L4: a toggle off leaves the block or item without a recipe, but still defined. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: mystcraft_config, recipe_toggles
Read first: spec Config
Files: planning/mods/mystcraft.contract_b/mystcraft_config.json, planning/mods/mystcraft.contract_b/recipe_toggles.json
