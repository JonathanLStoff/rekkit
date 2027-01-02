---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: rod_of_the_nine_hells seems to summon no fire bats

ItemHellrod:26-72 summons a bat at the pointed entity, but no code in hooks/src names rod_of_the_nine_hells and firebat::spawn_firebat is only called by flux_events.rs, with summoned = false. So bats are summoned only by command today. When the rod is made, pass its user to the bat so that the kills count as his instead of the nearest player's.

## Resolution

### 2026-12-29T07:59:17Z · @conductor

The rod is deferred by the person's decision; noted for when it is made.
