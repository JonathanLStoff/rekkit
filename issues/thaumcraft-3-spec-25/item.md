---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: say the arcane pressure plate senses 4 pixels high

The spec section says '2 pixels in from each side, 4 high'; the Java box is y to y + 0.25 (BlockWoodenDevice:453-461). A builder could read it as 4 blocks.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
