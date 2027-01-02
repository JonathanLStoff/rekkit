---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# spec and Java: the outline says 'depth bound' and the spec says depth capped, but BlockRopeLadder.breakBlock and afterBlockPlaced have no depth number, only the y > 0 bound

under the anti-crash policy the port must cap a chain break and a column by a guard, and the contract needs the number chosen; today the attribute text and the Java disagree

## Resolution

### 2026-12-30T00:42:38Z · @conductor

Decided: the world's height is the only depth bound. Decision 9 in groups.md.
