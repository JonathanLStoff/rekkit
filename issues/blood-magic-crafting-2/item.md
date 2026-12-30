---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-armour
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Crafting recipes: bound and omega armour, forge, sockets, glyphs, inhibitor

Write the bound armour, soul armour forge, sockets, glyph and armour inhibitor recipes from the spec tables. The transcendent orb in the stability and enchantment glyph recipes is a plain ItemStack (meta 0 only). Omega pieces are not crafted; they come from the bound pieces. Done: contract-check clean for each output in the file; the recipe scenario at level 1 passes.

Size: ~120k tokens.
Covers: bound_helmet, bound_plate, soul_armour_forge, empty_socket, filled_socket, glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, armour_inhibitor
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks), Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/armour.json
