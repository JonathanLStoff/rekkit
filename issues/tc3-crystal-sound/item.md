---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the crystal sound, and the hilltop loot test

The crystal clusters (and what else has the "crystal" step sound in the original, BlockCrystal:24) should sound thaumrust_3:crystal. JSON can only name a vanilla block, so use the native BlockPart method sound_type (see planning/mods/thaumrust_3.engine/blocks.md); the sound event thaumrust_3:crystal exists. Only for our own blocks.
Also: src/worldgen (glue::worldgen::hilltop::tests::the_chest_has_dungeon_loot_twice_and_one_time_in_ten_a_tool, hilltop.rs:437) reads pools[1] as the tool pool, but in loot_table/chests/hilltop_stones.json that is the inject/dungeon pool and the tools are pools[2]: find the pool by what it holds.
Done: cargo test --locked passes in both crates; a test shows the sound type of a cluster.

## Comments

### 2026-12-28T17:31:10Z · @hook-engineer

[hook-engineer] done: The eight crystal blocks (six clusters, crystal core, crystal capacitor) sound thaumrust_3:crystal; the hilltop loot test finds the tool pool by its items; cargo test --locked passes in both crates. Not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/crystal_sound.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/src/arcane_pressure_plate.rs
STATUS: done
HOOKS: BlockPart (hooks API 40) -> sound_type -> break, step, place, hit and fall are thaumrust_3:crystal at volume 1, pitch 1 (BlockCrystal:24; metadata 0-7 is one block there, so the core and the capacitor too). BlockPart -> play_hit_sound (client) -> sound_type is not asked for the mining hit, so this plays the crystal sound at (volume + 1) / 8 and pitch * 0.5 and cancels the glass one. Both are attached only to our eight block ids.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked: core 1004 passed, hooks 429 passed.
TESTS: the unit tests check the sound type value the part answers with and the list of blocks it is attached to; they do not call the hook through the engine, and nothing was heard in a running game.
OUTSIDE THE TICKET TEXT: arcane_pressure_plate::tests::the_sprite_follows_the_setting also failed in the core crate. The content is right (the pressed model inherits its faces from its parent); the test only looked at the parent when the model had no textures at all. Changed the test's condition, no content and no game code.

## Resolution

### 2026-12-28T17:31:10Z · @conductor

The eight crystal blocks (six clusters, crystal core, crystal capacitor) sound thaumrust_3:crystal; the hilltop loot test finds the tool pool by its items; cargo test --locked passes in both crates.
