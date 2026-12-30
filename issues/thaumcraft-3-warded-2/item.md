---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-jars-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded jar and brain in a jar: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for warded_jar, brain_in_a_jar from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~100k tokens.
Covers: warded_jar, brain_in_a_jar
Read first: spec Warded Jar block entity, Brain in a Jar block entity
Java: TileJarBrain:112-125, BlockJar:11-19, BlockJar:51-87, BlockJar:126-186
Files: planning/mods/thaumrust_3.contract_b/warded_jar.json, planning/mods/thaumrust_3.contract_b/brain_in_a_jar.json

## Comments

### 2026-12-28T02:46:53Z · @test-smith

[test-smith] done: Contract B written for warded_jar (8 scenarios) and brain_in_a_jar (9 scenarios) from the Java; every outlined attribute is covered at its level. No scenario has been played: the blocks are not built yet.
Files: planning/mods/thaumrust_3.contract_b/warded_jar.json, planning/mods/thaumrust_3.contract_b/brain_in_a_jar.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 17 contract scenarios added, none played (no port yet); cargo test ok but runs 0 tests. E2E: dry-run pass (it does not show that the contract_b steps play). UNTESTED in play, for unit tests: 14 high collision, liquid height/colour/light, wobble, sounds, brain turning and sighing, exact pull numbers.
CONTRACT-CHECK: for these two it lists only 'in the contract, not in the port', which is expected before the build. I did not establish that it reads contract_b, so coverage and levels in this copy were checked with my own script against the outline: nothing uncovered.
INDEPENDENCE: I did not open the other folder, but the brief itself printed the merged entries for both blocks (shape, faces, notes) and the titles of the 14 scenarios already in the contract. I saw them before writing. Every field was checked against the Java, but this copy is not a fully blind second reading: agreement between the two is weaker evidence than usual, notably for the brain removed by a command and re-eaten, the spectator player, and the 1000 xp cap.
COMMAND NEEDED: none.
ASSUMPTIONS to check on the first run: the brain's NBT key XP is readable with data get (TileJarBrain:16-24); experience query answers 'has N experience points'; the eat-delay scenario needs the click, spectator, summon and first read to happen within 40 ticks; the player's gained xp is compared within 1 point for rounding.
JAVA: a stored total above 1000 is cut to 1000 on the next tick, so the last orb's excess is lost (TileJarBrain:35-37, 115-123). Both jars drop their contents on any removal, not only when mined (BlockJar:51-79).
E2E-GEN added 11 entries to e2e_actions.json; the file now has 24 drafts. The 14 I printed are other items' and I did not check or unmark any. The generator and checker scripts are target/fleet/gen_warded2.py and chk_warded2.py.

## Resolution

### 2026-12-28T02:46:53Z · @conductor

Contract B written for warded_jar (8 scenarios) and brain_in_a_jar (9 scenarios) from the Java; every outlined attribute is covered at its level. No scenario has been played: the blocks are not built
