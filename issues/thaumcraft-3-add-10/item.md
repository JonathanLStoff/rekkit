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

# thaumrust_3: add the marker colours to src/block_tints.rs

The marker model's colour layer has tintindex 0, but FIXED in mods/thaumrust_3/src/block_tints.rs has no marker, so a placed marker has no colour of its own (its item does). Add white 0xFFF0F0F0, orange 0xFFEB8844, magenta 0xFFC354CD, light_blue 0xFF6689D3, yellow 0xFFDECF2A, lime 0xFF41CD34 (BlockMarkerItem.colors), and the other ten when their item tints exist: the unit test there compares each block with its item.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
