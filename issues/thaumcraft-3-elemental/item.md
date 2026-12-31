---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-elemental-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Elemental tools: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: axe_of_the_stream, pickaxe_of_the_core, shovel_of_the_earthmover, hoe_of_growth, sword_of_the_zephyr
Read first: spec Axe of the Stream, Pickaxe of the Core, Shovel of the Earthmover, Hoe of Growth, Sword of the Zephyr
Java: ItemElementalAxe:52-129, ItemElementalPickaxe#onBlockStartBreak, ItemElementalSword:37-102
Files: planning/mods/thaumrust_3.contract/axe_of_the_stream.json, planning/mods/thaumrust_3.contract/pickaxe_of_the_core.json, planning/mods/thaumrust_3.contract/shovel_of_the_earthmover.json, planning/mods/thaumrust_3.contract/hoe_of_growth.json, planning/mods/thaumrust_3.contract/sword_of_the_zephyr.json

## Comments

### 2026-12-28T00:27:47Z · @test-smith

[test-smith] done: Contract A for the five elemental tools: every outlined attribute has a scenario at its level (29 scenarios). Schema and dry run pass; nothing has been played live, because the tools do not exist yet.
Files: planning/mods/thaumrust_3.contract/axe_of_the_stream.json, planning/mods/thaumrust_3.contract/pickaxe_of_the_core.json, planning/mods/thaumrust_3.contract/shovel_of_the_earthmover.json, planning/mods/thaumrust_3.contract/hoe_of_growth.json, planning/mods/thaumrust_3.contract/sword_of_the_zephyr.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 29 contract scenarios added, not run live (no scenario has been seen to fail or pass in play). cargo test passes but covers none of this.
E2E: dry-run pass. e2e-gen drafted entries for these tools in e2e_actions.json; I checked them, added the missing soil and stone targets and removed their draft marks. Other tickets' drafts are untouched.
UNTESTED: which aspect and amount the pickaxe shows (only client drawing: photos prove that something is drawn and that it changes with iron 6 blocks in, not that it is the strongest); sounds, sparkles and the smoke spiral; the sword's criticals and enchantments on the extra targets; Fortune on the shovel and axe drops; the 1024 log limit; another player's golem.

JAVA FACTS THE BUILDER MAY MISS
- Shovel: not sneaking, the struck block itself costs no wear, only the others of the 3x3 (ItemElementalShovel:86-124). The spec reads as if each block costs 1.
- Pickaxe: an ore mined for its drop costs no wear, as the spec says of the original; the scenario holds the port to that.
- held attack_damage is the 1.4.7 total from the material's +3 and the vanilla tool bases (sword 4, axe 3, pickaxe 2, shovel 1, hoe none): 7, 6, 5, 4, 1. The vanilla bases are from knowledge of 1.4.7, not from a file in the brief.

MOST LIKELY TO NEED TUNING AT THE FIRST LIVE RUN
- The axe's left-click scenario uses the mouse for 9 ticks, not the break step, since the struck log stays.
- The anvil slot ids 300-302 are assumed from the harness's rule that a container's own slots start at 300.
- The sword's fall scenario assumes the right button stays held through the fall step.
- The straw golem beside the target needs straw_golem_worker, so that scenario waits for the golem tickets.

I did not open the other contract folder.

## Resolution

### 2026-12-28T00:27:47Z · @conductor

Contract A for the five elemental tools: every outlined attribute has a scenario at its level (29 scenarios). Schema and dry run pass; nothing has been played live, because the tools do not exist yet.
