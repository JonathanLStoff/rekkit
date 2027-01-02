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

# thaumrust_3: a golem forgets an Owner given as a UUID

mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs (not mine): take_over reads Owner only as a string, so after `data modify entity .. Owner set value [I;0,0,0,1]` look() keeps the old owner and show_keys writes its name back over the ints at the next tick. The scenario 'an iron guardian takes nothing from a stranger and says why, and takes the hat from its owner' waits 2 ticks and then clicks, so the guardian is its placer's again and does not refuse. Fix: in look(), turn a four-int Owner into the name of the online player with that UUID, else into the UUID's text (no player has such a name); owner_rules then refuses by the string.

## Resolution

### 2026-12-28T19:27:09Z · @conductor

Now part of tc3-golem-loose-2.
