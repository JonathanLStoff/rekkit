---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:items-nuggets
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@thermal-foundation-contract-81', '@thermal-foundation-contract-82', '@thermal-foundation-contract-83', '@thermal-foundation-contract-84']
---

# thermal_foundation: Nugget items: twelve metal nuggets

Item content, tags and shapeless recipes for the twelve nuggets. Done: make contract-check clean for these ids; their level 1, 3 and 5 scenarios pass.

Size: ~80k tokens.
Covers: tin_nugget, silver_nugget, lead_nugget, nickel_nugget, platinum_nugget, mithril_nugget, electrum_nugget, invar_nugget, bronze_nugget, signalum_nugget, lumium_nugget, enderium_nugget
Read first: spec Counts, ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`), Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)
Java: TFItems.preInit
Files: mods/thermal_foundation/content/assets/thermal_foundation/items/tin_nugget.json, planning/mods/thermal_foundation.contract/tin_nugget.json

## Comments

### 2026-12-31T21:11:29Z · @content-author

[content-author] partial: Nugget item, model, lang, tags and both-way recipes already present (content-gen kept all 24 files). Added level-1 ore dictionary scenarios for the 12 nuggets. contract-check nugget problems 37 -> 25; total thermal_foundation 1117 -> 1105. fleet-tickets CHECK passes.
Files: planning/mods/thermal_foundation.contract/tin_nugget.json, planning/mods/thermal_foundation.contract/silver_nugget.json, planning/mods/thermal_foundation.contract/lead_nugget.json, planning/mods/thermal_foundation.contract/nickel_nugget.json, planning/mods/thermal_foundation.contract/platinum_nugget.json, planning/mods/thermal_foundation.contract/mithril_nugget.json, planning/mods/thermal_foundation.contract/electrum_nugget.json, planning/mods/thermal_foundation.contract/invar_nugget.json, planning/mods/thermal_foundation.contract/bronze_nugget.json, planning/mods/thermal_foundation.contract/signalum_nugget.json, planning/mods/thermal_foundation.contract/lumium_nugget.json, planning/mods/thermal_foundation.contract/enderium_nugget.json, target/fleet/scratch/tf_materials_gen.py
Left standing: rarity attributes (12, no step reads the name colour). Icons: 12 textures thermalfoundation/textures/items/material/Nugget*.png missing from asset-map.json, asset role to supply. Recipe copper_ingot_to_nuggets names thermal_foundation:copper_nugget which is not an item (outside the 12).

### 2026-12-31T23:15:22Z · @content-author

[content-author] partial: Only the brief was read. No nugget file was changed and no scenario was played.
Token budget reached on other swarm work. Left: play the level 1, 3 and 5 scenarios of the twelve nuggets, then close.

### 2026-12-31T23:15:22Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
