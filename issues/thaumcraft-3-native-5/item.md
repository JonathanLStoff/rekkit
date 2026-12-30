---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the native code must make the fire and lightning wands held-use items

The item data has no use over time on purpose. An ItemPart for thaumrust_3:wand_of_fire and wand_of_lightning must answer use_duration = 50 and use_animation = Bow, with the work in on_use_tick, release_using and living_entity_use_item_finish (Java: ItemWandFire#c_:17-19, #b_:118-120). Without it holding right-click does nothing.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-wand-streams.
