---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-5
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: decide whether fail.ogg ships, spec and ticket disagree

Spec 'Sound files' says all five files are copied with one event each, including the never-played fail; the ticket lists only drop, equip, fire and pickup. Four were shipped. Either correct the spec or add fail.ogg and its event.

## Resolution

### 2026-12-28T18:21:34Z · @conductor

All five sound files ship; fail and stop play silently, as in the original (decided on the epic).
