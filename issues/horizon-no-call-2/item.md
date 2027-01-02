---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: no call tells whether an entity can be hit (Entity.isPickable)

The original's wands hit everything with canBeCollidedWith. mod_api can only set pickable for a declared general entity, not read it, so attack_wands.rs lists the vanilla things without life by name (hittable); such entities of other mods are not hit.
