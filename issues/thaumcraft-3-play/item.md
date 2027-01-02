---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: play the burial mound chest loot scenarios once the elemental tools are registered

chests/burial_mound names axe_of_the_stream, sword_of_the_zephyr, shovel_of_the_earthmover, pickaxe_of_the_core and hoe_of_growth, which contract-check reports as not in the port; the table may not load until they exist. It is also the first table found in the repo to use nested minecraft:loot_table and minecraft:empty entries, so confirm that Horizon rolls them.
