---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# horizon: mod_api ServerHost lacks player_may_build, player_may_interact, living_max_health, entity_tick_count, living_player, player_food, player_set_food_level

acts.rs calls these and the checkout does not have them; the hooks crate does not compile.
