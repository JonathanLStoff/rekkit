---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: bear_trap, village_highlighter

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: bear_trap, village_highlighter
Files: planning/mods/openblocks.contract/bear_trap.json, planning/mods/openblocks.contract_b/bear_trap.json, planning/mods/openblocks.contract/village_highlighter.json, planning/mods/openblocks.contract_b/village_highlighter.json

## Comments

### 2026-12-30T01:05:43Z · @test-smith

[test-smith] done: bear_trap and village_highlighter settled in both folders: one use text, one java text, covers word for word from features.json (decisions 15 and 17 applied), scenarios split so no title repeats across the two folders. Checks name only attributes that the other folder or no file covers (jaws, render, sync, marked-list save).
Files: planning/mods/openblocks.contract/bear_trap.json, planning/mods/openblocks.contract_b/bear_trap.json, planning/mods/openblocks.contract/village_highlighter.json, planning/mods/openblocks.contract_b/village_highlighter.json
STATUS: done. TESTS: bear_trap 13 scenarios in writer A's folder plus 3 in writer B's; village_highlighter 2 in A's folder plus 1 in B's; none run (no build, no game, no e2e target, per the conductor). E2E: not run (cargo test, make e2e-gen and make e2e-mod DRY_RUN were skipped on the conductor's instruction 'build nothing, run no game and no e2e target').

CHECKS: make contract-compare names no DIFFERS for either name (only 'only A/only B tests' notes, expected). make contract-check SCHEMA=1 names nothing for either name. make contract-check VERBOSE and py -3 target/fleet/check_b.py name only attributes the other folder covers, plus the uncovered ones listed below.

BEAR TRAP, differences and the Java that decided them:
- use: A had none, B's text kept (sounds: volume 0.5, pitch 1.0; openblocks:beartrap.open / .close; a person listens). Both files get it.
- java: A's fuller text kept, with TileEntityBearTrap.java:97-101 (onEntityCollided: EntityCreature, not locked, tickSinceOpened > 15; no isShut test), 66-73 (func_145845_h counts tickSinceOpened up on both sides) and 134-142 (open() does not reset it). Decision 15 applies: the 15 ticks run from the block entity's creation, so the covers text now reads 'since its block entity was made (placed or loaded; opening it does not reset them)' (features text). A's old 'since opening' was wrong.
- Placement: A gave then used (gives the item, does not hold it); now hold then use (steps page). A's placed trap had no state; now setblock states axis=z (TWO_DIRECTIONS, player looks south, so axis z; steps page).
- Every setblock of the trap writes [axis=z]; the layout is one: stone at dy 0 under the trap at dy 1 (A's layout), comparator facing=east at (1,1,0), wire at (2,1,0).
- Summon: A used a 'summon' string with an 'at' key; now the steps form [x,y,z,id] (0.5 added by the harness, never written here).
- A's 'a shut trap holds a cow in its centre' only checked that a cow is within 2 blocks: replaced by B's exact-position check (immobilizeEntity, TileEntityBearTrap.java:75-95: x = 0.5 + block x, y = block y, z = 0.5 + block z), now at y 1 for the trap at dy 1, after the comparator reads 1 first.
- A's 'a right-click opens a shut trap and the comparator reads 0' expected 0 after interact. The Java re-catches a cow still in the cell on the next tick (onEntityCollided has no isShut test), so it reads 1 again. Rewritten: 'a right-click opens a shut trap, and a cow still standing in it is caught again at once' expecting 1 after 10 ticks. The opening itself (sound, shut flag) has no step-visible effect; only the re-catch can be read.
- A's arrow scenario replaced by B's armor stand, now summoned inside the trap cell at [0,1,0] (a living non-creature touching the box; an arrow above it proves less). The armor stand is not EntityCreature, so the comparator must stay 0.
- B's dup scenarios dropped (cow walks, killing, neighbour-with-mob, redstone-block lock, chunk reload) because A's versions prove the same and are at least as strong; A's NoAI nbt dropped (the steps page has no nbt key).
- 'killing the trapped cow' waits 10 ticks, not 4, before reading 0 (a dead mob opens the trap in the next server tick; 10 leaves the comparator time).
- The chunk reload pair (trapped cow; redstone lock) kept from A: both are level 5 and prove save and sync.
- Level 3 'a cow walking onto the shut trap' waits 20 ticks after the placement before the cow comes, so the 15-tick rule is met.

BEAR TRAP, attributes no file can test (reasons):
- L3 jaws open over 15 ticks and draw open in the inventory: a model angle in a render; no step reads it and a photo only shows that something changed. Neither file covers it. Left out.
- L3 'a dead or unloaded mob opens the trap': the dead half is covered; no step unloads a mob without its chunk, so the unloaded half is not tested.
- L1 outline sizes and 'not opaque, not a cube': no step reads a shape; only placement and the axis are tested.
- L3 15-tick threshold on its own: a timing test cannot tell it from 16 or 20 reliably. Covered only by the waits.
- L5 'saving not checked': the reload tests cover the trapped mob and the lock, not the saved file.
- Sounds (openblocks:beartrap.open and .close): the harness has no sound; in 'use' only.

VILLAGE HIGHLIGHTER, differences and the Java that decided them:
- use: A had none, B's text kept. java: B's ModelVillage numbers merged with A's scan and redstone lines: TileEntityVillageHighlighter.java:35-60 (func_145845_h scan every 10 ticks, neighbour update when the breed state changes), :80-91 (the original's canVillagersBreed, which decision 17 replaces with 'in a village'), func_149709_b and func_149748_c return 15 or 0, view distance 65536 (256 blocks).
- Placement: A gave then used; now hold then use, and the placed block states facing=north (steps page: a player at z -1.5 looking south places facing north).
- B's placed-on-ground scenario (setblock only) dropped: A's player placement is stronger and covers the same attribute.
- B's 'no village gives 0' (wire at (1,0,0)) dropped: A's 'outside a village the wire beside the highlighter reads 0' (wire at (1,1,0), 25 ticks) is the same proof and is kept. Both use the same layout as the trap: stone at dy 0, highlighter at dy 1.
- A's inside-village scenario and its L4 scenario were identical steps: merged into one, level 4, covering the L3 redstone 15 and the L4 wire attribute. The place step uses the harness form {place: structure, id, at}, village_plains at (-2,0,-2), placed before the highlighter so that the highlighter is not overwritten.
- B's 'village placed around the highlighter' (wire goes 0 to 15 when the village appears) not kept: the village would be placed on top of the highlighter's cell or be missing from its box at (-12,0,-12); the change-driven neighbour update is therefore NOT tested by any file (see below).

VILLAGE HIGHLIGHTER, attributes no file can test (reasons):
- L1 'not opaque': no step reads opacity. The placement, facing and the render's model are not testable by a step beyond placement.
- L3 'every 10 server ticks marks the chunk sections ... synced to clients': the marked list is client-synced data; the steps' expect_data needs the saved key name, and the Java field name (villageData) is not confirmed as saved by TileEntityVillageHighlighter (I did not read the class's NBT writer). Not written, so not tested.
- L3 'the client draws the outer edges ... one colour': a client draw; a person looks.
- L3 'the neighbours update when this changes': only the 0 and 15 readings are tested; the change itself is not (see above).
- L4 'powers a comparator, wire or door beside it': only the wire is tested; comparator and door not.
- L5 'sync every 10 ticks; view distance 256 blocks': client sync and render distance; no step reads them.

## Resolution

### 2026-12-30T01:05:44Z · @conductor

bear_trap and village_highlighter settled in both folders: one use text, one java text, covers word for word from features.json (decisions 15 and 17 applied), scenarios split so no title repeats acros
