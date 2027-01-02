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
blocked_by: ['@tc3-golem-looks']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Axe of the Stream on both magical woods, Shovel in creative, bore's drops

# thaumrust_3: Axe of the Stream on both magical woods, Shovel of the Earthmover in creative, bore's drops

1. **Axe of the Stream** treats greatwood and silverwood logs as separate kinds. In the original they were one block id, and the axe follows the id: standing greatwood and silverwood logs that touch are one tree to it. Make them one kind (the spec's correction said otherwise and is wrong; the conductor corrects it).
2. **Shovel of the Earthmover** digs its 3x3 in creative. In 1.4.7 the server calls the item's "block destroyed" method only for players not in creative. Look at which method the Java's shovel uses (and the pickaxe and axe with an area effect); if it is that one, only the block itself goes in creative.
3. **Bore.** Find what `native_insert_item` answers when there is no chest behind the bore's base; if it is `None`, `hand_out` in `hooks/src/glue/blocks/arcane_bore_dig.rs` loses the drop, where `TileArcaneBore#dig` throws it out. Correct it if so.

Acceptance: unit tests for 1 and 2; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/src/items

## Comments

### 2026-12-28T22:01:11Z · @hook-engineer

[hook-engineer] done: The Axe of the Stream takes touching greatwood and silverwood logs as one tree; the Shovel of the Earthmover digs only the struck block in creative; the bore already throws out its drops without a chest, so no change there.
Files: mods/thaumrust_3/src/items/connected_logs.rs, mods/thaumrust_3/src/items/earthmover.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs
STATUS: done
HOOKS: break_block event -> glue/items/tools.rs breaks -> fells (axe, new LogKind::Magical) and digs (shovel, earthmover::digs_around(sneaking, creative)).
1. LogKind::Magical covers greatwood_log and silverwood_log; unit test overworld_logs_are_one_kind_and_the_magical_ones_another.
2. ItemElementalShovel:86-124 digs in a(ur,yc,int,int,int,int,md), which is onBlockDestroyed. That the 1.4.7 server skips it in creative is from the ticket, vanilla's source was not read. Unit test sneaking_or_in_creative_only_the_block_struck_goes. ItemElementalAxe:70 uses onBlockStartBreak, which is not that method, and handles creative itself (no drops, line 124), so the axe still fells in creative. ItemElementalPickaxe breaks through onBlockStartBreak too and has no area effect; unchanged.
3. Game::native_insert_item (crates/rekkit_hooks/src/game.rs:321) returns Some(whole stack) when there is no container, and None only when everything fitted. hand_out then throws the rest, as TileArcaneBore#dig:245-263 does. No change.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in mods/thaumrust_3 pass (1027 unit tests, 1 ignored test elsewhere); cargo check --locked of mods/thaumrust_3/hooks pass. Not played in the game. git does not track the mod's files yet, so git diff shows nothing for them.

## Resolution

### 2026-12-28T22:01:11Z · @conductor

The Axe of the Stream takes touching greatwood and silverwood logs as one tree; the Shovel of the Earthmover digs only the struck block in creative; the bore already throws out its drops without a che
