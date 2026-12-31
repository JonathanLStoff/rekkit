---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: minecraft:scale of a mob does not seem to change its box on the server

Mob::model_scale (horizon-client/src/mobs/living.rs:476) reads extra.model_scale; the only write from the attribute I found is remote_attributes.rs:137, on a remote client. Found by reading, not tried in the game. Does not block us: the giant is sized by entity_size.
