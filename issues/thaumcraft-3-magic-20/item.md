---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a magic item goes on burning after it leaves fire

Severity low, from tc3-review-throws finding 9, not in this ticket's points: special_items.rs burns() takes damage only while the item's middle is in fire or lava; the original's entity stays alight.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Checked or fixed by tc3-last-small.
