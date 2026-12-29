---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: decide whether simple_catalyst is a reagent

The ticket lists simple_catalyst as a reagent, but Java ReagentRegistry.initReagents (lines 27-73) registers only 15 reagents and AlchemicalWizardry.initReagentRegistries (3051-3103) does not list simpleCatalyst. Ticket and Java disagree; the enum follows the Java.
