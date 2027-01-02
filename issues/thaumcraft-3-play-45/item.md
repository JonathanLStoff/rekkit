---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: play the aura and the queues in a game with a level split into regions

The region behaviour rests on unit tests and on reading regions.rs; no game with regions was played. Check one aura advance per game time, a wizard, a Zephyr sweep and an Equal Trade swap across a region border.

## Comments

### 2026-12-29T06:55:42Z · @conductor

Deferred: the engine's region threads ([regions]) are off by default and need a server with two players far apart. Unit tests cover the rules.
