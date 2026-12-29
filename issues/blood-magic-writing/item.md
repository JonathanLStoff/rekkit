---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: writing table tick calls alchemy::recipe::craft_tick

The table ticket must run the potion branches first, then decrement accelerationTime, then call find/craft_tick with network.syphon as the pay closure and the container callback; the Step result drives the stall (no error) and the progress reset.
