---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:mobs-bolt
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-blizz']
---

# thermal_foundation: Bolts: projectile flight and potion effects on hit

Bolt projectile flight, hit damage and the potion effect each mob's bolt applies on hit. Done: make contract-check clean once the mob tickets close; the bolt scenarios at levels 1, 3 and 5 pass, with a hit effect seen in game.

Size: ~120k tokens.
Read first: spec Bolts (EntityThrowable projectiles), Potion effects on bolt hit
Files: mods/thermal_foundation/hooks/src/mobs/bolt.rs
