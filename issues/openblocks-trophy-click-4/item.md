---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-behaviours-world-placement
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-25']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy click behaviours: world placement (squid, mooshroom, snowman)

Write the three placement behaviours in src/decor/trophy_behaviour_world_placement.rs and hooks/src/decor/trophy_behaviour_world_placement.rs, each bounded: squid places water in the player's head cell (floor of y + 1) when that cell is air, plays random.fizz instead in the Nether, cooldown 10; mooshroom places a brown mushroom in each of the 9 cells of the 3 x 3 square at the block's level where the cell is air and the mushroom can stay, cooldown 100; snowman places snow layers with a random metadata 0..3 in each of the 9 cells of the 3 x 3 square where the cell is air and the snow can stay, cooldown 10. The loops are the 9 cells only. Done: the three scenarios at L4 pass, no loop runs longer than 9 cells, and make contract-check is clean for the three trophies.

Size: ~80k tokens.
Covers: Squid, MushroomCow, SnowMan, trophy_behaviours
Read first: spec trophy
Java: ITrophyBehavior, TrophyHandler.Trophy
Files: mods/openblocks/src/decor/trophy_behaviour_world_placement.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_world_placement.rs

## Comments

### 2026-12-30T10:22:35Z · @domain-builder

[domain-builder] done: The squid pours water into the player's upper cell; the mooshroom and the snow golem cover the 8 cells around.
Files: mods/openblocks/hooks/src/decor/trophy_behaviour_world_placement.rs, mods/openblocks/src/decor/trophy_behaviour_world_placement.rs
Corrected steps pass (trophy-fix3). Mushrooms on stone under the open sky: none, on mycelium: 8 (both seen in trophy-fix1; that scenario's last step failed because the 100 ticks had run out, and the later one sets the cooldown by hand). The mushroom's light rule was added for this: today's game lets them stand in light, the original's canPlaceBlockAt does not. Not proved: water in the Nether (fizz instead).

## Resolution

### 2026-12-30T10:22:36Z · @conductor

The squid pours water into the player's upper cell; the mooshroom and the snow golem cover the 8 cells around.
