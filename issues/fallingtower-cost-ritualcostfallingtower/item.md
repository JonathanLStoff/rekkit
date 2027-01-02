---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
---

# FallingTower cost: ritualCostFallingTower[1] default not found

RitualEffectSummonMeteor.getCostPerRefresh returns AlchemicalWizardry.ritualCostFallingTower[1]; the default value was not in preInit or load 601-700 of AlchemicalWizardry.java. Needed by the ritual port.
