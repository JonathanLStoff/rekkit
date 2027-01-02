---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: try magic mirrors in a game with regions on

Items both ways, linking, and breaking one of a pair, within one dimension and to the nether, also with a server stop right after sending. Only unit tests with a stand-in for the parts exist.

## Comments

### 2026-12-29T06:55:42Z · @conductor

Deferred: the engine's region threads ([regions]) are off by default and need a server with two players far apart. Unit tests cover the rules.
