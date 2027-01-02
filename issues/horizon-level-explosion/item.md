---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: level explosion, ignite, effect, dimension change, swap and spawn calls not confirmed

level_explode (levels.rs:2173) exists but its return type is not checked; Ignite, Effect, ToEnd, Swap and Spawn have no call found. Those Acts log a warning until they land.
