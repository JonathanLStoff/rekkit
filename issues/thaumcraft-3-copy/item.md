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

# thaumrust_3: copy the angry zombie skins into textures/entity

The layer draws thaumrust_3:entity/bzombie and entity/bzombievil, and the template's body is hidden, so without them both zombies are invisible. Sources: assets/decompiled/Thaumcraft/thaumcraft/resources/bzombie.png and bzombievil.png (64x64). textures/entity held only the villager folder when I looked, so entity/frostshard for the frost shard was missing too.

## Resolution

### 2026-12-28T05:16:41Z · @conductor

Now one ticket: tc3-tex-entities.
