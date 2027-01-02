---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: check the height of node_placement scenario 'among 2700 new chunks an obsidian tile carries an obsidian totem [b]'

It looks for tiles at y 62 to 83 in the overworld. The notes of biome_info say the test world is superflat; its ground is then near y -61, and the totems stand there, outside the searched box. Not played, so confirm the world's type first.
