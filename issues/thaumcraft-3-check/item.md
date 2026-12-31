---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: check who applies Haste

o2-enchant-files gives Haste as a movement_speed attribute. it-gear-boots may also apply it (EventHandler 243-262); it must only be applied once. Its air speed part has no attribute: decide whether to drop it.

## Resolution

### 2026-12-27T23:07:47Z · @conductor

Settled in the spec's linking pass, or decided in thaumcraft-3-1's notes.
