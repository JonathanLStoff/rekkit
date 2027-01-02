---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: check_light on the server does not reach the players

In version 050b304 broadcast_light_changes sends light only to players at the border of what they see, and level_check_light refuses a client. A dynamic_light block whose answer changes without a block change stays dark for the player until the chunk is loaded again (seen in run xpG). The tank avoids it with a block state; other mods' dynamic_light blocks may have the same fault, which I did not check.
