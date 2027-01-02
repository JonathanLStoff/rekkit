---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: elevator_rotating placed exactly between two sides faces the wrong way

src/transport/elevator_rotating.rs placed_facing rounds a tie away from zero; Java uses floor(x + 0.5), so yaw -45 should give north and gives west. hooks/src/redstone/mod.rs towards_player probably has the same; I did not test either in the game. src/xp/xpdrain.rs placed_facing has the right rounding.

## Resolution

### 2026-12-30T09:25:26Z · @conductor

One shared rounding rule in src/base/facing.rs with unit tests at the exact edges; also in the big button's group and the bear trap.
