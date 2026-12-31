---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: play the Charging and Frugal scenarios of the charged wands

Charging is wired but was only compiled. Step 8 must play the L4 Charging scenarios of wand_of_fire, wand_of_frost and wand_of_equal_trade, and the L2 Frugal ones once the wands work. Also check that wear_slot gives one break sound, not two: that ItemStack::hurt_and_break is silent is only read from its documentation.
