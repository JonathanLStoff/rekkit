---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: nether-ores-3-2
---

# horizon: block_drops and exp_drop cannot draw from the level's random

The block_drops doc says the hook gets the level's random, but both hooks get &dyn LevelHost, which has no random (that is LevelRandomHost). rusty_nether_ores draws from its own stream, so its draws do not follow the level's order.
