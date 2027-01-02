---
created: 2026-12-30
updated: 2026-12-31
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# horizon: a mob cannot ride a player on the server

entity_start_riding returns false for a player as vehicle (native_riding_preconditions in native_entity_riding.rs)

## Resolution

### 2026-12-31T14:26:11Z · @conductor

The port no longer needs it: the squid is seated by a packet of its own (enchant/pranks/mobs.rs), scenarios 'a named squid sits on the player's head ...' and its drawn one are in flim_flam.json. The engine still refuses a player as vehicle on the server.
