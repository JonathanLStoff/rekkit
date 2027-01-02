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

# thaumrust_3: the warded stones have no block tint in the world

Their model has tintindex 0 on every face, but FIXED in src/block_tints.rs:15 lists none of the 16 stones, and no other registration was seen, so placed stones would lack their colour while the items have it. Add the 16 with the values of their item definitions (for example yellow 0xFFDECF2A, light_blue 0xFF6689D3, magenta 0xFFC354CD, orange 0xFFEB8844, white 0xFFF0F0F0); the existing test there compares them with the items.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
