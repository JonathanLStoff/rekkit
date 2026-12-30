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

# thaumrust_3 spec: say that the arcane worktable's uncrafted result must not drop

Utils#dropItems:830 drops slot 9 too, so breaking a table with a result showing gives the result and the ingredients. The bug policy says to fix dupes, but the spec's Arcane Worktable section does not mention it, and the infusion altar should be checked for the same.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
