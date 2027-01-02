---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-recipes-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary recipes: pencil, sixteen crayons, pencil glasses, eraser (data)

Write the shapeless recipes as data: pencil (coal, stick c:rods/wooden, ender eye, slimeball; result pencil with uses 10), sixteen crayons (dye of the colour c:dyes/<colour>, paper, ender eye, slimeball; result crayon with uses 10 and the colour), pencil glasses (a pencil with any uses, and paper), and the epic eraser shapeless (lapis c:gems/lapis, slimeball, white wool metadata 0). Counts that imaginary.md says are not checked: read Config.java for those lines only (474-479, 671-676, 822). The custom recipes (crayon mixing, crayon glasses, EpicEraserRecipe) are code, not data: no files here.

Size: ~40k tokens.
Covers: pencil_recipe, crayon_recipes, pencil_glasses_recipe, epic_eraser_recipe
Read first: spec pencil_recipe, crayon_recipes, pencil_glasses_recipe, epic_eraser_recipe
Files: mods/openblocks/content/recipes/pencil.json, mods/openblocks/content/recipes/crayon_*.json (sixteen, one per colour: this ticket's own files, counted as one), mods/openblocks/content/recipes/pencil_glasses.json, mods/openblocks/content/recipes/epic_eraser.json

## Comments

### 2026-12-30T12:07:41Z · @content-author

[content-author] done: The recipes of the pencil, the sixteen crayons, the pencil glasses and the epic eraser.
Files: mods/openblocks/content/data/openblocks/recipe/pencil.json, mods/openblocks/content/data/openblocks/recipe/crayon_<16 colours>.json, mods/openblocks/content/data/openblocks/recipe/crayon_mix.json, mods/openblocks/content/data/openblocks/recipe/crayon_glasses.json, mods/openblocks/content/data/openblocks/recipe/epic_eraser.json, mods/openblocks/content/data/openblocks/recipe/epic_eraser_wipe.json
TEST: own steps, img23: a crafter made the pencil (no Color, 10 uses) and all sixteen crayons, each with its colour and 10 uses. The eraser's recipe passed in img12. Pencil glasses are made by the same code recipe as the crayon glasses (file crayon_glasses.json), because the pencil keeps its uses less one. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:41Z · @conductor

The recipes of the pencil, the sixteen crayons, the pencil glasses and the epic eraser.
