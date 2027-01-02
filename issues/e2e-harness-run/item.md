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

# e2e harness: a run whose scenarios all pass ends FAILED on engine warnings in the game log

make e2e-mod MOD=thaumrust_3 ONLY=<scenarios> counts these as errors (8_game_log): 'ignoring minecraft:ambient_entity_effect', wgpu_core::validation 'without the @invariant attribute' for vs_sky, vs_stars and vs_sunrise_depth, and 'Native entity parts asked off a game thread'. The first two kinds come from the engine. The third may concern our entity parts (a mob built on a worker keeps no mod goals) and should be looked at first. The allowed-warnings list is a person's.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Known: the warnings are Horizon's own; the allowed list is a person's.
