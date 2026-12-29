---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: spell/impact module broken for clippy

src/spell/impact/earth_melee.rs, fire_melee.rs and ice_melee.rs import super::centre, cells_round, melee_hits that impact/mod.rs does not export, and earth_self::smash is private. Not owned by the flask ticket.
