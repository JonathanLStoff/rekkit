---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: asset-map.json does not resolve soulshards-b.png and soulshards-i.png

contract-check reports 'no soulshards-b.png in the archives of asset-map.json' for all six soul_forge faces and the same for soulshards-i.png on five item icons, so no texture can be compared with the original. May be settled by blocks-textures and the item textures ticket.

## Comments

### 2026-12-28T17:21:20Z · @conductor

Covered by the tickets items-textures and blocks-textures; contract-check is run again when they are in.
