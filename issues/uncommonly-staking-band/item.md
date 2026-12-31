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

# thaumrust_3: contract scenario: a clay golem passes by furnace fuel marked from below

For the test-smith, in planning/mods/thaumrust_3.contract/clay_golem.json; not run yet. The marker at [5,0,6] touches only the underside of the furnace at [5,1,6]; the chest is further away. In the original the furnace's bottom side is the output slot only. Scenario: {"name": "clay golem leaves the fuel of a furnace marked from below and fetches coal from the chest further away", "level": 6, "covers": ["fetches what its home container lacks from marked containers"], "java": "AITakeSupplyInv#a:24-129", "area": [12, 10], "steps": [{"command": "gamemode survival"}, {"command": "kill @e[type=thaumrust_3:clay_golem,distance=..40]"}, {"wait": 25}, {"command": "kill @e[type=minecraft:item,distance=..40]"}, {"setblock": [1, 0, 2, "minecraft:chest"]}, {"wait": 5}, {"use": "thaumrust_3:clay_golem_worker", "on": [1, 0, 2]}, {"wait": 10}, {"expect_entity": ["thaumrust_3:clay_golem", "==1"], "radius": 20}, {"setblock": [5, 1, 6, "minecraft:furnace"]}, {"command": "data merge block {x} {y} {z} {Items:[{Slot:1b,id:\"minecraft:coal\",count:8}]}", "at": [5, 1, 6]}, {"setblock": [5, 0, 6, "thaumrust_3:white_marker"]}, {"setblock": [9, 0, 6, "minecraft:chest"]}, {"setblock": [10, 0, 6, "thaumrust_3:white_marker"]}, {"insert": [9, 0, 6, "minecraft:coal", 8]}, {"give": "minecraft:coal", "count": 8}, {"interact_entity": "thaumrust_3:clay_golem"}, {"wait": 10}, {"click_slot": 0, "shift": true}, {"wait": 3}, {"expect_slot": [300, "minecraft:coal", "==8"]}, {"ctl": ["close"]}, {"wait": 600}, {"expect_container": [1, 0, 2, "minecraft:coal", "==8"]}, {"expect_container": [9, 0, 6, "minecraft:coal", "==0"]}, {"expect_container": [5, 1, 6, "minecraft:coal", "==8"]}, {"remove": [5, 0, 6]}, {"remove": [10, 0, 6]}, {"command": "kill @e[type=thaumrust_3:clay_golem,distance=..40]"}]}. Check that `command` takes `at` with {x} {y} {z} as `ctl` does; if not, fill the fuel slot another way.

## Resolution

### 2026-12-28T22:19:12Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
