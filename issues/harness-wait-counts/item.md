---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# harness: `wait` counts 20/s client ticks, not server ticks, when the tick rate is not 20

Measured: at rate 60 wait 300 = 902 game ticks, at rate 200 wait 6000 = 60012. Every scenario with fixed limits per wait at another rate is off by rate/20. Also check the other aura_nodes scenarios: the '[b]' regrowth one has fixed limits per wait. Document it, or add a wait on `time query gametime`.

## Resolution

### 2026-12-28T19:49:37Z · @conductor

Done: scenarios start at tick rate 20, contracts put 20 back, the rule is in planning/harness.md.
