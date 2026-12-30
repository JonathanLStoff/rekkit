---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: melee fan shots of the simple spells fly 600 ticks instead of 2 or 3

Known shortcut on run() in mods/blood_magic/hooks/src/glue/simple.rs: projectile::throw takes no life, so a melee cast reaches as far as a ranged one.
