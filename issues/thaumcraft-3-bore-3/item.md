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

# thaumrust_3: a bore newly seen by a client should swing from upright to its side

TileArcaneBore.java:644 calls setOrientation(.., false) from angles 0,0; ours starts at rest (hooks render_arcane_bore.rs:148, src/render/arcane_bore.rs:158).

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
