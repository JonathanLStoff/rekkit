---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks: verify ColorMeta values and PlayerMovementEvent jump/sneak timing

OpenModsLib classes are not in the decompile; colours and the event's exact trigger are not checked.

## Resolution

### 2026-12-30T22:03:42Z · @conductor

OpenModsLib 0.10.1 is decompiled now, and the groups that use ColorMeta and the movement event (paint, imaginary, elevator, glider) were compared with it before their commits.
