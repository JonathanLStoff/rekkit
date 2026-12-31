---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: thaumium_ingot has no item definition, and the five elemental tools name it in minecraft:repairable

contract-check lists thaumrust_3:thaumium_ingot as missing from the port. Until content/data/thaumrust_3/horizon/item/thaumium_ingot.json exists the anvil scenarios cannot pass, and an unknown item id in the component may stop the tools from loading (not tested).

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
