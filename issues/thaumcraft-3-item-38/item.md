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


# thaumrust_3: item iron_golem_guardian

Differs from the original (live 11_entity), for domain-builder:
- thaumrust_3:iron_golem_guardian minecraft:armor: no number in the reply ({"chat": ["Entity Iron Golem Guardian has no attribute Armor"], "ok": true, "value": null})
- thaumrust_3:iron_golem_guardian minecraft:step_height: no number in the reply ({"chat": ["Entity Iron Golem Guardian has no attribute Step Height"], "ok": true, "value": null})

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:11Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
