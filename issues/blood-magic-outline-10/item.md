---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: elementals attack any living thing nearby, not only players

EntityElemental:149-190 and 364-407 use the closest living entity whatever the aggro flag; no task sets an attack target, so the 7/6 melee never runs.
