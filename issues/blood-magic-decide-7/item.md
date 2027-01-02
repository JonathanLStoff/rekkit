---
created: 2026-12-28
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: blood-magic-3
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: decide whether simple_catalyst is a reagent

The ticket lists simple_catalyst as a reagent, but Java ReagentRegistry.initReagents (lines 27-73) registers only 15 reagents and AlchemicalWizardry.initReagentRegistries (3051-3103) does not list simpleCatalyst. Ticket and Java disagree; the enum follows the Java.

## Resolution

### 2026-12-30T07:58:29Z · @conductor

Decided 12-30: simple_catalyst is NOT a reagent. The original registers 15 reagents and the catalyst is not one of them; the port's reagent enum already matches. The ticket text was wrong, no code change.
