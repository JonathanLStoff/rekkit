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

# thaumrust_3: contract scenario for stacked levitators (arcane_levitator)

{"name": "of two stacked arcane levitators only the bottom one slows a fall", "level": 3, "covers": ["a levitator ends the column of another in its stack"], "area": [5, 5, 30], "java": "TileLifter#g:33,45 (the scans stop at an opaque cube, which BlockLifter is to them), :66-80 (* 0.9 a tick once: about -0.66 at most; twice would never pass -0.38)", "steps": [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~1 ~23 ~1 minecraft:glass"], "at": [2, 0, 2]}, {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~ ~23 ~ minecraft:air"], "at": [2, 0, 2]}, {"setblock": [2, 24, 2, "thaumrust_3:arcane_levitator"]}, {"setblock": [2, 25, 2, "thaumrust_3:arcane_levitator"]}, {"wait": 220}, {"summon": "minecraft:pig", "at": [2, 22, 2], "nbt": "{Tags:[\"tcl_stack\"]}"}, {"wait": 20}, {"data": {"entity": "@e[tag=tcl_stack,limit=1]", "path": "Motion[1]"}, "save": "speed"}, {"expect_value": "$speed <= -0.48"}, {"expect_value": "$speed >= -0.72"}, {"command": "kill @e[tag=tcl_stack]"}]}

## Resolution

### 2026-12-28T22:55:59Z · @conductor

Taken into the contract, or noted.
