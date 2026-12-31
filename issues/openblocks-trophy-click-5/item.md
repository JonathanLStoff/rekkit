---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-behaviours-enderman
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-25']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy click behaviour: enderman ender pearl

Write the enderman behaviour in src/decor/trophy_behaviour_enderman.rs and hooks/src/decor/trophy_behaviour_enderman.rs: an ender pearl owned by the clicking player, spawned with summon at the block centre with Owner and a random x and z motion (gaussian) and an upward motion of 1.0; the cooldown returned is 10. Done: the scenario at L4 passes (the pearl is spawned at the block centre with the player as owner), and make contract-check is clean for enderman.

Size: ~50k tokens.
Covers: Enderman, trophy_behaviours
Read first: spec trophy
Java: ITrophyBehavior, TrophyHandler.Trophy
Files: mods/openblocks/src/decor/trophy_behaviour_enderman.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_enderman.rs

## Comments

### 2026-12-30T10:22:38Z · @domain-builder

[domain-builder] done: The enderman throws a pearl of the player's, which takes the player to where it lands.
Files: mods/openblocks/hooks/src/decor/trophy_behaviour_enderman.rs, mods/openblocks/src/decor/trophy_behaviour_enderman.rs
Proved in trophy-own6: the pearl flies with the player as its owner and the player stands elsewhere after it lands. It starts 0.9 above the block's floor, not 0.5: at 0.5 it was gone at once here, inside the trophy's 0.8 high collision box.

## Resolution

### 2026-12-30T10:22:39Z · @conductor

The enderman throws a pearl of the player's, which takes the player to where it lands.
