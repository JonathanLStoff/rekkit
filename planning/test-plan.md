# Test plan: how a port proves it is the original

Written 2026-12-26, after three faults in InRustrialCraft 2 got past every check. `planning/harness.md` says how the harness runs; this says what must be tested, by whom, and what each check cannot see.

## What went wrong

| What the player saw | What it is | Why no check saw it |
|---|---|---|
| Gauges do not fill their box | The replaced art draws an arrow or a triangle in a square well. Full, the BatBox's covers 49% of its well; the original's covers 96%. 31 gauges in four mods | `contract-check` skips every replaced texture, contracts record slots but no gauges, and only 8 of about 2,500 scenarios take a photo |
| The generator's progress bar fills and it never burns another item | The bar is the energy store, a red battery in the original, redrawn as a progress arrow. With nothing taking its power the original stops at 4,000 EU too; with a consumer the port burned 4 of 4 coal | The one generator test burns one coal and asks that it is gone. Nothing tests a second item, or what a full store looks like |
| The BatBox takes energy by one side only | Not reproduced: 432 of 432 side and facing pairs were right (BatBox, MFE, MFSU; fed by a box, a generator, a cable; and giving), with four mods loaded, and so were boxes placed by hand | Its contract calls it a `consumer`, and its test looks at two sides of one facing |

The causes behind them:

1. **The builder wrote its own tests.** The role that built a block also wrote its contract and scenarios, so a misreading passed its own test.
2. **Not knowing counted as passing.** A field nobody filled in (`gauges`, `energy`, sides) raised nothing.
3. **Tests stopped at the first success**: one item, one side, one facing, an empty start.
4. **The tools dropped things silently.** `java-show` could not read a class whose `implements` list spans lines (BatBox, MFE and MFSU among them), and `spec-merge` threw away entities and multiblocks. Both are fixed.

## The order of work

1. **Spec, in passes** (`make fleet-parts`), one kind of thing each: entities, block entities, structure gen, biome gen, ore gen, mobs, items, blocks, multiblocks, then `other`. Every Java file is in exactly one pass. `other` runs last and compares everything the Java registers with the outline, with both counts for each kind.
2. **Tests, by two writers who do not see each other's work.** Each writes one contract file per block, item, entity and multiblock, from the Java: writer A in `<id>.contract/`, facts and scenarios; writer B in `<id>.contract_b/`, the facts alone (about 3% of the text, and where the two ever caught each other). What has only level 1 attributes (a gear, an ingot), or what the outline calls `"difficulty": "simple"`, needs writer A alone. `make contract-compare` lists where they differ, the Java settles each, and `ARGS=--merge` adds the facts only one gives. `make fleet-tickets` refuses a plan that builds a block before both are written.
3. **Code.** The builder never edits a scenario. A wrong one goes back with the Java line that shows it.
4. **Run the tests**: one block alone with `python scripts/qa/try.py <id> <run> '"<block>"'` (add `--drawn` for screens), then the suite, then all mods together.

## Proofs

A scenario lists the proofs it gives in `proves`. `make test-gaps MOD=<id> ARGS=--names` lists the machines that lack one; it also checks that the steps could show it.

| Proof | Needed by | The scenario |
|---|---|---|
| `sides` | every block that takes or gives energy, items or fluids | A source on each of the six sides, for each facing: it takes by the sides the Java names and by no other. Then a sink on each side, the same for what it gives |
| `repeat` | every machine that uses up an input | Three or more of the input, the output free: all are used, and the output is what three give |
| `stall` | every machine and store | It runs until its store or output is full and stops where the Java stops; make room, and it goes on by itself |
| `gauge` | every GUI with a gauge | Photos at empty, half and full: `{"expect_photo": {"name": "full", "diff_from": "empty", "gauge": [79, 34, 24, 16], "fill": 1, "grow": "right"}}` |
| `facts` | every block | Its contract says `gui`, `gui.gauges` and `energy`, `null` or `[]` where the original has none |

Beside these, as before: placement by command and by hand, a chunk reload in the middle of work (level 5), hoppers (level 6), all mods together (level 7).

## Rules for a test that can fail

- **See it fail first.** The suite plays each new scenario again without its key action (`run_part.py --control`), and it has to fail. `"control": "why"` in the scenario leaves one out.
- **Start from empty ground, and check that it is.** `/fill` refuses more than 32,768 blocks and changes nothing.
- **Leave room.** A rate measured into a box that filled up reads as 0.
- **Take the number from the Java**, with its class and method, never from the port.
- **Check what must not happen too**: the seventh side, the wrong fuel, the full output.
- **Nothing to compare is a failure.** A check that found no input exits 2, never 0.

## The checks

| Command | Finds | Cannot see |
|---|---|---|
| `make gui-gauges MOD=<id>` | a gauge whose art leaves its well showing, or whose well is elsewhere, against the original's sheet and Java | calls with computed positions (it lists them as `look`), what a gauge means, and any archive but the one it is given |
| `make played MOD=<id>` | scenarios never played as they are now written, failed, or passing without their key action | whether the scenario asks the right thing |
| `make known-faults` | a check that no longer finds a fault it once let through (`make check-mods` runs it) | a fault nobody has met yet: add each new one |
| `make test-gaps MOD=<id>` | machines without a proof, contracts that leave a fact out | whether the expectation is right: that is the second writer's job |
| `make final-run MOD=<id>` | the final tests a script can play, on every block of the mod | the ones it does not play (`planning/final-tests.md`) |
| `make final-tests MOD=<id>` | a final test that was not run, failed, or names a scenario that does not exist | whether a pass written by hand is true |
| `make contract-compare MOD=<id>` | anything the two writers read differently, or only one wrote | a mistake both make |
| `expect_tooltip` | a tooltip line that is missing or drawn see-through, or says something else, on the real screen | letters outside ASCII |
| `expect_photo` with `gauge` | a gauge that does not move, moves elsewhere, or to the wrong length | the art's shape (that is `gui-gauges`) |

Results on 2026-12-26:

| Mod | Gauges read | Broken | Machines without `sides` | Contracts missing facts |
|---|---|---|---|---|
| inrustrialcraft_2 | 29 | 13 | 25 of 25 | 54 |
| rustpower_2 | 42 | 11 | 17 of 17 | 28 |
| equivalent_rust_2 | 4 | 4 | not known | 17 |
| buildrust | 4 | 3 | 12 of 12 | 40 |
| rustyrails | 15 | 0 | not known | 148 |
| thermal_rustpansion | 0 (none readable) | not known | not known | 89 |
| applied_energistics | 0 (none readable) | not known | 13 of 13 | 14 |
| computercraft | 2 | 0 | not known | 8 |

## How faults slip through

Each of these let a fault past a mod whose checks all passed. `scripts/contract_check.py` runs `scripts/crack_checks.py` for the first six.

| The gap | What it let through | What catches it now |
|---|---|---|
| a look proven by the data behind it | the RustBM tracker's needle, the EMC tooltip | `unseen look`: such an attribute needs `expect_photo` or `expect_tooltip` |
| text with no words, a sound that does not exist | the player reads the key; silence, in a harness without audio | `no words`, `silent sound` |
| an id that names nothing | the game drops the whole recipe and only logs it | `names nothing` |
| a screen the code names and no file declares | none of Thaumcraft's nine screens opened; its slot scenarios fill the container by command | `never opens` |
| a screen drawn from a picture nobody made | the alchemical furnace opened as a plain grey box | `no picture` |
| a check that is true before anything happens | "redstone adds the redstone modifier" looked for "redstone", the item its own setblock had put in | `already true` |
| a button nobody pressed | every pattern button of the stencil table was drawn and none could be clicked; the test never opened the screen | `never pressed` |
| a look the block can never have | 50 blocks had models for turned, open or lit, and no such state: they never turned, and the code setting it failed in silence | `no such state` |
| two writers who disagree, and nobody reads it | the demon chest was oak planks to one and a chest to the other; the line stood among 1,123 about wording | `contract-compare` compares facts only, and `contract-check` lists each as `writers differ` |
| a photo that differs by the sky behind it | armour drawn as plain iron "differed from iron_chestplate": drifting clouds and the sea changed 6,457 pixels, 150 were enough | the harness draws no clouds and no chat, and leaves out what moves by itself in the photo compared with |
| a look copied from our own content | demon chest, schematic saver, 21 armour pieces and four mobs looked vanilla | `looks vanilla`, or `"vanilla_look": why` in the contract |
| a mod only ever played beside others | Compact SolRust did not start, and could not be crafted, without IC2 | `needs another mod`, or `"needs_mod": why` |
| "opens" proved by what is inside | the demon chest opened nothing; its test read its items by command | `never seen open` |
| a fault that was printed and released | `never opens` was listed for the demon chest | `release_plan.py` holds a mod with a fault in `crack_checks.SERIOUS` |
| a drop file the game skips | nine ore and crate drop files had a number range the game cannot read, so those blocks dropped nothing | `no drops` |
| a run that played nothing | a drawn run of scenarios that need no screen skipped them all with a warning | `run_part.py` fails: "nothing played" |
| contents never saved and loaded | a machine empty after the world is reopened | `never reloaded`: a block with a screen, energy or a tank needs a `reload_chunk` scenario |
| no way to get it | items only the creative tab gives | `no way to get it`, or `"creative_only": why` in the contract. An item the mod's code names is not reported |
| a number copied from our own code | every Tinkers' tool had the wrong durability and harvest level, and its scenario agreed | numbers come from the original; `scripts/tool_matrix.py` works them out apart from the mod |
| only the usual combination played | an iron pickaxe says nothing of the other 6,858 | `rows` in a scenario; `tool_matrix.py` compares every tool and material |
| a part no mod gives | 34 of RustBM's 35 items could not be made; the game logged it in 119 runs, then the recipes were hidden and it went quiet | `needs another mod` also counts a c: tag nothing fills, hidden or not; the log's harmless lines no longer drown the rest |
| a screen the contract denies | the uncrafting table's contract said it had none, so nothing missed it | `screen denied` |
| art drawn over a slot | the uncrafting table's arrow | `art over a slot` |
| a grey picture nobody colours | darkwood and IC2's rubber leaves were grey in the world | `drawn grey` |
| a guess written as a fact | "leaf sprite assumed vanilla" stood in a note nobody had to read | `"unsure"`, and `vanilla_look` names its source |
| a photo test that passes without the click | clouds alone changed enough of the picture | played again without its key action |
| a test never played | 578 need other mods and were only printed as skipped | `planning/mods/<id>.played.json`, which a release waits for |
| one dimension only | a block of one age seen in another | `expect_dimension` with `save`, `same` and `other` |
| a system with no scenario at all | nodes gave a hundredth of their vis and no altar could be built, behind 173 scenarios of stack sizes | every system in the features file needs a level-4 scenario that uses it as a player does |

## What this does not promise

No set of tests finds every fault. These find the kinds above in every machine they are run on. Still open to a miss: a mistake both writers make, art that fits but looks wrong, timing under load, and mods this repository has not seen. So a person still plays each mod before release, and **every fault they find becomes a new check here, run over all mods, before it is fixed**.
