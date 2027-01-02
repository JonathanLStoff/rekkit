---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: drop the unused log and leaf slices from asset-map.json

mods/thaumrust_3/asset-map.json still lists greatwood_log.png, silverwood_log.png, greatwood_leaves.png and silverwood_leaves.png (lines 21, 57, 93, 111), so slicing again may bring the deleted files back. obsidian_tile.png (line 183) is the same kind of unused twin of obsidian_tile_all.png; its file was left alone.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-loose-7.
