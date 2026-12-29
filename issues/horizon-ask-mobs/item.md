---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards
---

# horizon: ask a mob's spawn rules for soul_shards

Needed for: soul cage spawning, spec 2.6. Missing: a host call that runs SpawnPlacements.checkSpawnRules, Mob.checkSpawnRules and Mob.checkSpawnObstruction for a kind at a position without spawning it. Proposed: fn level_can_spawn_mob(level, kind, reason, pos) -> Option<bool>. Workaround: our own table of the 1.4.7 rules (ticket block_entities-cage-rules); not blocking.
