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

# thaumrust_3: add the marker colours to block_tints::FIXED

mods/thaumrust_3/src/block_tints.rs FIXED has no *_marker entry, and I found no other marker tint in src, so a placed marker's tintindex 0 overlay would have no colour (the items are tinted in their definitions). Needs one ARGB colour each from BlockMarkerItem.colors, for all 16 markers: pink FFD88198, gray FF434343, light_gray FFA0A0A0, cyan FF287697, purple FF7B2FBE. The unit test there reads items/<name>.json, so add blue, brown, green, red and black once their item tints exist (markers 3 of 3).

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
