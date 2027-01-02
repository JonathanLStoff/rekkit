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

# thaumrust_3: rename recipe id arcane_wood_block_from_planks to say logs

src/research/book.rs:305 calls the ARCWOOD1 recipe arcane_wood_block_from_planks, but Config:852 takes nine logs (amq.M; planks are amq.A). The file has the name the book needs, so nothing breaks; renaming needs both changed together.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-recipes-rest.
