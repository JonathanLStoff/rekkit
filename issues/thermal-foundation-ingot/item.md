---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:items-ingots
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-77', '@thermal-foundation-contract-78', '@thermal-foundation-contract-79', '@thermal-foundation-contract-80']
---

# thermal_foundation: Ingot items: twelve metal ingots

Item content, tags and smelting recipes for the twelve ingots. Done: make contract-check clean for these ids; their level 1, 3 and 5 scenarios pass.

Size: ~80k tokens.
Covers: tin_ingot, silver_ingot, lead_ingot, nickel_ingot, platinum_ingot, mithril_ingot, electrum_ingot, invar_ingot, bronze_ingot, signalum_ingot, lumium_ingot, enderium_ingot
Read first: spec Counts, ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`), Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)
Java: TFItems.preInit
Files: mods/thermal_foundation/content/assets/thermal_foundation/items/tin_ingot.json, planning/mods/thermal_foundation.contract/tin_ingot.json
