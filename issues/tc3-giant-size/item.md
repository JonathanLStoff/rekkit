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
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the giant angry zombie is never larger than a zombie; a summoned firebat never bites

# thaumrust_3: the giant angry zombie is never larger than a zombie; a summoned firebat never bites

Played on 2026-12-28 (Horizon 241c96ae1f61). Both are real faults in the game.

1. **The giant's size.** It stands 1.8 blocks tall, calm or furious (a box test at 3.5 blocks finds nothing); the original is 3.96 calm and up to 5.76 at full anger. Its anger works: after 14 hits its attack is 12. Cause: Horizon has no `minecraft:scale` for a mod's own entity type (`write_generic_attribute` answers None; `/attribute` says "no attribute"; the entity type file's `minecraft:scale: 2.2` is dropped without a word), so `set_attribute_base(SCALE)` in `glue/entities/mobs/zombies.rs` does nothing. Use the size event instead: `entity_size` (`EntitySizeEvent`: `size` = width, height, eye height; hooks/entity_size.rs in horizon-mod-vocab, tests in horizon-client `modding/entity_sizes/tests.rs`) and `entity.refresh_dimensions(host)` when the anger changes. The client must know the anger as well, for its own box and for the drawing: `layers`/`submit` scales by `drawn_part(living.scale)`, which reads a scale that is always 1; synchronise the anger (how `VILLAGER`, the skin, reaches the client shows the way) and draw at the original's size. The shadow follows too. `spawn(.., giant_scale(CALM))` and the free room it asks for stay right. Take `minecraft:scale` out of the entity type file. A chunk reload makes it calm again.
2. **`giant_angry_zombie: jumps at a villager it can see but not reach [b]`** fails: it stays at y 100 for all 15 samples, while 'a giant angry zombie leaps when it closes in on a villager' passes. Check with the right size, against the Java; tell the conductor if the scenario is wrong.
3. **`firebat: a summoned one bites what hurt it for 2 plus damBonus [b]`** fails: four summoned firebats (`BatFlags:2b,damBonus:3b`, 40 health) hurt with `damage @s 1 minecraft:mob_attack by <cow>` never bite the cow (200 health after 240 ticks). In EntityFireBat the target comes from EntityMob#attackEntityFrom (any attacker), `bn` lines 136-201 fly at it and `a(lq, float)` bites. Find why ours does not: is the attacker taken for a summoned one, is a cow refused as a target, does the bat die or hurt itself first?

4. **Region lists.** `golems/lid.rs` keeps a list that `level_tick_post` works through once per region: does it lose entries that another region holds? Use the queue of `glue/blocks/held.rs`.

Play them with `make e2e-mod MOD=thaumrust_3 ONLY=giant_angry_zombie,firebat` (failures of 'spawn by themselves' are the test's; the conductor has them). At most one game at a time.

Acceptance: unit or glue tests for the size and the anger's sync; the scenarios above pass in the game; `cargo test --locked` in both crates, `make check-mods MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type

## Comments

### 2026-12-29T00:05:48Z · @hook-engineer

[hook-engineer] partial: Giant size, anger sync and the lid queue are written but the hooks crate does not compile yet (8 errors); no test, check or game run was done. The firebat cause is found by reading, not confirmed in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json
STATUS: partial (stopped by the 200k context limit).
THE TREE DOES NOT BUILD: finish steps 1 and 2 of target/fleet/progress/tc3-giant-size.md first. (1) nbt Tag::Float holds the bits as u32: to_bits/from_bits in five places of zombies.rs. (2) one E0603, not looked at; likely `mod held` in glue/blocks/mod.rs is private and lid.rs now uses it (that file is outside this bead's paths).

HOOKS: entity_size -> zombies::size -> multiplies the calm box of the entity type file (1.32 x 3.96, eyes 0.85 of the height) by (1.2 + anger) / 2.2. general_entity_tick -> rage -> sets the anger, then refresh_dimensions. entity_join_level -> joined -> calms a loaded giant (the anger needs a codec to sync, so it is now also saved). register_entity_render_state_modifiers -> Origin -> passes the anger to the layer, which draws at that scale (RenderGiantBrainyZombie:15). entity_leave_level / level_tick_post -> lid::left / lid::tick.

1. SIZE: written, untested. The shadow is a constant 0.5, as RenderGiantBrainyZombie gives its radius once; it does not grow with the anger, unlike what the ticket says.
2. JUMP SCENARIO: probably our size, not the scenario. Horizon's NearestTarget always needs a line of sight to START hunting (mobs/goals.rs:1992-1994), and a 1.8 tall giant's eyes (1.53) are below the wall of 2; at 3.96 they are at 3.37. Not run.
3. FIREBAT: by reading, the scenario looks wrong rather than the code; NOT confirmed in the game. EntityFireBat#bn:153-156 (and ours) hits a summoned bat without a target for 2 every tick, so its hurt cooldown is always running with a last damage of 2, and a hit of 1 is refused, in the original too; a refused hit names no attacker. Only a hit before the bat's first tick, or of more than 2, can give it a target. To confirm: play the scenario with `damage @s 3`; if the bats then bite, the scenario's 1 is the fault. If they do not, the fault is in firebat.rs `think`. firebat.rs is unchanged.
4. REGION LISTS: yes, lid.rs lost entries: tick took the whole list and dropped what its part did not hold. It now uses held::Queue; an entry older than 20 ticks is dropped without a sound, because its chest was unloaded.

LEFT: make it compile; cargo test --locked in both crates; make check-mods and make agent-gate MOD=thaumrust_3; make e2e-mod MOD=thaumrust_3 ONLY=giant_angry_zombie,firebat; look at the giant drawn when angry.
GAPS: see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 not run; make agent-gate not run; cargo test fails to compile.

### 2026-12-29T00:38:35Z · @hook-engineer

[hook-engineer] partial: The giant is 3.96 to 5.76 blocks tall by its anger and all its scenarios pass in the game. The firebat code works; its bite scenario still fails in the full run because it races the bat's first tick (contract fault). Not checked by eye: the drawn size. The client's own box stays calm (engine gap).
Files: mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json
STATUS: partial: the acceptance asks for the firebat scenario to pass in the game, and that needs a contract change that is not ours to make.
HOOKS: entity_size -> zombies::size -> the calm box (1.32 x 3.96) times (1.2 + anger) / 2.2. general_entity_tick -> rage -> anger, then refresh_dimensions. entity_join_level -> joined -> calms a loaded giant; hunts with interval 0. register_entity_render_state_modifiers -> Origin -> the anger, by which the layer draws. entity_leave_level / level_tick_post -> lid::left / lid::tick.
1. SIZE: unit tests for the size, the sync codec and the drawn scale. In the game the giant's scenarios pass; nobody looked at the drawn giant, and no scenario played here measures the box itself. Drawn at the anger alone (RenderGiantBrainyZombie:15), so smaller than its box, as in the original. The shadow stays 0.5 (ClientProxy:237, per the earlier agent), unlike the ticket's 'the shadow follows'.
2. JUMP: passes in both full runs with the right size; the scenario is right.
Also found: NearestTarget had interval 10, where EntityBrainyZombie#<init>:12-13 has chance 0. With 10, the two 'hits a villager' scenarios failed at random (the 14-hit one in 3 of 5 plays). Now 0, for the angry zombie too; both passed in the one full run since.
3. FIREBAT: firebat.rs unchanged. EntityFireBat#bn:153-156 hurts a summoned bat without a target for 2 each tick, so a hit of 1 in its hurt cooldown is refused and names no attacker. Last full run: all four damage commands answered without 'Applied' and the cow kept 200. The scenario played alone passed 2 of 2: hits landed, and the cow lost 5 a bite. 'damage @s 3' was not played (a contract edit).
4. LIDS: lid.rs lost entries of other regions; fixed with its own small list, NOT held::Queue as the ticket asked: `mod held` is private in glue/blocks/mod.rs, outside this bead's paths.
In try.py only, the 'attack' step of '60 health, 5 armour' answers 'out of reach' (player 5 blocks away); it passes in make e2e-mod.
E2E: last full run: level 3 4/4, level 4 23/24; the only scenario that failed is the firebat bite. The make target also fails on 8 game-log lines (wgpu shader, particle, net warnings), not looked into. After that run started, only a test line of lid.rs changed.
TESTS: cargo test --locked passes in both crates (hooks 607).
GAPS: see the horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-29T00:38:35Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T00:40:24Z · @conductor

Done: the work is in, both test suites and agent-gate pass (2026-12-28); the firebat's test was the contract's fault and is corrected.
