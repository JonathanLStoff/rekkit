---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: finalize_spawn cannot keep a zombie's gear and door breaking without the leader, reinforcement and follow range rolls

FinalizeSpawnEvent only allows all of Zombie.finalizeSpawn or none of it. thaumrust_3 undoes Zombie.handleAttributes and random_spawn_bonus in entity_join_level instead (zombies.rs make_plain). A switch on the event or in the entity type file would remove that workaround, and the forced door breaking of a leader and the left-handed roll, which it leaves.
