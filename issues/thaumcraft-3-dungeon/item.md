---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the dungeon scenarios of chest_loot.json need more rolls after the weight of 951

The ticket gives me loot.json, which does not exist; chest_loot.json is not on my list, so I left it. A draw now gives one of ours in 75 of 1026 instead of 75 of 196, about 5 times rarer. '300 rolls of a dungeon chest hold all seven, by their weights' compares amounts from 320 chests: by my estimate it fails by chance about 1 time in 10. Roll about 5 times as often. 'chest_loot: 120 dungeon chests hold ... [b]' wants each of the four tools (4.7 expected of each): fails about 1 time in 28. Ask for the sum of the tools, as the scenarios of the other chests do.

## Resolution

### 2026-12-29T12:52:17Z · @conductor

chest_loot.json rolls 5 and 3 times as often; passes
