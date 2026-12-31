---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: contract scenario: two damaged wands in the crafting grid give nothing

For wand_of_fire, wand_of_frost, wand_of_lightning, wand_of_excavation, wand_of_equal_trade (ItemWandBasic.java:13 canRepair = false) and portable_hole (ItemPortableHole.java:15 setNoRepair). Counter-check: two damaged scribing_tools do combine (ItemInkwell.java:13 canRepair = true).

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Scenario added to wand_of_fire; passes.
