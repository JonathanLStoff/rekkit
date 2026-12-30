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

# thaumrust_3: warded stones have no tint in the world

The shared model thaumrust_3:block/warded_stone uses tintindex 0, but FIXED in mods/thaumrust_3/src/block_tints.rs has no *_warded_stone entry (part 1's colours included), and no other tint source for them was found, so placed blocks would all draw the untinted sprite. Add an entry per colour, equal to the tints in items/<colour>_warded_stone.json: cyan 0xFF287697, light_gray 0xFFA0A0A0, gray 0xFF434343, pink 0xFFD88198, lime 0xFF41CD34, and the other eleven.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
