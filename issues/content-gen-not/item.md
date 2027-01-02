---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-6
---

# content_gen: do not write a mod tab when the creative_tab contract names a vanilla tab

content-gen wrote horizon/creative_tab/obsidian_pressure_plates.json and an itemGroup key although the contract says tab minecraft:redstone_blocks; both had to be removed by hand.
