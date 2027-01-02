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

# openblocks: settle contracts: luggage, luggage_mob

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
Covers: luggage, luggage_mob
Files: planning/mods/openblocks.contract/luggage.json, planning/mods/openblocks.contract_b/luggage.json, planning/mods/openblocks.contract/luggage_mob.json, planning/mods/openblocks.contract_b/luggage_mob.json

## Comments

### 2026-12-30T02:31:11Z · @test-smith

[test-smith] done: luggage and luggage_mob settled: same facts in both folders, 20 scenarios (8 item, two of them for luggage_drop; 12 mob), each in one file. Not played: no code exists.
Files: planning/mods/openblocks.contract/luggage.json, planning/mods/openblocks.contract/luggage_mob.json, planning/mods/openblocks.contract_b/luggage.json, planning/mods/openblocks.contract_b/luggage_mob.json
TESTS: 20 scenarios, none played (no code). E2E: not run, nor cargo test, by the conductor's order. check_steps prints only the number; contract-compare names no DIFFERS.
Corrected, with the deciding Java:
- sprite: textures/models/luggage.png in both; use, original, attributes, energy and gui are the same text in both. The item's attributes and the mob's (with the screen's) are those of features.json.
- Full inventory: both writers tested it in creative, where the game takes any item (from my knowledge of the game, not a Java line read here). Now in survival; and with one slot freed the same click must succeed (EntityLuggage 116-120).
- Using up the one luggage: now in survival for the same reason (ItemLuggage 29).
- Position: measured, looking 60 degrees up: look * 2 + 0.5 in x and z, the feet's height (ItemLuggage 21-25). A's title said 2.5 blocks, true only for a level look.
- B clicked slot 309 without taking the apple up first, so nothing was placed. The contents now go in through the screen, so no scenario depends on how the port writes its Items list.
- Screen layout: clicks by position for 167 and 221 high, hotbar at y 143 and 197, last slots 26 and 53 (ContainerLuggage 11-12, GuiLuggage 15, ContainerBase 60-70). A's special-screen scenario only saw that some screen opened.
- Name tag: must also name the luggage (EntityLuggage 107-109), not only open no screen.
- Hits: the health is compared before and after, and the saved PersistenceRequired is read.
- Collecting: A's '10 blocks away' was 8; the box is 11 blocks each way (EntityAICollectItem 34-42).
- Following: 8.5 blocks away it must stay, 10.5 it must come, below the 12 of the vanilla teleport (EntityLuggage 55: start 10, stop 2; the 12 is from my knowledge of the game). reload_chunk takes the player 4000 blocks away, so that scenario uses a summoned luggage, which has no owner.
- Lightning: a summoned bolt always strikes, there is no chance in it. The player stands away, else the fire on their screen would change the photo. Taming: none to do, the luggage is tamed from its constructor (50).
- Removed: the recipe with a stick for the diamond (passes without the feature); B's closing /kill steps (the harness clears the plot).
luggage_drop: two scenarios in contract_b/luggage.json: lava burns the tagless one and spares the tagged one; 10 ticks before expiry the tagless one goes, the tagged one stays with Age -32768 (LuggageDropHandler 13-32; the Age is the port's way).
For the builder: /kill must remove the luggage though nothing hurts it, or the harness cannot clear a plot.
Assumed, not checked in a game: photos change at least 300 pixels; a mod mob's screen numbers its slots from 300.
UNTESTED by any step: the walk sound (the one attribute without a scenario; contract-check does not list it), luggage_drop's 'active only when the item exists'; and parts of covered attributes: other sounds, creative tab, tracking range, no breeding, move speed 0.7, swimming, the creative middle-click, portal particles, the creeper overlay by itself. func_152113_b, func_110163_bv, func_85032_ar, func_70606_j, func_70650_aV and func_70692_ba are not in names.md: I read them as the outline does.

## Resolution

### 2026-12-30T02:31:11Z · @conductor

luggage and luggage_mob settled: same facts in both folders, 20 scenarios (8 item, two of them for luggage_drop; 12 mob), each in one file. Not played: no code exists.
