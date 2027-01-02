---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# horizon: no typed host call to mark a living entity as recently hit by a player

EntityFireBat:235-237 sets recentlyHit to 60 on the target of a summoned firebat's attack, so that its death gives player-kill drops and experience. The search of horizon-mod-vocab found only readers (living_last_hurt_mob, living_last_attacker) and no setter. The entity data keys last_hurt_by_player and last_hurt_by_player_memory_time exist, but need a player's UUID, which a summoned firebat does not have; writing them by merge_nbt was not tried.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
