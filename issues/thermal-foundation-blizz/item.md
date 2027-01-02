---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:mobs-bodies
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-mob-2', '@thermal-foundation-signalum', '@thermal-foundation-contract-55', '@thermal-foundation-contract-56']
---

# thermal_foundation: Blizz, Blitz and Basalz bodies, spawning and drops

Three mob bodies: movement, attack hook from mobs-rules, spawning in the biome rules and the death drops with looting. Registration goes through the shared hooks entry point. Done: make contract-check clean for blizz, blitz and basalz; their level 1, 3 and 5 scenarios pass, with a spawn and kill scenario seen in game.

Size: ~180k tokens.
Covers: blizz, blitz, basalz
Read first: spec Mob stats, Movement (`func_70636_d`, same routine in all three, differing only in particles), Spawning (`initialize`), Drops (`func_70628_a`, on death when killed by a player or recently hit; looting level `var2`)
Java: func_70636_d, func_70628_a
Files: mods/thermal_foundation/hooks/src/mobs/mod.rs, mods/thermal_foundation/hooks/src/lib.rs, planning/mods/thermal_foundation.contract/blizz.json
