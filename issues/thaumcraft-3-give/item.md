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

# thaumrust_3: give the 16 placed markers their colours in block_tints.rs

block_tints::FIXED in mods/thaumrust_3/src/block_tints.rs has no marker, and no other Rust file names a marker tint. The model's colour layer has tintindex 0, so a placed marker is probably drawn untinted while its item is coloured. Add all 16 with BlockMarkerItem.colors (ARGB, for example blue 0xFF253192, brown 0xFF51301A, green 0xFF3B511A, red 0xFFB3312C, black 0xFF1E1B1B).

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-fixes-a.
