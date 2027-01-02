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

# thaumrust_3: models and item json for the pumping arcane bellows item

The renderer thaumrust_3:arcane_bellows (render_devices.rs) is registered but unused. Split models/block/arcane_bellows.json, same textures and coordinates, into models/item/arcane_bellows_still.json (middle_plank and nozzle), models/item/arcane_bellows_plank.json (top_plank only, y 0 to 2; it is drawn twice) and models/item/arcane_bellows_bag.json (bag). Then make items/arcane_bellows.json {"model":{"type":"minecraft:special","base":"thaumrust_3:block/arcane_bellows","model":{"type":"thaumrust_3:arcane_bellows"}}}, as items/jar_of_essentia.json does. Add the models before or together with the item json: a missing model makes the item draw as the missing model. Then look at it in the game.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
