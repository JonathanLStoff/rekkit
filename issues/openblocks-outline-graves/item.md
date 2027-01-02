---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: grave's right-click shovel test is a tool class, not an item tag

The outline's grave attribute says 'right click with a shovel (item tag minecraft:shovels)'. The Java at TileEntityGrave.java:157 tests held.getItem().getToolClasses(held).contains("shovel"), a tool class, not a tag. Vanilla shovels match both, so the port can keep the tool class; the wording should say so.

## Resolution

### 2026-12-30T01:53:02Z · @conductor

Declined: the original's tool class "shovel" is a Forge idea the engine does not have; the item tag minecraft:shovels is the port's form of it, chosen in the outline, and holds every vanilla shovel.
