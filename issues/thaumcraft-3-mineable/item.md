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

# thaumrust_3: mineable tags for warded stone, warded glass, arcane door (pickaxe) and arcane pressure plate (axe)

None is in content/data/minecraft/tags, so with allow_warded_stone off the client takes any tool for a bare hand and digs far slower than the server allows. Check BlockWoodenDevice's material for the plate first.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-content-loose-3.
