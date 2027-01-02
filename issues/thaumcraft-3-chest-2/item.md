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

# thaumrust_3: a chest lid stays up when the golem holding it open dies or unloads

The lid is shut by the golem's own tick, 5 ticks after it used the chest. If the golem leaves the level in those ticks, lid::left only forgets it and sends no block event, so clients keep the lid up until someone next uses the chest. It was so before this ticket. Found by reading, not seen in play. lid::left could send the event for the chests it forgets.

## Resolution

### 2026-12-28T20:24:18Z · @conductor

Now in ticket tc3-loose-3.
