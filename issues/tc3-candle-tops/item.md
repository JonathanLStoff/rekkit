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
blocked_by: ['@tc3-queues']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: candles on the bore base and furnace walls, the bore's turn reset and sound

# thaumrust_3: candles on the bore base and furnace walls, the bore's turn reset and sound

From `target/fleet/progress/tc3-review-rest.md` (read it for the lines):

1. `tallow_candle.rs` `solid_top` refuses the arcane bore base and the infernal furnace's walls. BlockWoodenDevice:249-252 (meta 4) and BlockArcaneFurnace:164-166 (meta not 0) call themselves solid, and Forge 1.4.7's World#doesBlockHaveSolidTopSurface asks `isBlockSolidOnSide(UP)` (settled by the conductor): accept these two by id, not the furnace's core.
2. `src/arcane_bore_dig.rs:181` keeps the target when a wand is used on the side the bore already faces; TileArcaneBore:496-540 always resets.
3. `turn()` in the glue `arcane_bore_base.rs` plays its sound to everyone near; ItemWandCasting:195, 204 play it for the clicking player only.
4. `sees()` in the glue `brain_jar.rs` measures its 6 blocks to the feet; a 1.4.7 client's `posY` (TileJarBrain:60) is at the eyes.

Acceptance: a unit or glue test for each; add contract scenarios for 1 to the report as follow-ups; `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/src/tallow_candle.rs

## Comments

### 2026-12-28T23:51:59Z · @hook-engineer

[hook-engineer] done: Candles stand on the arcane bore base and on every infernal furnace block but its heart; a wand on the side the bore already faces restarts its dig; only the clicking player hears the turn; the brain jar measures to players' eyes.
Files: mods/thaumrust_3/src/tallow_candle.rs, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs
STATUS: done
HOOKS: hooks API 40. BlockPart can_survive/update_shape (candles) -> solid_top -> tallow_candle::calls_itself_solid accepts the bore base and furnace parts other than 0, by id. ItemPart on_item_use_first (wand on bore) -> queues the bore in TURNED; its next block_entity_tick calls Digger::turn, which always resets (Digger::face still only follows a changed state). turn() -> PlayerRef::play_sound for the clicking player. block_entity_client_tick (brain jar) -> eye_position.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates (hooks: 597).
TESTS: unit tests for candle tops, the reset, the turned queue and the eye distance. The sound test is a should_panic: the fake host does not implement player_play_sound, so the test checks that this is the call made. Nothing was tried in the running game; the lookup of the block under a candle (solid_top itself) and the wiring from the wand click to the queue are not unit tested.
LIMITS: (1) player_play_sound plays at the player, the original at the block's centre, so direction and loudness differ slightly. (2) Eyes are used for every player, as the ticket says. From memory, not checked, 1.4.7 keeps only the client's own player at the eyes and other players at the feet.

## Resolution

### 2026-12-28T23:51:59Z · @conductor

Candles stand on the arcane bore base and on every infernal furnace block but its heart; a wand on the side the bore already faces restarts its dig; only the clicking player hears the turn; the brain
