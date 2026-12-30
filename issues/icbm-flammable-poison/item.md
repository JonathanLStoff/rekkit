---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: flammable and poison spike mob faults are not explained by the code

Data keys match (Fire, active_effects); SetFireTicks and AddEffect reach the mob path (horizon mobs/ai.rs apply_entity_write). Need a game run that dumps the full pig NBT after a touch, with the pig standing still, to tell a scenario timing fault from a walk gap.
