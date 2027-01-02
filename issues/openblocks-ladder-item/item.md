---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks ladder: its item is 3 pixels thick and centred in 1.7.10

From memory of vanilla's BlockTrapDoor item bounds, not read; ours shows the 2 pixel plate at the bottom.

## Resolution

### 2026-12-30T05:20:22Z · @conductor

The item has its own model, a plate from 6.5 to 9.5 pixels, as the original's; seen in the hotbar by the agent.
