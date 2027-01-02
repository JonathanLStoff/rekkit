---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# Outline: ritual_stone drops the blank stone, not 'its meta kept'

RitualStone#func_149692_a (damageDropped) returns 0. The loot table already drops the plain stone; planning's blocks outline is wrong.
