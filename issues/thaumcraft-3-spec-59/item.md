---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the spec says research notes are white at progress 0

planning/mods/thaumrust_3.md, section Research items, says of the overlay sprites 'white at progress 0'. ItemResearchNotes:55-62 tests the item's damage, which is the main aspect's id, not the progress: only aspect id 0 and notes written on blank ones are white. The spec should say so, or the wrong colour may come back.

## Resolution

### 2026-12-29T02:22:42Z · @conductor

Done by a later ticket or contract change; the gate passes.
