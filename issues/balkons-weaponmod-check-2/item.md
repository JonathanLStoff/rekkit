---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# ferris_weaponry: check fast shots as a LAN guest sees them

The entity types send updates every 5 ticks as the original did, and the engine does not predict a mod's entity on a client. A pellet lives 5 ticks, so a guest may see it stand still or jump. Not tried; an update interval of 1 in entities/mod.rs would be the fix.
