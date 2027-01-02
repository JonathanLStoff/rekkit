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

# thaumrust_3 content: hide the still block models of the arcane bellows and the hungry chest in the world

render_devices.rs draws both blocks whole. Until "render_shape": "ENTITYBLOCK_ANIMATED" is added inside "properties" of content/data/thaumrust_3/horizon/block/arcane_bellows.json and hungry_chest.json, the still model is drawn as well: the bellows' full bag hides the pumping and a closed lid stays under the open one. The block model files must stay as they are, for the items and the break particles. The files are content, which this role does not own. After it, look at both blocks and at their break particles in the game.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
