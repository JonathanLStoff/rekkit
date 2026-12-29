---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: nether-ores-3-2
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores lib.rs: forward a server tick to hazards.rs

block_changed has a read-only LevelHost, so hazards must queue the removed hellfish netherrack and free the hellfish later with hellfish::release, which needs a ServerHost. lib.rs forwards no regular ServerHost hook; level_tick_post is a candidate. The hellfish_swarm scenarios (two per block) depend on it.

## Resolution

### 2026-12-28T01:49:39Z · @conductor

lib.rs forwards level_tick_post to hazards.rs, which frees them.
