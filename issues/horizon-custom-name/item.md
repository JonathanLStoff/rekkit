---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: the custom name of a display is not sent to clients

entity_custom_name says a client reads it for displays; summoned with CustomName it reads None there. lan_entities.rs writes the name for mobs, stands and general rows only.
