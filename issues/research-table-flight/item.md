---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# Research table: Flight bonus counts everything off the ground, the original only what just jumped or was knocked

TileResearchTable:246 reads Entity field `am`, which I take to be isAirBorne: set by a jump or knockback and cleared when the entity tracker next sends the entity. The spec says 'airborne', and I found no such flag in the mod API, so research_table_bonus.rs uses not on the ground and not in water. A hovering bat or blaze therefore gives Flight 0.5 all the time. Someone should confirm the field and decide; an exact port may need a horizon read of the needs-sync flag.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-blocks-loose.
