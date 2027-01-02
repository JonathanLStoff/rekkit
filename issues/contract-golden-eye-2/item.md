---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract golden_eye: scenarios give an eye with damage 100 by command, which the game refuses

"Item stack damage 100 was equal to or greater than maximum: 100". Crafted and thrown eyes with damage 100 work. The "ee3 fix" scenarios give 99 and wear it out with item modify {type:"minecraft:set_damage",damage:0.0}.

## Resolution

### 2026-12-31T02:49:23Z · @conductor

Corrected in 3414e5ed9: no scenario gives an eye with damage 100 by command any more (searched all contract files).
