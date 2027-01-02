---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-phials-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Phials, wisp essence, jar item: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: glass_phial, essentia_phial, wisp_essence, jar_of_essentia
Read first: spec Phials and wisp essence, Jar of Essentia
Java: ItemEssence:67-130, ItemJarFilledItem:22-85
Files: planning/mods/thaumrust_3.contract_b/glass_phial.json, planning/mods/thaumrust_3.contract_b/essentia_phial.json, planning/mods/thaumrust_3.contract_b/wisp_essence.json, planning/mods/thaumrust_3.contract_b/jar_of_essentia.json

## Comments

### 2026-12-28T01:55:25Z · @test-smith

[test-smith] done: Contract B written for glass_phial, essentia_phial, wisp_essence and jar_of_essentia: 26 scenarios, every outlined attribute covered at its level. No scenario has been played: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract_b/glass_phial.json, planning/mods/thaumrust_3.contract_b/essentia_phial.json, planning/mods/thaumrust_3.contract_b/wisp_essence.json, planning/mods/thaumrust_3.contract_b/jar_of_essentia.json
STATUS: done
TESTS: 26 contract scenarios added (glass_phial 5, essentia_phial 8, wisp_essence 7, jar_of_essentia 6); none run in game, so none has been seen to pass or fail. cargo test passes, but I added no cargo tests. make e2e-gen: nothing new.
E2E: dry-run pass; it reads the merged contract, so it does not show that these files play.
CHECKS: make contract-check does not read contract_b and still lists these attributes as untested until the merge. A script of mine (target/fleet/tc3_phials_b_check.py) compared covers and levels with the outline (all match) and step key sets with the sibling contract_b files (none new).
UNTESTED in play, for unit tests: the 48 tints of the essentia phial overlay and of wispy essence (the 'colour' half of two attributes); tooltips of the essentia phial and jar of essentia (the 'tooltip' part of one attribute); the liquid.swim sound at 0.25.
COMMAND NEEDED: none.
ASSUMPTIONS to check on the first run: (1) names are read with '/say @e[type=item...]', which should print the item entity's displayed name; no sibling contract_b scenario does this. (2) wispy essence comes from killed wisps summoned with {Type:<id>b}, as in wisp.json, so those 7 scenarios need the wisp entity and the crucible. (3) the jar's amount is matched as a number in 'data get entity ... Item', whatever the component is called.
SPRITES: the phial is two layers (ss_core #176, tinted #177 over it); the contract names #176 and its notes describe the overlay. The jar item has no flat icon in the original, so its sprite names the model texture jar.png.
I did not open or see the other contract folder.

## Resolution

### 2026-12-28T01:55:25Z · @conductor

Contract B written for glass_phial, essentia_phial, wisp_essence and jar_of_essentia: 26 scenarios, every outlined attribute covered at its level. No scenario has been played: the items are not in the
