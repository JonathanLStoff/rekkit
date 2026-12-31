---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
labels:
- contract
- domain-builder
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: match the original: advanced_stone_golem (domain-builder)

Differs from the original (live 11_entity), for domain-builder:
- thaumrust_3:advanced_stone_golem minecraft:armor: no number in the reply ({"chat": ["Entity Advanced Stone Golem has no attribute Armor"], "ok": true, "value": null})
- thaumrust_3:advanced_stone_golem minecraft:step_height: no number in the reply ({"chat": ["Entity Advanced Stone Golem has no attribute Step Height"], "ok": true, "value": null})

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:06Z · @conductor

No difference from the original any more (make contract-check)
