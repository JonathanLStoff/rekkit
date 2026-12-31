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

# thaumrust_3: spec wording on the notes' tint

The spec says notes and discovery are 'both tinted by the main aspect'. ItemResearchNotes:55-62 tints only the overlay pass (139/140), not the base sprite (141/142), and leaves the overlay white at damage 0.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
