---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels:
- mod:rustpower_2
---

# rustpower_2: enchantment tag names two enchantments the game cannot find

## Description

Seen in a live run of rusty_nether_ores+rustpower_2+railcraft+thermal_expansion+inrustrialcraft_2 on native-050b304: ERROR Couldn't load tag minecraft:in_enchanting_table as it is missing following references: rustpower_2:disjunction, rustpower_2:vorpal. Both files exist under mods/rustpower_2/content/data/rustpower_2/enchantment/. The whole vanilla tag fails to load, so the enchanting table may offer nothing. Not looked into.
