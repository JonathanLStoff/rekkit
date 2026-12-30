---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: holy blast ring starts at the eyes, not half the body's height

SpellHolyBlast.onDefensiveRightClick launches its twenty shots from posY + height / 2; projectile::fly always starts at the eyes (1.62), about 0.7 block too high.
