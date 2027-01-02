---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-tasty_clay-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-tasty-clay', '@openblocks-tasty-clay-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: tasty_clay: content (item file, recipe, model)

Item file (food 1, saturation 0.1, not wolf food, texture yum_yum, unlocalized tasty_clay), recipe shapeless clay_ball + milk_bucket + brown dye yielding 2. Done: make contract-check clean for tasty_clay at the content level.

Size: ~40k tokens.
Covers: tasty_clay
Read first: spec tasty_clay
Files: mods/openblocks/content/items/tasty_clay.json, mods/openblocks/content/recipes/tasty_clay.json, mods/openblocks/content/models/item/tasty_clay.json

## Comments

### 2026-12-30T07:17:20Z · @content-author

[content-author] partial: Tasty clay data written; both recipe scenarios pass and the icon matches yum_yum. Partial only because the token budget ended the run: nothing known is left in the files.
Files: mods/openblocks/content/data/openblocks/horizon/item/tasty_clay.json, mods/openblocks/content/data/openblocks/recipe/tasty_clay.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/items/tasty_clay.json, mods/openblocks/content/assets/openblocks/models/item/tasty_clay.json
TEST: the recipe scenarios pass; make check-mods passes. LEFT: nothing known.

### 2026-12-30T07:17:20Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T07:39:20Z · @conductor

Recipe makes two, and nothing without the dye (ge1).
