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


# thaumrust_3: block silverwood_sapling

Differs from the original (live 3_select), for domain-builder:
- {'error': 'no thaumrust_3:hoe_of_growth[damage=100] in the inventory'}
- {'error': 'no thaumrust_3:hoe_of_growth[damage=1351] in the inventory'}

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:08Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
