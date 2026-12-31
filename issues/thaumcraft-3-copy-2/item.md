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

# thaumrust_3: copy firebat.png, bzombie.png and bzombievil.png to textures/entity

The firebat draws thaumrust_3:entity/firebat and the zombies entity/bzombie and entity/bzombievil, but asset-map.json does not name firebat or bzombie and content/assets/thaumrust_3/textures/entity only has villager/. Without the skin the model is not drawn. The originals are in thaumcraft/resources.

## Resolution

### 2026-12-28T05:16:41Z · @conductor

Now one ticket: tc3-tex-entities.
