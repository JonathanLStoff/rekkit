---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels:
- step:8
- horizon
---

# horizon: /attribute cannot read a mod mob's armor

`/attribute <mob> minecraft:armor get` answers "Entity Angry Zombie has no attribute Armor" for a mod's entity type whose file sets `minecraft:armor: 5.0` (`attributes` in `horizon/entity_type/angry_zombie.json`). The armour itself works: an iron sword's 6 does 5.52. `max_health` and `movement_speed` of the same mob can be read. Seen on Horizon 241c96ae1f61; the answer comes from `generic_attribute` in `horizon-client/src/game/administration/commands/world_cmds.rs`. Only the command is affected; the mod's contract measures the damage instead.
