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

# thaumrust_3 contract: scenario for the sandstone tower of desert villages (wizard_tower)

{"name": "desert village: the tower and its foundation are sandstone", "level": 4, "covers": ["generates in villages"], "steps": [{"command": "execute in minecraft:the_end run forceload add -760 400 -697 463"}, {"wait": 300}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 141 416 -712 170 446 minecraft:air"], "expect": ".*"}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 140 416 -712 140 446 minecraft:stone"], "expect": ".*"}, {"ctl": ["command", "execute in minecraft:the_end run place jigsaw thaumrust_3:wizard_tower_desert minecraft:building_entrance 1 -728 145 431"], "expect": "."}, {"wait": 40}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 141 416 -712 141 446 minecraft:air replace minecraft:sandstone"], "expect": "(?i)filled 60\\b"}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 142 416 -712 170 446 minecraft:air replace minecraft:chiseled_sandstone"], "expect": "(?i)filled 12\\b"}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 142 416 -712 170 446 minecraft:air replace minecraft:cut_sandstone"], "expect": "(?i)filled 24\\b"}, {"ctl": ["command", "execute in minecraft:the_end run fill -744 142 416 -712 170 446 minecraft:air replace minecraft:sandstone"], "expect": "(?i)filled \\d{3}\\b"}, {"ctl": ["command", "execute in minecraft:the_end run execute positioned -728 145 431 run kill @e[type=minecraft:villager,distance=..30]"], "expect": ".*"}, {"command": "execute in minecraft:the_end run forceload remove -760 400 -697 463"}]}

## Resolution

### 2026-12-28T22:36:07Z · @conductor

Taken into the contract and the spec.
