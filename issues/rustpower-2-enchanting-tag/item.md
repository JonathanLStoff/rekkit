---
created: 2026-12-30
updated: 2026-12-30
type: bug
reporter: conductor
status: open
priority: normal
---

# rustpower_2: in_enchanting_table tag names two enchantments that do not load

## Description

Seen in every rustbm suite part on 12-30 (5 game-log error lines a run): 'Couldn't load tag minecraft:in_enchanting_table as it is missing following references: rustpower_2:disjunction, rustpower_2:vorpal'. Either the two enchantment files are missing from the mod's content or the tag must list them as optional. Role: content-author. The mod is finished and renamed, so the fix goes through its own PR.
