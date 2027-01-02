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

# openblocks: settle contracts: golden_eye, golden_eye_entity

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: golden_eye, golden_eye_entity
Files: planning/mods/openblocks.contract/golden_eye.json, planning/mods/openblocks.contract_b/golden_eye.json, planning/mods/openblocks.contract/golden_eye_entity.json, planning/mods/openblocks.contract_b/golden_eye_entity.json

## Comments

### 2026-12-30T02:31:08Z · @test-smith

[test-smith] partial: golden_eye and golden_eye_entity settled: same facts in both folders, 14 scenarios (8 item, 6 entity), each in one file. Not played: no code exists.
Files: planning/mods/openblocks.contract/golden_eye.json, planning/mods/openblocks.contract/golden_eye_entity.json, planning/mods/openblocks.contract_b/golden_eye.json, planning/mods/openblocks.contract_b/golden_eye_entity.json
LEFT (token budget reached): the level-4 attribute of golden_eye_entity (a flight starts from a throw and ends in a drop that the player can pick up) is covered only by the level-5 scenario at the end of contract_b/golden_eye_entity.json, which does test it. A level-4 scenario of its own is missing: same area, village step and tp as the level-3 unload scenario; survival, hold damage 4 with the tag, use_item, hand empty, wait 90, the tp to the item as in the level-5 scenario, wait 20, one eye with damage 5 and Structure. Nothing else is left.
TESTS: 14 scenarios, none played (no code). E2E: not run, nor cargo test, by the conductor's order. check_steps prints only the number; contract-compare names no DIFFERS.
Corrected, with the deciding Java:
- use: one text. The throw's sound is at the player (ItemGoldenEye 111); the tooltip is only 'Locked', without a name (125-129); a learn prints a debug line for every structure found (58-64).
- Entity id: the original registers the item 'goldenEye' (OpenBlocks 594) and the entity 'GoldenEye' (349), so the names match only when case is ignored. The outline names both golden_eye; writer A's openblocks:golden_eye_entity is corrected to openblocks:golden_eye in summon and expect_entity.
- Crafted eye: damage 100, not fresh (Config.java 782-786). Both writers checked only that an eye came out.
- Throws ran in creative, where the emptied hand is not a safe check (from my knowledge of the game, not a Java line read here): they now run in survival.
- Learn followed by a throw after 5 ticks: refused by the port's 20 tick rest (conductor's answer in the outline); at least 25 ticks now.
- 'minecraft:village' is no list entry; the default is '#minecraft:village'.
- Summon data used Count/Damage/tag; now the game's own stack form (count, components) under the original's name SpawningItem.
- B's kill scenario removed: /kill does nothing to a mod entity that is not living (planning/harness.md). Tooltip scenario removed: no step reads a tooltip. Refused throws now stand beside one that succeeds, so they can fail. Give-and-read-back scenarios removed: they pass without the feature.
- Spawn point, motion and target had wide limits or no scenario: now measured with time frozen (EntityGoldenEye 77-101, EntitySmoothMove 75-97). 61 ticks alive, gone on the 62nd (EntityGoldenEye 53).
The unload scenario looks from the plot's start, where reload_chunk puts the player back. entity_id is no key of the schema: the id 707 is in java.
Seven scenarios need a village within 100 chunks (two of them a stronghold too); the name says so and a locate step stops them if there is none.
Assumed, not checked in a game: the settings step takes a list; the drawn sprite changes at least 50 pixels.
UNTESTED by any step: the tooltip (the one attribute without a scenario); and parts of covered attributes: the creative tab's two stacks; the sound; the flight's yaw; the target under 16 blocks (no step can stand the player at a located structure: test it as pure Rust); snap above 128 blocks; the ends by dimension change, server stop and kill; portal particles. In the unload scenario the eye may end before the chunk goes: it proves exactly one item, not the way there.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Finished by the conductor: the faults the report names are corrected, the files landed and merged.
