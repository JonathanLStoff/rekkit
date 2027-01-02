---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a golem's Iron Plating and Visor give it no armour in the game

# thaumrust_3: a golem's Iron Plating and Visor give it no armour in the game

Measured in the game: an iron golem guardian loses 8.8 of a 10 point `minecraft:mob_attack` hit (armour 8, vanilla's formula), and still 8.8 with Iron Plating on, where armour 12 should leave it at 7.2 (Visor, armour 9: 8.4). `glue/entities/golems/body.rs` `set_attributes` sets `minecraft:armor`, but the engine keeps the armour of the entity_type file: `/attribute <golem> minecraft:armor get` answers "has no attribute Armor" for our mobs, so `set_attribute_base` changes nothing (issue horizon-mob-armour). max_health, movement_speed and attack_damage do work.

Do: give a golem the armour of `state.armor()` where a hit is dealt: a damage hook that runs for our golems only, and only for damage that armour lowers (not falls, fire ticks, drowning, magic, void, /kill). Vanilla's formula, toughness 0: lost = hit * (1 - clamp(armour - hit / 2, armour / 5, 20) / 25). Either the hook sees the hit after the engine's own armour and corrects it from the file's armour to state.armor(), or it changes the hit before it; the result is what counts. Take the useless armour line out of set_attributes. Check with /attribute's sibling cases whether any other of our mobs changes its armour while it lives (grep "minecraft:armor" in hooks/src) and do the same for those.

owns: mods/thaumrust_3/hooks/src/glue/entities/golems/, mods/thaumrust_3/hooks/src/lib.rs (the hook's one call only)

Acceptance: unit tests of the formula (10 at armour 8, 9, 12, 13 leaves 8.8, 8.4, 7.2, 6.8 lost); in the game a 10 point mob_attack takes 7.2 from a guardian with Iron Plating and 8.8 without; make agent-gate MOD=thaumrust_3; make check-mods MOD=thaumrust_3. The contract's scenarios that ask `/attribute ... minecraft:armor` of a golem are being changed to hits: leave them.

## Comments

### 2026-12-29T04:36:47Z · @hook-engineer

[hook-engineer] done: A guardian's Iron Plating and Visor now lower hits: in the game a 10 point mob_attack costs 8.8 bare, 8.4 with Visor, 7.2 with Iron Plating, 6.8 with both. Some other guardian scenarios failed in the same runs (follow_ups).
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done
HOOKS: living_incoming_damage -> golems::hurt (now also given the level) -> for our golems only, reads the golem's saved state and adds Reduction::Armor modifiers that turn what the entity_type file's armour (8) took into what state.armor() takes. The engine skips them for damage that bypasses armour. Breach on the weapon is counted. lib.rs: only the argument of the existing call changed.
Why not living_damage_pre: the engine adds what Pre changes to lastHurt, so a repeat of the same hit inside the damage cooldown would hurt again. Instead the hook remembers the last landed hit (10 tick window, by the golem's own ticks) and its correction is right for both a fresh hit and the remainder of a stronger one inside the cooldown. Known limits: near the point where the file's armour takes the same off both amounts, only the fresh hit is exact; a hit cancelled by another mod after ours is remembered as landed.
The useless minecraft:armor line is out of set_attributes. No other mob of ours changes its armour while it lives (that line was the only place in hooks/src that set it; the zombies' 5 is fixed in their files).
Tests: the formula (8.8, 8.4, 7.2, 6.8), Breach, the cooldown, the last landed hit, and file armour against the entity_type JSON.
In the game: e2e_harness --only iron_golem_guardian and --only golem_iron_plating,golem_visor,iron_golem_guardian_entity; every 10 point hit measured gave one of the expected values. Both runs ended in FAIL because of other steps, listed as follow_ups. They were not run without this change, so whether they are older is not proven. Logs: tmp/qa/golemarmour.log, tmp/qa/golemarmour2.log.
Not tried in the game: a hit inside the cooldown, Breach, and damage that bypasses armour.
GAPS: horizon-mob-armour (already filed). If the engine starts to honour the armour attribute, this still works while nothing sets it.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T04:36:47Z · @conductor

A guardian's Iron Plating and Visor now lower hits: in the game a 10 point mob_attack costs 8.8 bare, 8.4 with Visor, 7.2 with Iron Plating, 6.8 with both. Some other guardian scenarios failed in the
