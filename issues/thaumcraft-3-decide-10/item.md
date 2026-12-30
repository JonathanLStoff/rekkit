---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide whether to keep the quirk that tools on a research table's far half can start a second table

ItemInkwell:29 refuses only a clicked half with data 6. A far half with data 7-9 that has a plain Table beside it becomes a new research table and leaves the first one without its half. The spec does not mention it; it is in table.json's notes with no scenario.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
