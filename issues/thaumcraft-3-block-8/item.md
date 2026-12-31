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


# thaumrust_3: block water_infused_stone

Differs from the original (live 7_break), for content-author:
- breaking it dropped {'thaumrust_3:water_shard': 1}, expected thaumrust_3:water_infused_stone (loot table)

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:10Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
