---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-projector-recipe-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-projector-contract', '@openblocks-projector-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: projector: the mirrored recipe (content)

The second of the projector's two shaped recipes: lrg / iri / srs (the mirror of the first, grl / iri / srs; s any stone slab, r c:dusts/redstone, g c:dusts/glowstone, i c:ingots/iron, l c:gems/lapis), result one projector. Done: the file exists and make contract-check is clean for projector.

Size: ~15k tokens.
Covers: projector
Read first: spec projector (block, two shaped recipes, `Config.java:583-596`)
Files: mods/openblocks/content/recipes/projector_mirrored.json

## Comments

### 2026-12-30T22:42:23Z · @content-author

[content-author] partial: INTERIM, work goes on: The second recipe is written; not crafted in a game yet.
Files: mods/openblocks/content/data/openblocks/recipe/projector_mirrored.json
INTERIM report, written while build 1 waits for the engine lock; it will be replaced. TEST: cargo test (filter maps) 64 passed; hooks cargo check passes. NOT DONE: clippy, any game run. The source still holds temporary checksum logging (lines marked ZZ in hooks/src/maps/data.rs and builder.rs) that must go before a commit.

## Resolution

### 2026-12-30T23:29:49Z · @conductor

mj1 and mj7: the mirrored recipe makes a projector.
