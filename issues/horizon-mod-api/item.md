---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# horizon: mod_api ServerHost lacks player_may_build, player_may_interact, living_max_health, entity_tick_count, living_player, player_food, player_set_food_level

mods/blood_magic/hooks/src/glue/acts.rs calls these (lines 128, 129, 153, 164, 390, 393, 397) and the horizon-mod-api checkout has no such methods (compile error E0599), so the blood_magic hooks crate does not build. Either the methods exist under other names in this Horizon version or the engine needs them. Owner of acts.rs must confirm the names; the engine gap is the report.
