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

# thaumrust_3: contract scenario, nitor and the arcane door stop a powered piston

{"name": "nitor and the arcane door stop a powered piston that pushes stone", "level": 4, "covers": ["pistons cannot push it"], "java": "BlockArcaneDoor#q_:330-332 (mobility 2); BlockNitor:83 (a tile entity: 1.4.7's piston does not extend against one)", "area": [5, 7], "steps": [{"setblock": [1, 0, 1, "thaumrust_3:nitor"]}, {"build": {"layers": [["D"]], "key": {"D": {"item": "thaumrust_3:arcane_door", "by_player": true}}, "at": [1, 0, 3]}}, {"setblock": [1, 0, 5, "minecraft:stone"]}, {"wait": 5}, {"setblock": [0, 0, 1, "minecraft:piston[facing=east]"]}, {"setblock": [0, 0, 3, "minecraft:piston[facing=east]"]}, {"setblock": [0, 0, 5, "minecraft:piston[facing=east]"]}, {"setblock": [-1, 0, 1, "minecraft:redstone_block"]}, {"setblock": [-1, 0, 3, "minecraft:redstone_block"]}, {"setblock": [-1, 0, 5, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_block": [2, 0, 5, "minecraft:stone"]}, {"ctl": ["command", "execute if block {x} {y} {z} minecraft:piston[extended=true]"], "at": [0, 0, 5], "expect": "Test passed"}, {"ctl": ["command", "execute if block {x} {y} {z} minecraft:piston[extended=false]"], "at": [0, 0, 1], "expect": "Test passed"}, {"ctl": ["command", "execute if block {x} {y} {z} thaumrust_3:nitor"], "at": [1, 0, 1], "expect": "Test passed"}, {"ctl": ["command", "execute if block {x} {y} {z} minecraft:piston[extended=false]"], "at": [0, 0, 3], "expect": "Test passed"}, {"ctl": ["command", "execute if block {x} {y} {z} thaumrust_3:arcane_door[half=lower]"], "at": [1, 0, 3], "expect": "Test passed"}, {"ctl": ["command", "execute if block {x} {y} {z} thaumrust_3:arcane_door[half=upper]"], "at": [1, 1, 3], "expect": "Test passed"}]}

## Resolution

### 2026-12-28T22:55:57Z · @conductor

Taken into the contract, or noted.
