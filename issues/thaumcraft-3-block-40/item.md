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


# thaumrust_3: block table

Differs from the original (live 3_select, live 4_gui), for domain-builder:
- {'error': 'no thaumrust_3:scribing_tools[damage=50] in the inventory'}
- {'error': 'no thaumrust_3:wand_of_the_apprentice[custom_data={vis:50}] in the inventory'}
- right-clicked, a block the original gives no GUI: it opened a container screen

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:09Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
