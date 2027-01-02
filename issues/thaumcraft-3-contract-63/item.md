---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 contract: chest_loot scenarios 0-7 roll the chests nested, where loot modifiers never run

test-smith: the '300 rolls of ...' scenarios use `loot spawn ... loot {pools:[{rolls:60,entries:[{type:loot_table,value:minecraft:chests/...}]}]}`. The root is then an unnamed inline table, and global loot modifiers run once per named root roll, not on nested tables (horizon global-loot-modifiers.md, 'When modifiers run'). They will find 0 of our items whatever the content does; scenario 8 (igloo, expects none) passes trivially. Roll the chest itself, as the [b] scenarios 9-19 do with `loot give @s loot minecraft:chests/...`. With root rolls, 300 desert pyramid chests give about 3.4 of each tool, so 'each tool >= 1' would fail about 1 run in 8: use the sum of the four tools, as the [b] one does.
