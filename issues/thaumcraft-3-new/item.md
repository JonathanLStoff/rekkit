---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: new crucible notes written with a full pack lose their first progress

ResearchManager#createResearchNoteForPlayer:56-63 drops the notes and still returns them, so the craft progresses them, says 'You've learned something new!' and can give the item. research_items::find_or_write drops them and answers None, so crucible_wand says the findings can't be recorded and gives no item, though ink and paper are used. Fix in hooks/src/glue/items/research_items.rs: answer the note without a slot and let the caller drop it once progressed; then adapt crucible_wand::succeeds.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-screens.
