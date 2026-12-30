---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: find out why a piglin angered 30 blocks away does not reach the miner

Role hook-engineer, after the rerun. In the first live run it was alive but over 12 blocks away after 401 ticks. The corrected scenario prints its angry_at and Pos in the trace. If it is angry but did not move, look at hazards.rs `anger` (mob.set_target) and Horizon's target handling; no fix is known yet.

## Resolution

### 2026-12-28T01:21:41Z · @conductor

In the rerun it was angry at the miner and walked from 30 blocks away to 2 (trace_rtA). The port is right; the scenario checks the walk again.
