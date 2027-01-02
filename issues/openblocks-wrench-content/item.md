---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-wrench-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-wrench-contract', '@openblocks-wrench-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: wrench: content (item file, recipe, model)

Item file (max stack 1, held full 3D, creative tab), recipe iii / iii with ingotIron. Done: make contract-check clean for wrench at the content level.

Size: ~40k tokens.
Covers: wrench
Read first: spec wrench
Files: mods/openblocks/content/items/wrench.json, mods/openblocks/content/recipes/wrench.json, mods/openblocks/content/models/item/wrench.json

## Comments

### 2026-12-30T07:17:29Z · @content-author

[content-author] partial: Wrench data written; its icon in a chest matches the original's. Partial only because the token budget ended the run: nothing known is left in the files.
Files: mods/openblocks/content/data/openblocks/horizon/item/wrench.json, mods/openblocks/content/data/openblocks/recipe/wrench.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/items/wrench.json, mods/openblocks/content/assets/openblocks/models/item/wrench.json
The model's parent is minecraft:item/handheld, for the original's 'held full 3D'. TEST: 'wrench stacks one per slot' passes; make check-mods passes. The wrench in the hand was not looked at. LEFT: nothing known.

### 2026-12-30T07:17:29Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Data files done and the recipe equals Config.java 833-835. Vanilla iron bars take the same pattern: own ticket for the user's decision.
