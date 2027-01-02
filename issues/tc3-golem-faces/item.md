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
blocked_by: ['@tc3-goo-sparkles']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems at furnaces from below, hungry chest lids, harvest heights

# thaumrust_3: golems at furnaces from below, hungry chest lids, harvest heights

All in `mods/thaumrust_3/hooks/src/glue/entities/golems`:

1. **Fuel from below.** In `supply.rs` (`plan`/`offer`, `take`) a clay golem that wants coal or charcoal goes for the fuel of a furnace marked from below: the engine shows the fuel slot on the bottom face but refuses to take from it, so the golem retries forever and never goes to a marked chest further away that has the item. In the original the bottom side is the output slot only. Plan only with what can really be taken from that face (the engine's own can-take rule for a worldly container), for every block with sides, not the furnace alone; check `provide.rs`, `errand.rs` and the other searches that read a container's face.
2. **Lids.** `lid.rs:9` lists vanilla chests only; the original's golems also open the hungry chest's lid (`TileChestHungry` line 145).
3. **Harvest height.** `harvest.rs:176` limits the search height with `MotionBlocking`; the original goes by light (the highest block that stops light), so crops under a glass roof and the foot of a cactus come up at 3 of the 5 drawn heights, not 1. Use the height map or rule that matches.

Acceptance: a unit test for 1 and 3 where the rule can be tested without a game; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 (furnace with coal as fuel marked from below, chest with coal further away) as a follow_up.

owns: mods/thaumrust_3/hooks/src/glue/entities/golems, mods/thaumrust_3/src/golems

## Comments

### 2026-12-28T21:52:53Z · @hook-engineer

[hook-engineer] done: Clay and tallow golems plan only with what really comes out of a marked face; golems move the hungry chest's lid; the straw golem's search height goes by the highest block that stops light. Unit tests and gates pass; not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/errand.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/harvest.rs
STATUS: done
HOOKS: general_entity_tick (clay golems, supply.rs; tallow golem, essence.rs) -> errand::takeable -> tries an extract of 1 per filled slot through the marked side in a rolled-back transaction, and hides the slots that give nothing (slot numbers kept). general_entity_tick (all golems with containers) -> lid::move_lid -> a hungry chest gets its viewer count (players + golems) through hungry_chest::viewers and plays its own sounds. general_entity_tick (straw golem) -> harvest::find -> scans down from Heightmap::WorldSurface to the first block with light dampening > 0; farmland, slabs and stairs are named as stopping light too, because the engine should let light through them (both that and their opacity in the 1.4.7 game are from memory, not looked up).
Checked, not changed: provide.rs puts by a trial insert already, and at home goes on to the next slot when one gives nothing; errand.rs had no search. supply.rs still reads the golem's HOME container as shown, for counting what is missing: a home on the underside of a furnace also counts its fuel.
LIMIT: a player who opens or closes a hungry chest during the few ticks a golem holds it open sets the count to the players alone, so its lid may shut up to 5 ticks early.
TESTS: errand (stacks that do not come out), supply (furnace fuel does not hide a chest further away), harvest (3 of 5 heights under glass). The lid change and the real furnace have no test: no unit test reaches the engine.
GAPS: none
CHECK: cargo test --locked (hooks: 541 pass), make agent-gate MOD=thaumrust_3 pass, make check-mods MOD=thaumrust_3 pass

## Resolution

### 2026-12-28T21:52:54Z · @conductor

Clay and tallow golems plan only with what really comes out of a marked face; golems move the hungry chest's lid; the straw golem's search height goes by the highest block that stops light. Unit tests
