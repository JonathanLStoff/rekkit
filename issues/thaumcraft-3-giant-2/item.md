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

# thaumrust_3: the giant angry zombie's size and damage are probably never written

hooks/src/glue/entities/mobs/zombies.rs, rage() (about line 152) has the same test as the golems had: it writes the base only when attribute_base is Some. That read was None for the golems, which are mod mobs from the same zombie template. Not checked in the game for the giant. The fix would be is_none_or, as in golems/body.rs set_attributes.

## Resolution

### 2026-12-28T20:24:18Z · @conductor

Now in ticket tc3-loose-3.
