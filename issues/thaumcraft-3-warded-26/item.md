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

# thaumrust_3: warded stones must not require a tool (requires_tool false in their 16 block JSON files)

content/data/thaumrust_3/horizon/block/black_warded_stone.json has "requires_tool": true and no warded stone is in the mineable/pickaxe tag; I opened only the black one, check the other 15. BlockWarded#canHarvestBlock (BlockWarded.java:33-35) always returns true, so with allow_warded_stone off a stone broken by hand or with any tool drops itself. As it is, probably nothing makes it drop (not tried in the game). warded_glass.json already has false. Content files belong to the content-author.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-content-loose-4.
