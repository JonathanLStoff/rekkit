---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-accessories-a-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem hats and bowtie: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~148k tokens.
Covers: golem_top_hat, golem_spectacles, golem_bowtie, golem_fez
Read first: spec Golem cores and accessories, Golem base entity
Files: planning/mods/thaumrust_3.contract_b/golem_top_hat.json, planning/mods/thaumrust_3.contract_b/golem_spectacles.json, planning/mods/thaumrust_3.contract_b/golem_bowtie.json, planning/mods/thaumrust_3.contract_b/golem_fez.json

## Comments

### 2026-12-28T00:49:06Z · @test-smith

[test-smith] done: Contract B for the Top Hat, Spectacles, Bowtie and Fez: 4 files, 8 level 4 scenarios, every outlined attribute covered. Not yet run in game, since the mod has no code.
Files: planning/mods/thaumrust_3.contract_b/golem_top_hat.json, planning/mods/thaumrust_3.contract_b/golem_spectacles.json, planning/mods/thaumrust_3.contract_b/golem_bowtie.json, planning/mods/thaumrust_3.contract_b/golem_fez.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 8 scenarios added, none played yet (no golem or item exists in the port), so none has been seen to fail or pass. cargo test passes, but it holds 1 test and none of it is about these items. A check of my own (target/fleet/scratch/check14.py) found every covers text equal to the outline's, only known step kinds, no unsaved value and no unknown id.
E2E: dry-run pass. I did not confirm that the dry run reads contract_b, so it may say nothing about these four files.
UNTESTED: Spectacles on the other golem jobs (crops, jars, water, supply and provide containers, guardian targets: each AIGoto* class and EntityGolemBase#getRange has its own range); only the wood golem's item search (AIGotoItemEntity#a, 10 to 12 blocks) is measured. Fez on the iron guardian (100 to 50 ticks). The Fez and Bowtie easter egg with the sonic screwdriver (EntityGolemBase#updateCarried). How the accessories look on the golem.

JUDGEMENTS TO CHECK: (1) Bowtie: the Java value is x1.1 (EntityGolemBase#aF), but walking pace need not scale linearly with it, so the scenario accepts a pace 1.05 to 1.35 times the bare golem's. The 1.35 and the at most quadratic scaling behind it are my estimate, not a Java number. (2) Fez: over 610 ticks a bare golem must heal 2-4 and one with the Fez 5-7; the Java timers give 3-4 and 6-7, one is allowed for tick jitter. (3) The spectacles item lies at x = 11 so that it is over 10 and under 12 blocks from home whichever face of the chest the harness clicks. (4) name is 'Accessory: <name>', from ItemGolemDecoration#l; the outline has the bare name.

SIDE EFFECT: make e2e-gen, which the brief asks for, added draft entries for these four items to mods/thaumrust_3/tests/e2e_actions.json (use on chest and stone, blocks my scenarios only use as set-up). I left them marked draft: the file is outside this ticket.

OTHER FOLDER: while looking for the mod's files I listed planning/mods/thaumrust_3.contract/ and saw its file names. I opened nothing in it. I read wood_golem.json and golem_animation_core_speed.json in contract_b, this writer's own folder, for the set-up steps.

COMMAND NEEDED: none.

## Resolution

### 2026-12-28T00:49:07Z · @conductor

Contract B for the Top Hat, Spectacles, Bowtie and Fez: 4 files, 8 level 4 scenarios, every outlined attribute covered. Not yet run in game, since the mod has no code.
