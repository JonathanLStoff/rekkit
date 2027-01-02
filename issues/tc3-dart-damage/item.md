---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a golem's darts always hit with the default damage

# thaumrust_3: a golem's darts always hit with the default damage

Seen in the game (2026-12-29): `/summon thaumrust_3:golem_dart … {Motion:[0,0,1.5],damage:3.9d}` takes 3 health, as the default 2.0 does, not 6. `darts.rs` hands the golem's `dart_damage()` over as the key `damage` of the summoned entity's data and reads it back in `tick` with `entity.nbt(host)`; the engine drops the keys it does not know, so `made_with` always falls back to `DEFAULT_DAMAGE`. It went unseen because an iron guardian without a Strength core has just that damage (5 * 0.4 = 2.0).

Wanted: `shoot` keeps the damage in the dart's own attachment (`FLIGHT`) as soon as `host.summon` has given the id, so that the first tick finds it; the same for whatever else is handed over by a key the engine drops. It must still be there after the chunk is saved and loaded. If the engine's `tick` may come before the attachment is set (it should not within one call), handle that too.
Look for the same mistake elsewhere: every `host.summon` in `hooks/src/glue/` whose data has keys of our own that are read back with `entity.nbt`. Fix those in the same way if they are in `glue/entities/`; report others.

Acceptance: a unit test that a dart shot by a guardian with a Strength core keeps that core's damage; `make agent-gate MOD=thaumrust_3` passes. The conductor plays a guardian with a Strength core against a husk.

owns: mods/thaumrust_3/hooks/src/glue/entities/

## Comments

### 2026-12-29T06:22:08Z · @hook-engineer

[hook-engineer] done: A guardian's dart now keeps its damage in its own attachment (FLIGHT), set by shoot right after the summon; not yet played in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs
STATUS: done
HOOKS: general_entity_tick (iron guardian) -> shoot -> summons the dart with Motion only, then sets FLIGHT with dart_damage(); if the dart had already ticked, the rest of its state is kept. entity_tick_pre -> tick -> reads FLIGHT only, else the default 2.0; the read of the entity's own data is gone. FLIGHT has a codec, and the unit test checks that the damage survives its save and load; a real chunk reload was not tried.
TEST: a_dart_keeps_the_damage_of_the_guardians_core (passes).
FOR THE CONDUCTOR'S PLAY TEST: the ticket's numbers are off. A guardian without a Strength core has dart damage 4 * 0.4 = 1.6, not 2.0; with one 6 * 0.4 = 2.4. A hit is ceil(speed * damage), so at speed 1.6 the Strength core gives 4, the same as the old default 2.0 gave, and the plain guardian gives 3 where it gave 4 before. So a Strength guardian alone may not show the fix at close range: compare it with a plain one. (Armour of the husk lowers what it loses.) A dart made by /summon with a damage key still hits with 2.0: the engine drops the key before the mod sees it, so repeating the ticket's /summon does not test this fix.
OTHER SUMMONS (all host.summon calls under hooks/src): falling_goo and infernal_furnace's blaze pass no data; projectiles.rs (alumentum, frost shard) passes Motion only, and the shard's damage is always 1.0; special_items.rs passes its own keys but sets HELD right after the summon, so it is right already. infernal_furnace's experience orb was not opened beyond the call; its data is read by the engine, not by us. firebat.rs and wisp.rs read their own keys with entity.nbt on joining but fall back to their attachments, and no host.summon of ours makes them with such keys.
GAPS: none needed for this ticket
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T06:22:08Z · @conductor

A guardian's dart now keeps its damage in its own attachment (FLIGHT), set by shoot right after the summon; not yet played in the game.
