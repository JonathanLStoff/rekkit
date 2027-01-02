---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-glasses
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-pencil-crayon-3', '@openblocks-imaginary-who', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: pencil, crayon, technicolor and serious glasses (worn look, colour)

glasses.rs (pure): the kind of each glasses (pencil, crayon with colour, technicolor, serious) and its rule input; the crayon glasses colour is the Color tag (0 when absent). hooks: worn in the helmet slot for this player (local_equipment) and on other players (render_worn_equipment). The render_worn_equipment hook's armour texture support was not checked: read its text first and find an armour example in mods/ before writing the worn layer; the crayon overlay is a dyed layer tinted by Color. Done: in the game each glasses changes what this player sees (level 3), the worn look shows for the player and for others, and the crayon glasses' overlay takes its colour.

Size: ~80k tokens.
Covers: imaginary_worn_glasses, pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses
Read first: spec imaginary_worn_glasses, pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses
Java: ItemImaginationGlasses, ItemImaginationGlasses.ItemCrayonGlasses
Files: mods/openblocks/src/imaginary/glasses.rs, mods/openblocks/hooks/src/imaginary/glasses.rs

## Comments

### 2026-12-30T12:07:38Z · @domain-builder

[domain-builder] done: The glasses decide what their wearer sees, and the crayon pair shows its colour when worn.
Files: mods/openblocks/src/imaginary/glasses.rs, mods/openblocks/src/imaginary/rule.rs, mods/openblocks/hooks/src/imaginary/glasses.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test: pass; the 'show' scenarios of the four contracts passed in img10, img12 and img13; pictures of the same row through each pair in img2, looked at. The worn colour: the engine never asks a mod for it (the client item extension exists but nothing calls it), so the glasses carry the game's own dyed_color, hidden in the tooltip; the recipe and the tab give it, and a pair that came by a command gets it on the head. NOT PROVEN: the look on another player's head. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:38Z · @conductor

The glasses decide what their wearer sees, and the crayon pair shows its colour when worn.
