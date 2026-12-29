---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# Fix blood_magic clippy errors in src/spell/tool.rs (missing wind_tool::hit_offensive, ice_tool::summon_defensive, fire_tool::magma, wind_tool::collect, earth_tool::is_mundane, earth_tool::dig_area)

The stop hook runs cargo clippy on mods/blood_magic and fails with 16 unresolved-name errors in the port code, which the builder owns; the contract files do not touch it.
