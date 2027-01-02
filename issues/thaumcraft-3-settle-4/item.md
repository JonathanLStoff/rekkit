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

# thaumrust_3: settle whether notes without progress are tinted

The spec and thaumcraft-3-set say the overlay is white at progress 0, and the code does that. In the Java the colour follows the damage (ItemResearchNotes:55-62), and ResearchManager#createResearchNoteForPlayer:54-55 sets it to the main aspect as the notes are written, so those are tinted from the start. If the Java is right, drop the progress test in overlay_colour.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
