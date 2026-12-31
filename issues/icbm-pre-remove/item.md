---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: pre_remove_side_effects cannot see the dimension of the removed radar

The hook gets only a LevelRandomHost and the event (pos, entity, drops). The radar's dimension is taken from its kept station record, so a radar removed before its first scan leaves its cells. A dimension on the event would remove that gap.
