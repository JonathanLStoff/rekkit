---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:equipment-bow
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-tool-2', '@thermal-foundation-metal', '@thermal-foundation-contract-37', '@thermal-foundation-contract-38', '@thermal-foundation-contract-39', '@thermal-foundation-contract-40']
---

# thermal_foundation: Bow: draw and arrow damage for the nine metal bows

Draw speed and arrow velocity and damage for the nine metal bows, and the vanilla-set bows on the same routine. Done: make contract-check clean for the nine metal bow ids; their level 1, 3 and 5 scenarios pass, with a shot scenario seen in game.

Size: ~130k tokens.
Covers: copper_bow, tin_bow, silver_bow, lead_bow, nickel_bow, electrum_bow, invar_bow, bronze_bow, platinum_bow
Read first: spec Bow (`ItemBowAdv`, per metal and vanilla set), Tools, bows, rods, shears, armour: behaviour and recipe shapes
Java: ItemBowAdv
Files: mods/thermal_foundation/hooks/src/tools/bow.rs, planning/mods/thermal_foundation.contract/copper_bow.json
