---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:items-dusts
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-69', '@thermal-foundation-contract-70', '@thermal-foundation-contract-71', '@thermal-foundation-contract-72', '@thermal-foundation-contract-73', '@thermal-foundation-contract-74', '@thermal-foundation-contract-75', '@thermal-foundation-contract-76']
---

# thermal_foundation: Dust items: non-fuel dusts and cinnabar

Item content, tags and recipes for the nineteen non-fuel dust ids and cinnabar crystal, with stack size and tab from the material table. Done: make contract-check clean for these ids; their level 1, 3 and 5 scenarios pass.

Size: ~90k tokens.
Covers: obsidian_dust, sulfur_dust, niter_dust, cinnabar_crystal, iron_dust, gold_dust, copper_dust, tin_dust, silver_dust, lead_dust, nickel_dust, platinum_dust, mithril_dust, electrum_dust, invar_dust, bronze_dust, signalum_dust, lumium_dust, enderium_dust
Read first: spec Counts, ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`), Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)
Java: TFItems.preInit
Files: mods/thermal_foundation/content/assets/thermal_foundation/items/obsidian_dust.json, planning/mods/thermal_foundation.contract/obsidian_dust.json
