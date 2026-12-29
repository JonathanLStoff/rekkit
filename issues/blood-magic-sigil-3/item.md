---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic sigil contracts: confirm the LP defaults (sigilWaterCost 100, sigilLavaCost 1000, sigilVoidCost 50, sigilBloodLightCost 10) in AlchemicalWizardry#preInit

the outline's defaults are not re-read; the water, lava, void and blood lamp LP scenarios use them as exact values
