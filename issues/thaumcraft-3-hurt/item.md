---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hurt golems probably show no cracks

render.rs make_cracks asks texture_sprites for entity/golem_damage, but that call reads the block sprite arrays (block_sprites.rs:119), which likely lack an entity sheet. Give the sheet a place in the arrays or read its pixels another way, then look at a hurt golem in the game.

## Resolution

### 2026-12-28T19:27:09Z · @conductor

Now part of tc3-golem-loose-2.
