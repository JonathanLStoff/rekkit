---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the game refuses the cage's part, attached twice

The game does not start with the mod: "Mod parts refused: oxidized_shards_hooks::cage::SoulCage is attached to oxidized_shards:soul_cage twice".

Why: Horizon attaches a block entity type's part to the blocks of that type by itself, also as their BlockPart (horizon-mod-api/src/parts/block_entities.rs, insert_part for each of kind.blocks). hooks/src/cage.rs `register` then attaches SoulCage to the block once more with `r.block_part(block, SoulCage)`.

Do: remove that line and what it alone needed. Check every other `register` of the mod for the same thing (a type attached twice to one id). If mod_api lets a test run the mod's `register` against a real registrar and read what was refused, add that test: every refusal at registration stops the game and no other check sees it. If it does not, say so in the report.

Files: mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/lib.rs
Compile and test the hooks crate with make hooks-cargo MOD=oxidized_shards CMD=test.
Done when: make agent-gate MOD=oxidized_shards passes. The conductor starts the game afterwards.

## Comments

### 2026-12-28T21:13:28Z · @hook-engineer

[hook-engineer] done: SoulCage is no longer attached to the soul cage's block a second time, and a new test registers the whole mod with Horizon's real registrar and fails on any refusal.
Files: mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/Cargo.toml
STATUS: done
HOOKS: cage::register -> attaches SoulCage by block_entity_part only; Horizon makes it the block's BlockPart too, so neighbor_changed stays attached. The other registers (cage_look, crystal, forge, forge_glyphs, shard; the rest are empty) attach nothing twice.
TEST: lib.rs tests::nothing_the_mod_registers_is_refused uses mod_api's `testing` feature (with_mods, __private::part_tests::install_parts_fixture). Cargo.toml, not in the ticket's file list, has it as a dev-dependency feature, so only tests build with it. With the bug put back the test failed with 'oxidized_shards_hooks::cage::SoulCage is attached to oxidized_shards:soul_cage twice, by oxidized_shards and oxidized_shards'; with the fix all 59 tests pass. The first test build with the feature recompiled horizon-mod-vocab and horizon-mod-api and took 10m 10s, past a 600 s foreground limit; the next took 24 s.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo CMD=test pass. The game was not started.

## Resolution

### 2026-12-28T21:13:29Z · @conductor

SoulCage is no longer attached to the soul cage's block a second time, and a new test registers the whole mod with Horizon's real registrar and fails on any refusal.
