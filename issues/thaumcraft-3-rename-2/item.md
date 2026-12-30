---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: rename recipe id arcane_wood_block_from_planks to _from_logs in book.rs and the file together

src/research/book.rs:318 names it and is outside the content-author's paths. The recipe takes logs. Rename recipe/arcane/blocks/arcane_wood_block_from_planks.json in the same change.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-content-loose-3.
