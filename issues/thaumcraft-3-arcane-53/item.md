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

# thaumrust_3: the arcane bore still makes as many clusters as the ore dropped raw metal

hooks/src/glue/blocks/arcane_bore_dig.rs:228-288 (clustered) uses stack.count(), so Fortune and copper multiply clusters as the Pickaxe of the Core did before this ticket. Utils#findSpecialMiningResult:792-817 is given the ore's own drop, one block. core_pickaxe::mined can be shared. Check the bore's own Java and scenarios first; I did not read them.

## Resolution

### 2026-12-29T07:38:36Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
