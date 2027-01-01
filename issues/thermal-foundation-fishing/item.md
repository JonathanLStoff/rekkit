---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:equipment-rod-shears
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-tool-2', '@thermal-foundation-metal', '@thermal-foundation-contract-41', '@thermal-foundation-contract-42', '@thermal-foundation-contract-43', '@thermal-foundation-contract-44', '@thermal-foundation-contract-45', '@thermal-foundation-contract-46']
---

# thermal_foundation: Fishing rods and shears: the nine metal rods and shears

Fishing rod cast and reel behaviour and shears block-cutting for the nine metal sets (18 ids); the vanilla-set rods and shears run the same routines. Done: make contract-check clean for these 18 ids; their level 1, 3 and 5 scenarios pass, with a cast and shear scenario seen in game.

Size: ~150k tokens.
Covers: copper_fishing_rod, tin_fishing_rod, silver_fishing_rod, lead_fishing_rod, nickel_fishing_rod, electrum_fishing_rod, invar_fishing_rod, bronze_fishing_rod, platinum_fishing_rod, copper_shears, tin_shears, silver_shears, lead_shears, nickel_shears, electrum_shears, invar_shears, bronze_shears, platinum_shears
Read first: spec Fishing rod (`ItemFishingRodAdv`), Shears (`ItemShearsAdv`), Repair
Java: ItemFishingRodAdv, ItemShearsAdv
Files: mods/thermal_foundation/hooks/src/tools/rod.rs, planning/mods/thermal_foundation.contract/copper_fishing_rod.json
