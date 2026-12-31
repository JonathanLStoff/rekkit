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

# thaumrust_3 glue: run node flux and flux events in the world

aura/flux.rs only decides. The glue must call type_flux and roll_event in each node update, carry out every Action (wisp, lightning, effect, mob, growth, rain, thunderstorm) with the original's checks and chat messages (AuraManager:616-876), and call pay() only when it worked. All 21 flux scenarios depend on it. Skip if a glue ticket already covers this.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
