---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: cargo clippy -D warnings fails in mods/blood_magic/src/spell/impact/ (earth_melee.rs, f

blood_magic: cargo clippy -D warnings fails in mods/blood_magic/src/spell/impact/ (earth_melee.rs, fire_melee.rs, ice_melee.rs import super::centre, cells_round, melee_hits, which impact/mod.rs does not export; earth_melee.rs imports earth_self::smash, which is private). Not in acts.rs; owned by the spell owner. Not fixed here.
