---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract scenario: a crystal capacitor broken in creative drops once with its vis

For item 4 (test-smith; not run). crystal_capacitor.json: {"name": "crystal capacitor broken in creative drops one item with its vis", "level": 4, "covers": [], "area": [4, 4], "java": "BlockCrystal:171-187 (breakBlock drops it, whoever breaks it)", "steps": [{"command": "clear @s"}, {"ctl": ["command", "thaumrust_3 node clear {x} {y} {z}"], "at": [1, 0, 1]}, {"command": "kill @e[type=minecraft:item]"}, {"command": "gamemode creative"}, {"setblock": [1, 0, 1, "thaumrust_3:crystal_capacitor{storedVis:37s}"]}, {"ctl": ["break", "{x}", "{y}", "{z}"], "at": [1, 0, 1], "expect": "."}, {"wait": 5}, {"ctl": ["command", "execute if block {x} {y} {z} minecraft:air"], "at": [1, 0, 1], "expect": "Test passed"}, {"command": "gamemode survival"}, {"tp": [1, 0, 1]}, {"wait": 60}, {"expect_item": ["thaumrust_3:crystal_capacitor", "==1"]}, {"ctl": ["inventory"], "save": {"name": "amount", "regex": "\\bamount\\W+(\\d+)"}}, {"expect_value": "$amount == 37"}, {"tp": [0, 0, -1.5]}, {"command": "clear @s"}, {"command": "gamemode creative"}]}. Fill covers with the contract's own line for the drop.

## Resolution

### 2026-12-28T22:19:15Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
