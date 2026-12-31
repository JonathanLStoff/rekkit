---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- block
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: block shimmerleaf

Differs from the original (live 7_break), for content-author:
- breaking it dropped {'thaumrust_3:quicksilver': 1}, expected thaumrust_3:shimmerleaf (loot table)

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:08Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
