---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
labels:
- step:8
---

# rustpower_2: the in_enchanting_table tag fails to load over disjunction and vorpal

Seen whenever rustpower_2 is loaded (build 241c96ae1f61-7e6ff25fbb61, 2026-12-29): `Couldn't load tag minecraft:in_enchanting_table as it is missing following references: rustpower_2:disjunction, rustpower_2:vorpal`. The whole tag then fails to load. The enchantment files exist in mods/rustpower_2/content/data/rustpower_2/enchantment/. Not looked into.
