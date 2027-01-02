---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
---

# other mods' ore ids (oreCinnabar, oreAmber, oreApatite, oreCopper, oreTin, oreSilver, oreLead, oreSunstone, oreMoonstone, oreIridium, oreCertusQuartz) have no id table

The Java uses the OreDictionary; the glue maps only the vanilla ores in ORES and drops the rest until their Horizon ids are known. Those weights are missing from the rolls.
