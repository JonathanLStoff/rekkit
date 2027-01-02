---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-devnull-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-devnull-contract', '@openblocks-devnull-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: devnull: content (item file, recipe, model)

Item file (max stack 1, three icons devnull, devfull, devzerooverzero), recipe shapeless cobblestone + apple. Done: make contract-check clean for devnull at the content level.

Size: ~40k tokens.
Covers: devnull
Read first: spec devnull
Files: mods/openblocks/content/items/devnull.json, mods/openblocks/content/recipes/devnull.json, mods/openblocks/content/models/item/devnull.json

## Comments

### 2026-12-30T07:16:58Z · @content-author

[content-author] partial: /dev/null data written: item, recipe, menu, models, advancement and its texts. Seen in a slot, in the hand and on the ground. Partial only because the token budget ended the run: nothing known is left in the files.
Files: mods/openblocks/content/data/openblocks/horizon/item/devnull.json, mods/openblocks/content/data/openblocks/horizon/menu/devnull.json, mods/openblocks/content/data/openblocks/recipe/devnull.json, mods/openblocks/content/data/openblocks/advancement/stack_overflow.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/items/devnull.json, mods/openblocks/content/assets/openblocks/items/devnull_frame.json, mods/openblocks/content/assets/openblocks/items/devnull_overload.json, mods/openblocks/content/assets/openblocks/models/item/devnull.json, mods/openblocks/content/assets/openblocks/models/item/devnull_overload.json, mods/openblocks/content/assets/openblocks/models/item/devnull_box.json, mods/openblocks/content/assets/openblocks/lang/en_us.json
en_us.json: added the texts of the achievements stackOverflow and droppedBrick and of the statistic bricksDropped (the last two are for the brick key). The box shows its inner walls only, as the original's culling does. The advancement stands in a tree of its own with a stone background, which is my choice. TEST: registered and recipe scenarios pass; make check-mods passed before the last code change. LEFT: nothing known.

### 2026-12-30T07:16:59Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Recipe, three icons and max stack pass (gd1); the icons of nested ones in a chest pass (ge5).
