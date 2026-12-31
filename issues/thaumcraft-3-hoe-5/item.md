---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: Hoe of Growth should finish a sapling or crop in one use

ItemElementalHoe.java:58,74 with Utils.java:54-82 calls the plant's grow method without a chance roll; tools.rs:619 uses the engine's bone_meal. Check that engine function first.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
