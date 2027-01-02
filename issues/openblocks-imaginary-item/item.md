---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-item-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary item (pencil and crayon): data files

Write the item definition and its models for imaginary: the pencil (pass 0 pencil, pass 1 overlay) and the crayon (crayon_1 untinted, crayon_2 tinted by the Color component, overlay pass 2), a multi-pass item with no durability bar, stack size 1. Overlays per mode (the eight overlay_* textures) are chosen by the mode, in the item definition. Record any other file in your notes. Textures are named in the For base list, never in files.

Size: ~30k tokens.
Covers: imaginary
Read first: spec imaginary_item
Files: mods/openblocks/content/items/imaginary.json, mods/openblocks/content/models/item/imaginary_pencil.json, mods/openblocks/content/models/item/imaginary_crayon.json

## Comments

### 2026-12-30T12:07:33Z · @content-author

[content-author] done: The pencil and the crayon as one item with tinted layers and eight mode overlays, stack size 1.
Files: mods/openblocks/content/assets/openblocks/items/imaginary.json, mods/openblocks/content/assets/openblocks/models/item/pencil.json, mods/openblocks/content/assets/openblocks/models/item/crayon.json, mods/openblocks/content/assets/openblocks/models/item/, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: played in img3 and img22. PICTURES looked at, img2 and img13: pencil and red and blue crayon in slots with their overlays, the pencil in the hand, the names Magic Pencil and Magic Crayon. The language lines misc.color and misc.uses became %s because the game cannot format %06X and %.2f; the code formats them. Four of the eight overlays were in the pictures (modes 0, 1, 6 and 7). My own picture scenario is reported failed only because its check takes 32 magenta pixels for a missing texture; they are in the technicolor glasses' own icon beside it. DEFERRED: none. A PERSON: the crayon in the hand (only the pencil was photographed there).

## Resolution

### 2026-12-30T12:07:33Z · @conductor

The pencil and the crayon as one item with tinted layers and eight mode overlays, stack size 1.
