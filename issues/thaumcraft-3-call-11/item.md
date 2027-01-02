---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call aura::exchange::tick from the server tick and send its Update

The logic is pure; nothing calls it yet. The glue needs one tick counter, random source and AuraNodes per level, the loaded-chunk test and the biome's aspect, and has to send changed nodes, deletions (to all players) and transfer effects (around the midpoint of from and to, distance + 32 blocks). The aura_nodes L3 regeneration and L4 scenarios depend on it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
