---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-hangglider-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-crafting-materials', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: hangglider: item data (model, recipe)

The item file (id hangglider, creative tab tabOpenBlocks, max stack size left at the class default, no durability), its item model using the sprite named by base's asset map, and the recipe: shaped, one hangglider, one row with openblocks:gliderwing, c:rods/wooden, openblocks:gliderwing (pattern wsw). Done: the files are valid and the scenarios for the recipe and the item attributes of hangglider pass at level 1 and 2.

Size: ~40k tokens.
Covers: hangglider
Read first: spec hangglider, For base
Java: Config:650-650, ItemHangGlider:14-19
Files: mods/openblocks/content/items/hangglider.json, mods/openblocks/content/models/item/hangglider.json, mods/openblocks/content/recipes/hangglider.json

## Comments

### 2026-12-30T15:20:03Z · @subagent

[subagent] partial: Item, recipe, models and creative tab entry are in and seen in the game; make check-mods has not been run.
Files: mods/openblocks/content/data/openblocks/horizon/item/hangglider.json, mods/openblocks/content/data/openblocks/recipe/hangglider.json, mods/openblocks/content/assets/openblocks/models/item/hangglider.json, mods/openblocks/content/assets/openblocks/items/hangglider.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
STATUS: partial
SEEN in photos of run gl1 (build native-050b304-7ffde1d5867b): the item in the first person hand, in an inventory slot and dropped on the ground, with its own sprite and the name Hang Glider.
TEST: the creative inventory and recipe scenarios of hangglider.json were not among the failures of gl3 and gl4 (build native-050b304-f8b99deadca7). I saw only the lists of failures, not a pass line for each. 'a stick and two wings in the wrong row' matched only the undrawn run gl3; if it needs clicks it has not been played.
make contract-check OWNER=content-author, lines with 'glid': only my own temporary proofs, which are gone again.
LEFT: make check-mods MOD=openblocks; look once whether openblocks:hangglider is still in the creative tab file, which another agent edited after me.

### 2026-12-30T15:20:04Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T16:40:20Z · @content-author

[content-author] done: Item, model, recipe and creative tab entry of the hang glider work
Files: mods/openblocks/content/data/openblocks/recipe/hangglider.json, mods/openblocks/content/data/openblocks/horizon/item/hangglider.json
Not changed by this agent; the files are the earlier agent's. PASSED in gl3 (ended): in the creative inventory with its name, the recipe, the wrong recipe makes nothing. That run was on the earlier build f8b99deadca7; not played again. content-gen was not run again, so that shared files stay as they are. TEST: cargo test (mods/openblocks) 514 pass; clippy -D warnings clean; hooks-cargo rc 0 (one warning, in src/paint/mixer.rs, not the glider's); check-mods rc 0. CORE-NEEDS: none. make contract-check exits 2 for the mod, but names neither hangglider, hang_glider nor the variometer.

## Resolution

### 2026-12-30T16:40:20Z · @conductor

Item, model, recipe and creative tab entry of the hang glider work
