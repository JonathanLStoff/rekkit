---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# horizon: no falling-entity physics for a meteor body and no EntityMeteor class

The port flies a display moved down 1 block per tick and tests strikes by hand. The Java EntityMeteor collides with boxes and entities; a native falling body would match it better.
