---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: play the aura with two players far apart so that the level has regions

Only unit tests cover this change. A game should confirm that nodes near both players regenerate once per turn, that wands in a region see the saved nodes, and that nodes changed in a region are there after a restart.

## Comments

### 2026-12-29T06:55:42Z · @conductor

Deferred: the engine's region threads ([regions]) are off by default and need a server with two players far apart. Unit tests cover the rules.
