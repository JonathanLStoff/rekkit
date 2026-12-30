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

# thaumrust_3: thaumrust_3: a thrown alumentum explodes inside the wall it hits, so a hard wall swallows the blast

# thaumrust_3: thaumrust_3: a thrown alumentum explodes inside the wall it hits, so a hard wall swallows the blast

The original's EntityAlumentum#a (java-show, lines 52-58) explodes at the entity's own position when the throwable's impact is called, and in 1.4.7 that is before the entity moves: the place where it stood at the start of the tick, in the air before the wall. Ours (mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, `impact`) takes `entity.position` in `projectile_impact`, and the engine has then already put it on the hit point.

Seen in the game (steps one tick at a time): z 1032.45 one tick before, then an obsidian wall whose face is at z = 1033.0; the glass directly above its path was not broken. The hit point is exactly on the block's border, so for walls on the south, the east and above, the blast begins in the wall's own cell: obsidian swallows it, stone nearly.

Do: explode where the alumentum was at the start of that tick (what entity_tick_pre sees, or the engine's own old position if the hooks give it; read which). Look for the same mistake in every other `projectile_impact` or impact-like place of the mod that uses a position for more than a sound, and fix it or say why it is right.

owns: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs

Acceptance: `alumentum flies on and explodes at the wall it hits, not where it was thrown` passes (make e2e-mod MOD=thaumrust_3 ONLY=alumentum_entity), the other alumentum scenarios still do, a unit test for the place of the blast, make agent-gate MOD=thaumrust_3.

## Comments

### 2026-12-29T02:21:21Z · @hook-engineer

[hook-engineer] done: A thrown alumentum now explodes where it was at the start of the tick (the engine's previous position), so a hard wall no longer swallows the blast.
Files: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs
STATUS: done
HOOKS: projectile_impact -> projectiles::impact -> explodes at EntityRef::previous_position (Entity.xo/yo/zo, the place at the start of the tick), through the new blast_place; falls back to event.at only if the engine gives none.
OTHER IMPACT PLACES: the frost shard, golem darts, falling goo, and magic/following items only cancel the engine's impact in projectile_impact and use no position there. The mod's only other explode call is the fire bat's (mobs/firebat.rs attack): a melee attack at its own position, not an impact, and it breaks no blocks (ExplosionInteraction::None). Nothing to change in either case.
TEST: unit test alumentum_explodes_in_the_air_before_the_wall passes. It covers the choice of place only; that the engine's previous position is the right one is shown by the e2e scenario.
E2E: make e2e-mod MOD=thaumrust_3 ONLY=alumentum_entity: before the change the 'flies on and explodes at the wall it hits' scenario failed (5/6); after it, 6/6 scenarios pass. The command still exits non-zero, with verdict HORIZON: 6 game-log warnings (a missing vanilla particle, wgpu @invariant shader warnings), which the harness classes as Horizon's own.
JAVA: not re-read. java-show DIR=thaumrust_3 found no decompiled folder of that name; the order of impact and move is taken from the ticket.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T02:21:21Z · @conductor

A thrown alumentum now explodes where it was at the start of the tick (the engine's previous position), so a hard wall no longer swallows the blast.
