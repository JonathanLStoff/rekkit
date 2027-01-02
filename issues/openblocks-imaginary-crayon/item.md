---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-recipes
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-recipes', '@openblocks-imaginary-modes', '@openblocks-imaginary-item-2', '@openblocks-pencil-crayon-3', '@openblocks-epic-eraser', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: crayon mixing, crayon glasses and epic eraser recipes

Three custom recipes over the pure mixing code (mixing.rs). CrayonMixingRecipe: 3x3, the average colour, uses = count * 0.9, the remainder copies with uses - 1 (none at 0), no match with a pencil or fewer than 2 counted. CrayonGlassesRecipe: paper and one imaginary item with uses >= 1 (a pencil allowed, colour 0); result crayon glasses with that Color; the imaginary item leaves uses - 1. EpicEraserRecipe: one eraser and one item with Lore or SillyLore; result a copy of that item with both removed; the eraser leaves its container copy. Two erasers or two lore items: no match. Done: each recipe's match and result are tested in the game (level 4): a mix of crayons, the glasses recipe with a pencil and a crayon, an eraser with a lore item.

Size: ~80k tokens.
Covers: crayon_mixing_recipe, crayon_glasses_recipe, epic_eraser_recipe
Read first: spec crayon_mixing_recipe, crayon_glasses_recipe, epic_eraser_recipe, imaginary_item
Java: CrayonMixingRecipe, CrayonGlassesRecipe, EpicEraserRecipe
Files: mods/openblocks/src/imaginary/recipes.rs, mods/openblocks/hooks/src/imaginary/recipes.rs

## Comments

### 2026-12-30T12:07:24Z · @domain-builder

[domain-builder] done: Mixing crayons, making crayon glasses, and wiping lore with the epic eraser.
Files: mods/openblocks/src/imaginary/recipes.rs, mods/openblocks/src/imaginary/mixing.rs, mods/openblocks/hooks/src/imaginary/recipes.rs, mods/openblocks/hooks/src/imaginary/eraser.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test: pass. In the game: mixing red and blue gives 8323199 with 1.8 uses and leaves both with 9 (img10, corrected steps); red crayon and paper give red glasses and leave 9 uses (img5, corrected); the eraser with a lore item, and no match for two erasers or two lore items (img12, img15). FIXED in play: the wiped item kept a mark of the removed lore, so it would not have stacked with a new one. DIFFERS: the original gives back the whole stack for one item taken, a duplication; mine gives one. The eraser reads SillyLore from custom_data.SillyLore. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:24Z · @conductor

Mixing crayons, making crayon glasses, and wiping lore with the epic eraser.
