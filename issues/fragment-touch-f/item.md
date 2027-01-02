---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# fragment: touch (f(entity) collision) approximated by any non-item body in the fragment's box each tick

the original calls f(entity) from the collision with an entity; the box test is the nearest equivalent without a collision hook; confirm explosive fragments explode when a body walks into a stuck one.
