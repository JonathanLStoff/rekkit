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

# thaumrust_3 contract aura_nodes: the 'drained node takes vis' scenario counts wait ticks as game ticks

It sets `tick rate 60`, then `wait 300`, which is about 900 game ticks (45 turns), and expects p1 <= 17; 21 is right for that time. The second wait (3600 at rate 200) is about 36000 game ticks, about 30 regrowths per node, so p2 + q2 <= 48 cannot hold unless regrowth is counted. Use tick rate 20 or limits from $t1 - $t0 (turns = ticks/20, regrowth = ticks/1200 per node). Java: AuraCalculationThread#updateNode:91-98. Test-smith's file.

## Resolution

### 2026-12-28T19:49:37Z · @conductor

Done: scenarios start at tick rate 20, contracts put 20 back, the rule is in planning/harness.md.
