---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: simple.json and gen_models.py must use the "boxes" key

'Held gun model files' does not name the key that holds the box list. fancy.json uses "boxes"; simple.json and gen_models.py were not there yet to match. State the key in the spec section.

## Resolution

### 2026-12-28T17:30:15Z · @conductor

Solved: item data, names, recipes and item definitions are written.
