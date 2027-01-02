---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks simple: config key collision spongeStickRange / spongeRange

Config.java 285-287 declares spongeStickRange with the key name spongeRange, the same key as spongeRange. Decide which key the port writes (default: separate keys) and report the other.

## Resolution

### 2026-12-29T23:08:01Z · @issuectl

Decided: spongeStickRange has a key of its own (groups.md).
