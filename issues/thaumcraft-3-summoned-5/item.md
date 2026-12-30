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

EntityFireBat.java:235-237 sets recentlyHit to 60 on the target at every attack of a summoned bat; firebat.rs:578-633 does not, so mobs killed by the bats give no experience or player-only drops. guard.rs:280-294 already does this for the Visor.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
