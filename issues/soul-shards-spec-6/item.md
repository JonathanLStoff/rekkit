---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-2-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards spec 3.3: the soul forge also refers to the soul crystal

3.3 says only the unregistered infuser refers to it, but BlockSoulForge:107-137 draws enchanting glyphs from crystals 2 blocks away. 'Soul forge glyphs' has it right; a builder reading only 3.3 would miss it.

## Comments

### 2026-12-28T16:37:42Z · @conductor

Done: spec 3.3 names the forge glyphs (3820ca8c).
