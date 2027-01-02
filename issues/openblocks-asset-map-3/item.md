---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: asset-map.json lacks the xp shower's particle picture

content/assets/openblocks/textures/particle/xpjuice.png and its .mcmeta are exact copies of textures/block/xpjuicestill.png, because particle pictures must be in textures/particle. Add an entry like the one of xpjuicestill with "from": "assets/openblocks/textures/blocks/xpjuicestill.png" and "out": "content/assets/openblocks/textures/particle/xpjuice.png", and the same for the .mcmeta. The file belongs to the other agent, so I did not edit it.

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Both particle files are in asset-map.json.
