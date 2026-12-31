---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- item
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: item alumentum

Differs from the original (live 11_entity), for domain-builder:
- thaumrust_3:alumentum summoned: got 0, expected >= 1

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:13Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
