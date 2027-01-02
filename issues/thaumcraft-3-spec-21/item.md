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

# thaumrust_3 spec: say whether shift-click into the advanced stone golem keeps its limit of 1

The outline says shift-click stays within the golem's stack limit, but ContainerGolemStoneAdvanced:66 calls the plain merge without the limit, although EntityGolemStoneAdvanced:17 sets it to 1. From the Java a whole stack looks able to go in. Not tested.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
