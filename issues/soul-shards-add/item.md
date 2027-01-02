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

# soul_shards: add the texture archives to asset-map.json

No asset-map.json mentions soul_shards, and contract-check cannot find soulshards-b.png (soul_cage, soul_forge) or soulshards-i.png (5 items), so their sprites cannot be checked. May belong to blocks-textures, which also has to supply textures/block/soul_cage.png.

## Comments

### 2026-12-28T17:21:22Z · @conductor

Covered by the tickets items-textures and blocks-textures; contract-check is run again when they are in.
