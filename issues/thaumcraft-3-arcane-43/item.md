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

# thaumrust_3: arcane levitator's top and bottom should not count as solid sides

BlockLifter#isBlockSolidOnSide:50-52 is false for up and down, so torches, dust and the like cannot stand on it. Our block has a full cube shape, so its faces are probably sturdy. A name search of horizon-mod-vocab showed no hook for a face's support; look for a key in the block JSON, else file it as a horizon gap.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-blocks-loose.
