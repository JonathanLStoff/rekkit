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

# thaumrust_3: Pickaxe of the Core gives a cluster for each raw metal dropped, multiplied by Fortune

Java ItemElementalPickaxe:128-137 and Utils:792-817 copy the count of the ore's drop, which was the ore block itself in 1.4.7; ours tools.rs:237-250 copies the count of raw metal after Fortune. Decide whether one ore gives one cluster.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.
