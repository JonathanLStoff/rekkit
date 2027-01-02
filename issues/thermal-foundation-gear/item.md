---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:items-gears
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-85', '@thermal-foundation-contract-86', '@thermal-foundation-contract-87', '@thermal-foundation-contract-88', '@thermal-foundation-contract-89', '@thermal-foundation-contract-90']
---

# thermal_foundation: Gear items: fifteen gears

Item content, tags and shaped recipes for the fifteen gears, including the vanilla iron and gold gears. Done: make contract-check clean for these ids; their level 1, 3 and 5 scenarios pass.

Size: ~90k tokens.
Covers: iron_gear, gold_gear, copper_gear, tin_gear, silver_gear, lead_gear, nickel_gear, platinum_gear, mithril_gear, electrum_gear, invar_gear, bronze_gear, signalum_gear, lumium_gear, enderium_gear
Read first: spec Counts, ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`), Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)
Java: TFItems.preInit
Files: mods/thermal_foundation/content/assets/thermal_foundation/items/iron_gear.json, planning/mods/thermal_foundation.contract/iron_gear.json
