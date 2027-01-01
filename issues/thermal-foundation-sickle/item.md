---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:equipment-sickle
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-tool-2', '@thermal-foundation-metal', '@thermal-foundation-contract-33', '@thermal-foundation-contract-34', '@thermal-foundation-contract-35', '@thermal-foundation-contract-36']
---

# thermal_foundation: Sickle: area breaking for the nine metal sickles

Sickle use on blocks breaks the area the domain formula gives, for the nine metal sickles; the vanilla-set sickles use the same routine with their tiers. Done: make contract-check clean for the nine metal sickle ids; their level 1, 3 and 5 scenarios pass, with a break-area scenario seen in game.

Size: ~140k tokens.
Covers: copper_sickle, tin_sickle, silver_sickle, lead_sickle, nickel_sickle, electrum_sickle, invar_sickle, bronze_sickle, platinum_sickle
Read first: spec Sickle (`ItemSickleAdv`, per metal and per vanilla set), Tools, bows, rods, shears, armour: behaviour and recipe shapes
Java: ItemSickleAdv
Files: mods/thermal_foundation/hooks/src/tools/sickle.rs, planning/mods/thermal_foundation.contract/copper_sickle.json
