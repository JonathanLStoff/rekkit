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

# thaumrust_3: a summoned fire bat's attack must count as a player's hit

EntityFireBat.java:235-237 sets recentlyHit to 60 on the target at each attack of a summoned bat; firebat.rs:578-633 does not, so mobs killed by them alone give no experience or player-only drops. guard.rs:274 count_as_a_players does the same for the Visor. Needs a scenario: a mob killed only by summoned bats leaves experience.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.
