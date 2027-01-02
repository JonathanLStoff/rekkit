---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: corrected scenario: a pencil and paper make no crayon glasses

WHAT IT EXPECTS CHANGES, with a new name; it replaces "a pencil and paper make crayon glasses with Color 0". Four other scenarios expect pencil glasses from the same grid. Config.java 675 adds the shapeless pencil glasses, and line 680 sorts CrayonGlassesRecipe "after:minecraft:shapeless", so the pencil glasses come first. Passed in img12. Paste: {"name": "a crayon of Color 0 and paper make crayon glasses with Color 0", "level": 4, "covers": ["recipe: paper and one imaginary item with uses >= 1 (a pencil gives Color 0): crayon_glasses_recipe"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:imaginary[custom_data={Uses:10,Color:0}] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:paper 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:crayon_glasses", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "Color[^0-9]+0(?![0-9])"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Replaced by "a crayon of Color 0 and paper make crayon glasses with Color 0" (Config.java 675 and 680: a pencil gives pencil glasses); passes in im3/im4, outline corrected.
