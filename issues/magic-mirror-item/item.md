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

# magic_mirror: item rarity uncommon

The contract says uncommon. No block JSON in the mods sets a rarity for its own item; I did not find a content field for it. Set it natively, or try item:false with block_item naming an item JSON.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-a.
