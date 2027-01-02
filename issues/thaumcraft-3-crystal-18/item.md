---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: crystal clusters need their tint in the world

The shared model uses tintindex 0-4. Item tints are in items/*.json, but a placed block needs a native block colour, and I found none: hooks/src/glue/blocks/crystal_cluster.rs is an empty stub. Colours by tintindex: earth 00B900 x5; vis C53AFF x5; mixed C53AFF, FFFF92, FF4601, 00A7FF, 00B900. Air, fire and water need theirs too.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
