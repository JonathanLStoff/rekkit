---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: short engine reference, part A

76 tickets of thaumrust_3 connect logic to the Horizon engine. The first cost 525k tokens, nearly all of it finding engine signatures. Write the short reference that spares the others this: one file per topic in `planning/mods/thaumrust_3.engine/` (yours alone), each at most 9,000 characters, so that a hook-engineer who reads one or two of them needs no engine source.
Each file: (1) for each thing a ticket needs to do, the exact call: trait and method or host function with its full signature as `mod_api` exports it, which side it runs on, what it returns, and the trap if there is one; (2) one short example of our own that is known to compile, or `file:line` of a ported mod's use of it (mods/rustpower_2, equivalent_rust_2, railcraft: read only); (3) what the engine cannot do and the way round it. Signatures are copied from the source, never from memory; what you could not confirm is marked UNCONFIRMED. No prose beyond that.
Sources: `horizon/crates/horizon-mod-vocab/src/` (hooks/, host/, parts/, world/, client/), `horizon/docs/modding/src/`, the skill `horizon-hooks`. Search for names, read the lines you need. Never edit horizon/ or any mod.
What the tickets do is in their titles: `make fleet-ready` does not show them all, the list is in `target/mound/hook_titles.txt`.
Done: every kind of work in that list that belongs to your topics has its call. Report: the files, and what is UNCONFIRMED.

**Your topics:** `blocks.md` (register blocks and their behaviour: use, placing, survival, breaking and drops, ticks, redstone, collision and shape, block entities: data, ticks, saving, sync to clients, containers and hopper sides), `items.md` (use on block, in air, on entities; hold and release; tooltips, wear, custom_data, mining speed and blocks broken, armor worn, creative tab), `entities.md` (entity types from JSON, per-tick code, removing and adding goals, projectiles, damage, drops, spawning, riding, owner and saved data, attachments). Answer in entities.md: inside `entity_tick_pre`, can a projectile be looked up and given a velocity, and how does the engine then move a thrown type (drag, gravity)?

## Comments

### 2026-12-28T04:43:25Z · @hook-engineer

[hook-engineer] partial: Signatures and traps gathered in the progress file; blocks.md, items.md and entities.md are not written yet (token budget reached).
STATUS: partial. HOOKS: none, reading task. CHECK: make check-mods and make agent-gate not run. LEFT: (1) write blocks.md, items.md, entities.md from target/fleet/progress/tc3-engine-api-a.md, each at most 9000 characters; (2) settle the 4 OPEN points there: whether entity_tick_pre reaches projectiles (engine sources disagree), thrown motion order in horizon-client items/potions.rs:2735-2830, Flow versus event.cancelled, spawn_entity kinds; (3) go over target/mound/hook_titles.txt for coverage; (4) run both checks. UNCONFIRMED: points 1 to 4, and general_entity_tick for thrown types.

### 2026-12-28T04:49:29Z · @hook-engineer

[hook-engineer] done: blocks.md, items.md and entities.md written (8266, 7101, 7990 characters); the 4 open points are settled from the engine source.
Files: planning/mods/thaumrust_3.engine/blocks.md, planning/mods/thaumrust_3.engine/items.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: none, reference only. SETTLED: entity_tick_pre reaches projectiles (entity_tick_listened must be set) and set_velocity there counts in the same tick's move; a thrown type moves by gravity 0.03, then drag 0.99 (0.8 in water), then the move; Flow::Cancel equals event.cancelled = true; SpawnBody::Thrown and any EntitySpawn.owner always answer None (use spawn_projectile_from_rotation or host.summon with Motion). These come from reading the source and our projectiles.rs, not from a run in the game. general_entity_tick does not run for thrown types. UNCONFIRMED (marked in the files): destroy_progress Some(0.0) as unbreakable; whether block entity data slots reach an open screen by themselves; acting_player inside inventory_tick; whether PlayerRef::destroy_block fires break_block again; whether a mob's goals are readable in entity_join_level. Coverage was checked against the ticket titles by eye, not ticket by ticket. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T04:49:29Z · @conductor

blocks.md, items.md and entities.md written (8266, 7101, 7990 characters); the 4 open points are settled from the engine source.
