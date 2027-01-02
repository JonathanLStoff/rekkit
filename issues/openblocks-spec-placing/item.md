---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks spec: placing an imaginary block is never refused for an entity in the way

The spec says it is refused with an entity in the way, but BlockImaginary.func_149668_a returns null, so the original places it inside a player. Ported as the Java.

## Resolution

### 2026-12-30T12:20:42Z · @conductor

func_149668_a returns null, so no entity refuses the block. Outline corrected.
