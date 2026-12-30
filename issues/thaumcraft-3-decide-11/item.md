---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide which tin and silver nugget the crucible gives when only Thermal Expansion is installed

The outline shares tin_nugget and silver_nugget with rustpower_2, but thermal_expansion has its own (marked not_shared). In the Java any registered ingotTin or ingotSilver turns the recipe on (Config:2894-2903, 2922-2931), so with Thermal Expansion alone the recipe should still exist and needs an output id.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
