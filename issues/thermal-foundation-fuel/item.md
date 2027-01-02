---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:items-fuel
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-dust', '@thermal-foundation-contract-91', '@thermal-foundation-contract-93', '@thermal-foundation-contract-92', '@thermal-foundation-contract-94', '@thermal-foundation-contract-95', '@thermal-foundation-contract-96']
---

# thermal_foundation: Fuel and item effects: furnace fuel values and effect dusts and rods

Furnace burn times for the fuel items and the effect behaviour of the theotic dusts, mana dust and the mob rods and dusts, as the outline sets. Done: make contract-check clean for these thirteen ids; their level 1, 3 and 5 scenarios pass, with a furnace burn scenario read in game.

Size: ~120k tokens.
Covers: coal_dust, charcoal_dust, pyrotheum_dust, cryotheum_dust, aerotheum_dust, petrotheum_dust, mana_dust, blizz_rod, blizz_dust, blitz_rod, blitz_dust, basalz_rod, basalz_dust
Read first: spec Fuel, ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`)
Java: TFItems.preInit
Files: mods/thermal_foundation/hooks/src/materials.rs, planning/mods/thermal_foundation.contract/coal_dust.json, planning/mods/thermal_foundation.contract/blizz_rod.json
