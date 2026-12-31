---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: log once when a window's background picture is missing, in the other windows too

Only the hungry chest checks the answer of draw.sprite. The arcane worktable, arcane bore, infusion altar, research table, hand mirror, golem and thaumonomicon windows ignore a false, so a missing picture there is silent. A small shared helper in the glue would do; those files are outside this ticket's owns. Low priority: their names are now checked by hooks/tests/picture_names.rs.

## Resolution

### 2026-12-29T06:55:42Z · @conductor

Not needed: hooks/tests/picture_names.rs checks every window's picture name.
