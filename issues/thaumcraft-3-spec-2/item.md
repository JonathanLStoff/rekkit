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

# thaumrust_3 spec: a bore with no node digs 2 blocks before it stops

The spec says a node in range is needed and the outline says it stays idle. findNextBlockToDig:456 asks for 0 vis on two blocks of three and AuraManager#decreaseClosestAura:256 grants 0 without a node. The scenario follows the Java (9 blocks, 7 left).

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
