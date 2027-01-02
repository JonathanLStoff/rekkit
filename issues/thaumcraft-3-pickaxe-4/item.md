---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: Pickaxe of the Core gives several clusters for one ore with Fortune or copper

ItemElementalPickaxe.java:128-137 and Utils.java:792-817 use the count of the block's drop, one for iron and gold ore in 1.4.7; tools.rs:237-250 uses the count of today's raw metal drop. May need a person's decision.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
