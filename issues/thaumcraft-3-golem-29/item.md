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

# thaumrust_3: a golem closing a chest shuts the lid for a player who has it open

gather.rs move_lid sends the chest's block event with 1 and then 0 viewers, as I found no engine call for the real number of viewers (searched by name only). Looks only: the player's screen is not touched. Not seen in play.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-golem-loose.
