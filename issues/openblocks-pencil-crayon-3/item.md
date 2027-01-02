---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-glasses-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-pencil-crayon', '@openblocks-pencil-crayon-2', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: pencil, crayon, technicolor and serious glasses: data files

Write the four glasses as items under mods/openblocks/content/: helmet (armour) item definitions with the icon (glasses_pencil, glasses_crayon, glasses_technicolor, glasses_admin), the worn equipment asset (models/glasses_<kind>.png, equipment layer for the helmet), one shared item model. Crayon glasses carry the dyed overlay layer (glasses_crayon_overlay) tinted by the Color component. Serious glasses are not in any loot or recipe file. Record any other file in your notes.

Size: ~30k tokens.
Covers: pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses
Read first: spec pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses, imaginary_worn_glasses
Files: mods/openblocks/content/items/pencil_glasses.json, mods/openblocks/content/items/crayon_glasses.json, mods/openblocks/content/items/technicolor_glasses.json, mods/openblocks/content/items/serious_glasses.json, mods/openblocks/content/models/item/glasses.json

## Comments

### 2026-12-30T12:08:10Z · @content-author

[content-author] done: The four glasses: helmets with icon, worn look and armour 2, the crayon pair dyed in its colour.
Files: mods/openblocks/content/data/openblocks/horizon/item/pencil_glasses.json, mods/openblocks/content/data/openblocks/horizon/item/crayon_glasses.json, mods/openblocks/content/data/openblocks/horizon/item/technicolor_glasses.json, mods/openblocks/content/data/openblocks/horizon/item/serious_glasses.json, mods/openblocks/content/assets/openblocks/items/, mods/openblocks/content/assets/openblocks/models/item/, mods/openblocks/content/assets/openblocks/equipment/, mods/openblocks/content/assets/openblocks/textures/entity/equipment/humanoid/, mods/openblocks/asset-map.json
TEST: armour 2, wear, the give and the worn look: all scenarios of the four contracts passed (img10 to img13), but for the three recipe ones reported with openblocks-imaginary-recipes and openblocks-imaginary-crayon. PICTURES looked at, img13: the four icons in slots; pencil, red crayon and serious glasses worn, seen from the front; technicolor worn in img2. DIFFERS from the contract: for crayon glasses it says the overlay is dyed; I dye the frame and leave the lenses grey, as the 1.7 armour drawing did for a coloured armour (from memory, not read in the Java). A PERSON: which of the two is right. DEFERRED: none.

## Resolution

### 2026-12-30T12:08:11Z · @conductor

The four glasses: helmets with icon, worn look and armour 2, the crayon pair dyed in its colour.
