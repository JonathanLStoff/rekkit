---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-recipes
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar-4', '@blood-magic-altar-5', '@blood-magic-blood-4', '@blood-magic-life']
closed: 2026-12-28
---

# blood_magic: Altar recipe table: 25 crafts and 6 orb fills

src/altar/recipes.rs: the 31 rows of the ALTAR RECIPES table: 25 crafting rows and 6 orb fills (rows 7-12). Match: tier >= min tier, same item and meta (no NBT). Output count = result x input stack; LP = LP required x input stack. Vanilla inputs are minecraft ids; the field_ names in the table are mapped to them by the contract step, not here. Cross-lane inputs (lava_crystal, teleposition_focus, empty_socket, dusk and other scribe tools, block_crystal) are plain ids. Done: every row matches at its min tier and not below; the crate builds.

Size: ~150k tokens.
Covers: altar_recipes
Read first: spec ALTAR RECIPES (`AlchemicalWizardry#initAltarRecipes`, registry `api/altarRecipeRegistry/AltarRecipeRegistry.java`)
Java: AlchemicalWizardry#initAltarRecipes
Files: mods/blood_magic/src/altar/recipes.rs, mods/blood_magic/src/altar/mod.rs
