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
blocked_by: ['@tc3-tower-desert']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: stacked levitators, warded glass, the door's resistance, mirror motes, the ear's newer instruments

# thaumrust_3: stacked levitators, warded glass without warding, the door's resistance, mirror motes, the ear's newer instruments

1. **Arcane levitators in a stack.** The original's block is an opaque cube to its own scans, so of a stack only the top one lifts and only the bottom one cushions; ours act through each other, so lift and vis cost multiply. Make the scan stop where the Java's stops (`TileArcaneLevitator`/its block's `isOpaqueCube`), without making the block look opaque.
2. **Warded glass with `allow_warded_stone` off** digs about 3.3 times too fast without a pickaxe: give it the original's speed.
3. **Arcane door:** explosion resistance 599.4, not 999 (`content/data/thaumrust_3/horizon/block`; the glass keeps 999).
4. **Mirrors:** 6 motes with full particles, not 3; follow the Java's count for each particle setting.
5. **Ear.** The list of instruments for blocks newer than 1.4.7 must be the game's own: compare it with the engine's note block (`horizon` has the instrument of each block; read it, do not edit it) for every block, lodestone, ancient debris, packed mud, crafter and heavy core first.

The report of tc3-review-blocks (`target/fleet/inbox/done/tc3-review-blocks-*.json`) has file and line for each.

Acceptance: unit tests for 1, 2 and 5; `cargo test --locked`, `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 as a follow_up, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/hooks/src/glue/net_effects.rs, mods/thaumrust_3/src, mods/thaumrust_3/content/data/thaumrust_3/horizon/block

## Comments

### 2026-12-28T22:36:02Z · @hook-engineer

[hook-engineer] done: Levitator stacks, warded glass speed, door resistance and the ear are as the original or the game; mirrors make 6 motes, exact on all and minimal particles but about 4 instead of 3 on decreased.
Files: mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs, mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_door.json, mods/thaumrust_3/src/magic_mirror/transport.rs, mods/thaumrust_3/src/arcane_ear.rs
STATUS: done. Nothing was played in the game: the checks are unit tests and the static gates.
HOOKS: block_entity_tick (levitator) -> measure() -> a levitator, powered or not, ends another's column; the block itself is unchanged, so it still looks as it did.
destroy_progress (warded glass, allow_warded_stone off) -> server compares with stone, client divides by 100 without a pickaxe and by 30 with one -> 500 ticks by hand at hardness 5.
level_tick_post (mirrors) -> effects() -> 6 motes at each end. The server does not know the setting; the client drops all on minimal and a random third on decreased, so decreased shows about 4, the Java 3.
EAR: the Rust rule was run over all 1311 blocks of the prepared 26.4.1 data (block-behaviours.json and block-tags.json) with a temporary test. About 100 blocks were wrong before; now only the 7 mob heads differ, on purpose: the game plays the harp above a head. The kept unit test holds a sample of about 50 blocks, not the whole list, so a new game version needs the comparison again (target/fleet/scratch/instr.py and tsv.py, not committed).
GAPS: see the horizon follow_up.
CHECK: cargo test --locked pass (mod and hooks); make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T22:36:02Z · @conductor

Levitator stacks, warded glass speed, door resistance and the ear are as the original or the game; mirrors make 6 motes, exact on all and minimal particles but about 4 instead of 3 on decreased.
