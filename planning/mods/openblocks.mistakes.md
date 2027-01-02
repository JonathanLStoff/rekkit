# OpenBlocks: Haiku against Opus

Figures of 2026-12-31, before the last full play of all scenarios. Money is list price, from each agent's transcript. The ledger below holds every mistake with who made it and where it was found.

## What is compared with what

Haiku wrote the descriptions of the blocks and items (contracts: facts and test steps), Opus wrote the code and repaired the tests. Only two names (golden egg, Mini Me) were described by Opus from nothing, and seven more were settled by Opus from Haiku drafts. So the descriptions can be compared in money and time, in mistakes only roughly; for code there is no Haiku side.

| | Haiku | Opus |
|---|---|---|
| Descriptions: runs, money | 95 runs, USD 21.87 | 2 runs, USD 6.66 |
| names | 81, and drafts of 7 more | 9 (2 from nothing, 7 from Haiku drafts) |
| money a name | about USD 0.25, although written two or three times | about USD 0.74 |
| agent minutes a name | about 8 | about 4 |
| test scenarios that did not work as written when the game first played them | 231 of 654 counted (35%), the code being right | its own scenarios while coding: 52 of 216 (24%), repaired by the same agent in the same run; golden egg and Mini Me from nothing: 1 of 25 known |
| wrong expectations against the Java | about 15 in the outline and the contracts beyond the test steps, listed below; one (used paint can) reached the code | crane in fire and lava (blocker), four mirrored models, glasses, loot, supports, wrench on guides |

The 24% are not the same test as the 35%: those writers had the game at hand and wrote the hard cases. The 25 scenarios are too few to rest a rule on.

## Money and time of the whole port

| Work | Model | USD | agent minutes |
|---|---|---|---|
| Descriptions | Haiku | 21.87 | 710 |
| Scaffold, asset map and the like | Haiku | 0.26 | 59 |
| Descriptions, settled or written | Opus | 6.66 | 38 |
| Code, played in the game | Opus | about 423 | about 3,540 |
| Proof of 335 statements | Opus | 12.30 | 88 |
| Five independent reviews | Opus | 26.52 | 73 |
| Repairs after them | Opus | 44.30 | 317 |
| Repair of the stop gate | Opus | 2.77 | 93 |
| The lead | Opus | 160.27 | |
| All | | about 698 | |

Agent minutes hold waiting for builds, locks and a computer that was overloaded from 09:44 on 2026-12-30; 68 minutes of the canvas agent were a stuck gate. Do not read them as speed.

## What it says

1. **Money: Haiku is about three times cheaper for a description.** All 90 by Opus would have cost about USD 67 for 22. That is a difference of USD 45, about a tenth of the coding. What the Opus agents spent on repairing the 231 test scenarios was not measured apart; if it was more than that tenth, the cheap tests were the dearer ones. That is likely, not proven.
2. **Time: Opus needs about half the agent minutes a name, but Haiku ran eight at once.** On the clock Haiku was faster.
3. **Mistakes: Haiku's facts held better than its test steps.** Shapes, recipes, numbers and settings were mostly right. The steps failed for the same few reasons again and again: read too early, the player picks the item up, creative mode, a click on the wrong side, names in the wrong form. Nobody can know these without the game, so a second blind Haiku writer did not find them either.
4. **The kind of block did not decide it.** Redstone (28 of 38), trophies (9 of 17), sponges and ropes (15 of 31), sleeping bag with the enchantments (27 of 50) failed most; the guide (2 of 23), flag, sky and donation station (5 of 34), luggage (3 of 20) least. What decides is whether a test needs timing, a hit, a click or a dropped item.
5. **Opus code was good but not faultless, and its own tests did not show it.** The lead's checks found a handful of behaviour mistakes; the five independent reviews then found 1 blocker, 10 major and about 33 minor ones for USD 26.52, two of them proven "right" by a scenario. The reviews were the best spent money of the port.
6. **The lead made mistakes too**, some twenty in the ledger, among them three wrong briefs that the agents caught and one wrong claim to the user.

## The ledger

Decision of the user, 2026-12-29: 1 or 2 Opus agents do the rest; at the end compare cost, time and mistakes objectively.
Cost and time: `py -3 agent_cost.py --csv agent_cost.csv` (exact use from each agent's transcript; the lead is counted apart).
Baseline at the switch (2026-12-30T02:18Z): 99 Haiku runs, 2,848 turns, 724 agent minutes; 5 of them still running.

### Rules of the comparison (fixed before the Opus work starts)
- Same kind of work only: a contract against a contract, code against code. Opus writes the remaining contracts, so contracts are the fair sample; the code step has no Haiku counterpart and is reported apart.
- Unit: cost, minutes and mistakes for one settled name (Haiku: writer A + writer B + settle agent + the lead's repair; Opus: writer + the lead's repair).
- A mistake counts when the Java, the harness code or a run in the game proves it, with where it was found: by the lead before landing, or later (step 3, 4 or 8). The late ones matter most.
- Names differ in size: compare per scenario too.

### Way each name was made
- Haiku trio (A, B, settle): every name committed up to ce81901b.
- Haiku pair settled by the lead: projector, hangglider, hang_glider.
- Haiku trio, after ce81901b: empty_map, height_map, cartographer, guide, builder_guide.
- Haiku pair settled by Opus: golden_eye, golden_eye_entity (planned: luggage, luggage_mob).
- Opus alone: goldenegg, mini_me. Haiku single checked by Opus: explosive, last_stand, flim_flam.

### Mistakes found by the lead before landing (Haiku), from the session's record
squeegee stack size; paint mixer hardness 0 for 1.0; creeper trophy breaking blocks; slab texture names; paint mixer stall proof; invalid key names; world and plot positions mixed; saved-byte checks that can never match (130 in 35 files); inserts with components; raw `setblock 0 0 0`; duplicate scenarios; both glider writers: a chunk reload used as proof of "not saved" (the glider goes along with its player).

player_magnet and mounted_block (landed, then corrected by the lead before any game run): five scenarios with a chunk reload whose outcome is not determined.
Settle agent of the maps: said `Test passed` cannot match the game's reply; the engine does print it (harmless, the replacement works).
Caught by the settle agents themselves (Haiku correcting Haiku): map sprites with wrong names, `Scale\W+2\b`, a 1200-tick wait that proved nothing, six guide facings for three.

Five landed contracts (elevator, elevator_rotating, blockbreaker, block_placer, item_dropper) written in a form whose shape, textures and screen the checks never read: missed by writer A, writer B, the settle agent (Haiku) and by the lead (Opus). block_placer and item_dropper: no reload test, for the same reason. Corrected in 8e0a77d8 by the lead, before any code.

Found by Opus in pairs or files of Haiku (each with its Java line, reports openblocks-settle-eye, -settle-luggage, -mini-me):
- eye: crafted eye fresh for used up (damage 100); flight with stored velocity; tooltip with a name; throw sound at the entity; throws tested in creative; a learn and throw 5 ticks apart against the 20 tick rest; scenarios that pass without the feature.
- luggage: full inventory and use-up tested in creative; a slot clicked with nothing in hand; '10 blocks away' that was 8; overlay asks for an owner, not a name.
- enchantments: name is Unstable; hits without an attacker; wrong armour wear; the blast itself untested; levels II to IV recipe with all emeralds in one slot; `experience set 13 points` refused at level 0.
Left by Opus itself, corrected by the lead: a riding check that answers nothing; blocks counted in one layer; a regex that matches any 64; a chance claimed as 1 in 390000; one missing level-4 scenario; both runs stopped at their context limit with work left.

### First figures, contracts only, list prices (2026-12-30T02:36Z)
- Haiku: 95 runs, USD 21.87, 710 agent minutes, for 81 names settled by the trio or the lead, plus drafts of 7 more: about USD 0.25 and 8 minutes a name.
- Opus: 2 runs, USD 6.66, 37 minutes by the transcript's clock, for 9 names (2 from nothing, 7 from Haiku drafts): about USD 0.74 and 4 minutes a name.
- The lead (Opus): USD 34 in all steps so far, more than all agents together; not split by model yet.
- So by money Haiku was about 3 times cheaper a name, though it did the work two or three times. The lead's claim to the user that it was not efficient was wrong on money.
- Not settled yet: how many mistakes each kind still hides. A run in the game decides (steps 3 and 8): count failures by who wrote the scenario.

### Mistakes found later
Counted by the scenario's writer; the first game run was 2026-12-29 21:3x (materials, 51 scenarios, 45 passed; 4 failures only wait for later groups).
- Short item names in expect_slot / expect_container, 17 steps in 5 files (autoenchantmenttable, pointer, sketching_pencil, donation_station, sprinkler): Haiku writers, missed by the Haiku settlers and by the lead. Found by the game run (Opus builder).
- cursor contract: a setting that does not exist (gadgets.cursorDistanceLimit; the key is cursor.cursorMaxDistance). Haiku writers, missed by the settler and the lead. Found by the Opus builder of base while writing the settings.
- Settings table of the outline: 91 rows / 87 keys counted, 90 / 86 are right. Outline writer. Found by the Opus builder of base.
- Three contracts change settings the original reads only at the start (spongeStickUseCount, doCraneCollisionCheck, explosiveEnchantGrief). Haiku writers. Found by the Opus builder; settled by making the keys live.
- Contracts closed before they existed (mob_blacklist, radio_villager): the lead's script stopped halfway; found by the lead a minute later.
- Radio villager gave the whole list of trades, not one per level: from the ticket (outline writer); the Opus builder doubted it and followed the ticket. Found by the lead.
- Sound file with capitals in its name stops check-mods: asset map (written before the split), copied by an Opus agent. Found by the other Opus agent.
- mob_blacklist scenario summoned a hostile mob in Peaceful: written by the lead (Opus). Found by the game run.
- Texture list lacked about 18 pictures the original uses (sleeping bag, sonic glasses and sound icons, active slimalyzer, glass canvas): list made before the split. Found by the lead comparing the whole jar with the list.
- `damage` step used as a real hit though it heals afterwards: 11 scenarios (heal 2, last_stand 8, explosive 1). heal and last_stand by Haiku writers, last_stand and explosive checked by Opus, all missed by the lead. Found by the Opus builder in the game.
- A block pattern that can never match a plain block (air, stone, dirt, heal ...): up to 79 checks in 11 files (heal, block_placer, blockbreaker, elevator, elevator_rotating, grave, item_dropper, mounted_block, sponge, spongeonastick, trophy). Path: world coordinates in a fill command. Haiku writers of both sets, missed by settlers and lead. Found by the Opus builder (heal, path) and by the lead looking for the same elsewhere (the other ten).
- Six tickets given to one agent: it ran out of budget with nothing proven and a broken build left behind. The lead's (Opus) mistake.
- heal, ladder, path played (2026-12-29 ~23:00): 12 scenarios, 5 were wrong as written (health read before the client had it, exact ticks by `wait`, two unknown commands, a picture taken while falling): Haiku writers. 6 statements had no scenario: Haiku writers. Found by the Opus builder; the lead's own four new ones had 3 mistakes (facing, distance, refused command), found by the game at once.
- Opus builder of heal ran a tool without a mod's name and changed three contracts of another mod; restored by the lead.

### Proposed split for the next mod's first steps (approved by the user 2026-12-29; now .agents/at-scale.md)
Outline and grouping: Opus. Simple items: one Haiku writer. Ordinary blocks: two Haiku writers and a Haiku settler. Hard ones (creatures, followers, screens, enchantments, chance): Haiku drafts, one Opus check. Opus checks one finished sample of each group first. A fresh main session for each large step. Estimate USD 0.40 to 0.45 a description (all Haiku 0.25, all Opus 0.74). Confirm the hard list with the failures in the game, by kind of block. Decided by the user: coding stays with Opus.

### Conditions that changed
- 2026-12-29 ~22:50: Opus agents got 500k context / 3M billed / 250 turns instead of 200k / 500k / 60 (the user). Before that three of four coding agents stopped with work undone.

### Redstone group (bear trap, big button, target, village highlighter), first game run, 2026-12-29
- Tests by Haiku writers (settled by Haiku): 28 of 38 scenarios failed as written; code correct in each. Kinds: summon form (12), comparator turned round (4), click on the wrong side (3), read too late for a 5-10 tick effect (9), wire without support, half block off, village under the plot, whole picture compared. Same click mistake in 10 more scenarios of 6 other contracts, comparator in 1 (tank).
- Haiku asset copy: 1 picture missed (drawingtable.png), on top of the ~18 found before.
- Opus code agent: 0 behaviour failures left in the game when it reported; run ended by the 3M budget with all four blocks written. Outline mistakes it found: 2 (support rule missing; "fall distance" for walked distance).
- Lead (Opus): 2 mistakes in own new tests (photo overwritten by expect_photo; item count within the player's reach).

### Simple group, second half (scaffolding, rope ladder, sponge, sponge on a stick), 2026-12-30
- Tests by Haiku: 15 of 31 failed or were unreliable as written (wrong slot, creative wear, water flowing back, ticks counted across steps, wrong sum for the decay, player's pickup). Code right in each.
- Haiku outline: 1 misleading line (rope ladder "stack would drop to 1"; the Java hangs all three).
- Opus code: 0 behaviour failures left when it reported. Missing scenarios it added: 7.
- Checker (pack_mod.py) lacked two engine keys: nobody's of this port.

### Transport group (elevator, rotating elevator, fan) and the XP orb, first game run, 2026-12-30
- Tests by Haiku: 15 of 49 (transport) and 4 of 4 (orb) failed as written; 4 more passed without proving anything (3 fan controls, blade turns). Code right in each. Same kinds then fixed ahead in later groups: 9 id/components order, 7 NoAI mobs, 3 world positions, 17 summons without UUID.
- Haiku outline: 5 wrong lines (fan base centre, elevator head room, id: rules, orb bounce, orb hook).
- Lead (Opus): decision 19 (kind in `damage`) was wrong for this engine: hooks cannot write such a stack. Cost: a rework of the elevator, 13 contracts. Found by the Opus code agent's own test, no contract had it.
- Opus code: 1 loose sentence in a report (fan cone), code right.

### Tank and bucket (first half of XP), 2026-12-30, tank not finished
- Tests by Haiku: 6 of 25 (tank, tank_item) failed as written with the code right or not at fault: 2 poured too few buckets, 1 read a digit of the player's name, 2 broke rock with a bare hand and missed the picked-up drop, 1 put an empty tank beside a full one. 3 more ask `inventory` for a name or tooltip it does not give.
- Opus code: 1 behaviour failure left when it reported: a broken tank lost its fluid (wrong form of `source` in the loot table). It reported the wrong symptom ("drops nothing"). Found by the lead with one run.
- Opus code: 1 unproven: a double fill seen once, 0 of 4 on replay.
- Budget: ended by the 3M limit with 8 beads.
- Fixed ahead in later groups, tests by Haiku: 31 whole-screen picture comparisons, 3 pictures judged after the next change to the world.

### Hand items, first half (slimalyzer, pedometer, tasty clay, wrench, devnull), 2026-12-30
- Tests by Haiku: 15 of 38 failed or proved nothing as written with the code right (5 shift held, 3 eaten in creative, 2 read `damage`, 2 walk not reset, 1 looked at the wrong picture, 1 button let go before the look, 1 chest without a window). 1 more cannot pass: the original's wrench recipe is the one of iron bars.
- Haiku outline: 2 wrong lines (brick ahead instead of behind, inventory x 55), 1 wrong count (wrench iron x9), 1 wrong in the contract (flag turns).
- Opus code: 2 behaviour failures left and reported by itself (wrench on the top of a target, /dev/null does not place a block with data), 1 debug line left in. 0 found by others.
- Lead (Opus): 2 big button scenarios counted as finished but never played (they pass); output filter hid the line "NOT A PASS"; one wrong explanation of the button test before the right one.
- Haiku agent earlier: bead gadgets-bricks was closed although its files were stubs.
- Budget: ended by the 3M limit with 12 beads.

### XP group finished (tank, bucket, XP drain, XP shower), 2026-12-30: 50 scenarios pass
- Tests by Haiku: 6 more of 15 (xpdrain 5, of them 1 proved nothing; xpshower 1) wrong as written with the code right; 3 tank names and tooltips asked a command that does not give them.
- Opus code, first agent: 1 behaviour failure left (broken tank lost its fluid: 3 mistakes in one loot table), 1 more found by the second agent (tank light not seen by the player). Second agent: 0 found so far.
- The doubled pour was no fault of the code: the test computer held one click 0.31 s.
- Transport agent: 1 rounding fault in elevator_rotating (exactly between two sides), found by reading by the XP agent.
- Second agent stayed inside its budget with 11 beads.

### Hand items, second half (bricks and their key, cursor, sonic glasses; wrench and /dev/null finished), 2026-12-30
- Tests by Haiku: 7 of 16 failed as written with the code right (6 cursor: aim at a face nobody can see, fall to death, xp set refused; 1 damage that armour does not take). 1 attribute without a scenario.
- Opus code: 0 behaviour failures found when checked. It fixed the 2 the first agent had left. Inside its budget with 9 beads.

### Decorations, first half (flag, sky, donation station), 2026-12-30: all their scenarios pass
- Tests by Haiku: 5 of 34 failed or were unreliable as written with the code right (2 patterns that cannot match, 2 waits, 1 tooltip). 1 wrong text in the contract (the donate button's text invented; the original says 'Donate to the author', greyed), 1 name the original does not have.
- Opus code: 0 behaviour failures found when checked; it followed the contract's invented button text. Found and fixed: the rounding fault in 4 finished blocks (written by the Opus agents of redstone and transport).
- Lead: the setting was named wrongly in the order (displayAllFilledTanks); the agent followed the Java.
- Inside its budget with 8 beads.

### Breaker, placer, dropper, second half of the brick key, 2026-12-30: all their scenarios pass
- Tests by Haiku: 7 of 38 failed or hung as written with the code right (1 sum wrong by one, 1 expectation against the Java: placer empties a bucket, 1 pattern, 2 screens without a window counted twice for the two containers, 1 full chest that was not full, 1 screen for the breaker). Plus 1 name used twice, so the runner counted two as one. Outline: 2 wrong statements (bucket, clicked face).
- Opus code: 0 behaviour failures found when checked. It wrote the shared list with content-gen instead of Edit; nothing was lost.
- Inside its budget with 8 beads: 320k context, 103 calls, 44 minutes.

### The 25 trophies, 2026-12-30: all their scenarios pass
- Tests by Haiku: 9 of 17 failed as written with the code right (tool missing, camera, waits too short for cooldowns of 10 ticks, creative does not burn, egg picked up; 1 expectation against the Java: mushrooms on lit stone). Outline: 3 wrong statements (arrow speed 40 for 1, pickup delay 40 for 10, "the engine cannot draw a mob", which would have cost 25 hand-made models).
- Opus code: 0 behaviour failures found when checked. One judgement of its own: the ender pearl starts 0.9 above the floor, not 0.5.
- 15 beads in one run, inside its budget: 218k context, 178 calls, 56 minutes. The question "can the engine draw it?" first saved five tickets of about 90k tokens each.

### Cannon, flying items, info book, lore, 2026-12-30: all their scenarios pass
- Tests by Haiku: 12 of 31 failed as written with the code right (6 of 7 for the flying item: wrong place in the data, wait not exact; 4 of the cannon, 2 of them expected a default aim the Java does not have; 1 of the pointer; 1 of the book: inventory read too early). Ticket: 1 wrong statement (bounce in water; it is lava).
- Opus code: 0 behaviour failures found when checked.
- Ran out of its 3M tokens with 9 beads: 315k context, 181 calls, 68 minutes. Three beads "partial" only because the last run was refused; the lead played it. Left its temporary contract behind for the same reason.

### Imaginary blocks, glasses, eraser, 2026-12-30: all 58 scenarios pass (im1-im5)
- Tests by Haiku: 16 of 58 failed as written with the code right (6 remainders read in the crafter, 2 use_item lets go of shift, 3 replies without the text looked for, 2 places out of reach or hidden, 1 stairs direction, 1 number read wrongly, 1 view without glasses); 1 of them expected against the Java (pencil and paper). Outline: 4 wrong statements (entity in the way, step sound, loot weight, dyed layer). Rope ladder: 1 test unsteady since its group (item washed off the platform), found now.
- Opus code: 0 behaviour failures found when checked. Broke two working rules (sed on lib.rs, formatter over the whole crate); nothing was lost.
- 16 beads in one run, inside its budget: 197 calls, 80 minutes.
- Lead: the wrench's first replay used an old data build and failed for that reason only.

### Lost time: canvas agent finished at 06:46, handed in at 07:54 (68 minutes waiting; take them out of its working time in the comparison)
- Cause: the stop gate checks the whole mod; the imaginary agent (Opus) left src/imaginary/colours.rs unformatted and was itself not checked. The canvas agent (Opus) waited for the owner, who had already finished at 07:06.
- Lead: saw the follow-up about it at 07:08 and the unformatted file at 07:21 and did not act; the user noticed the stall.

### Paint, first half (canvas, glass canvas, can, brush, squeegee), 2026-12-30: 32 of its 43 scenarios pass (pa1-pa6), 11 name or drop the stencil item and wait for it
- Tests by Haiku: 16 of 43 failed or were unreliable as written with the code right; 4 of them expected against the Java (last dip, stone, bare hand, vanilla sponge).
- Opus code: 0 behaviour failures found when checked. Two of its corrected scenarios were still chance (item radius, bucket picked up or not); mended by the lead.
- 12 beads in one run, inside its budget: 201 calls; working time 76 minutes, then 68 minutes held up by the gate.

### Guide and builder guide, 2026-12-30: all 24 scenarios pass (gu1, gu2, gu4, gu6, gu7)
- Tests by Haiku: 2 of 23 wrong (wrong button because the north face is mirrored; bare hand against the Java's rock). 1 more passed without testing what it says (cubes): replaced.
- Opus code: 1 behaviour mistake found when checked (tooltip colour as a decimal number, original %06X); it found and mended two of its own while playing (cubes and flame invisible).
- Lead: my first replacement test aimed wrongly and passed once because of a falling leaf; found by looking at the pictures.
- 9 beads in one run: 198 calls, 65 minutes.

### Paint, second half (stencil, drawing table, paint mixer), 2026-12-30: all scenarios pass (pstD, pq1-pq5); two need a quiet computer (click held 1-4 s)
- Tests by Haiku: 25 needed corrected steps (creative player, insert ignores slot rules, dropped item picked up), 1 proved nothing (slot refuses a stone); none expected against the Java. Two gauge tests measured for the wrong window height (test writer's `size` missing; the Opus agent did not find it, the lead did).
- Opus code: 0 behaviour mistakes found when checked against the Java. It kept a quirk of the original (slider), which the user then changed.
- 8 beads in one run: 241 calls, 129 minutes, over its 3M budget (3 beads handed in as partial, all three finished by checking, not by code).

### Hang glider, first agent, 2026-12-30: partial after 3.4M billed, 204 calls, 128 minutes
- Built on an engine call that does nothing (teleport of a declared entity) and found it late; last edits not compiled at hand-in. A second agent finishes it.
- The computer was at full load from about 09:44 local (other projects): one build took 35 minutes. Do not compare times after that with earlier ones.
- Second glider agent: 81 calls, 79 minutes (much of it waiting for builds and runs), 254k context. Finished the code; two of its six runs were lost by its own test (pause menu stops ticks). The lead played the last runs (gl12, gl14) and lost two to own mistakes (a `^` in the pattern; the key L opens a screen that pauses).
- Glider tests by Haiku: 6 of the contract's needed corrected steps (server ticks as clock, landed before the measurement), none expected against the Java.

### Luggage, 2026-12-30: 8 beads in one run, 210 calls, 113 minutes, 230k context, no partial
- Found and fixed itself: doubling by the game's one-tick picture item; an original bug (creative player with a full inventory loses everything).
- Found by the lead's extra test: the screen stays open after the luggage is gone (the Java closes it: ContainerLuggage 16). One real behaviour mistake.
- Tests by Haiku: 3 of 20 needed a picture step, none expected against the Java.
- Second run of the luggage agent: used the rest of its budget for nothing (17 calls). Its report said the trip to the Nether had passed; it had never been played (false claim). Corrected test passes.
- Screen fix by a fresh agent: right at the first try; its report was exact, with run names.

### Paint mixer slider (user's wish), 2026-12-30: 30 calls, 936 s, no mistake

### Graves, 2026-12-30, first agent: 8 beads, 178 calls, 81 minutes, 3.17M billed, ALL partial: nothing played
- Its only run was started with a wrong option and gave no result; it was stopped before it read why. It said so plainly.
- First replay by the lead: 24 of 31 passed, 7 failed (causes: see the second agent).

### Sleeping bag, Explosive, Last Stand, 2026-12-30: 8 beads, 241 calls, 120 minutes, about 3.3M billed, all marked partial by the budget
- Code against the Java: no mistake found by the lead. 
- Its one open failure ("wearer dies") was a fall: its own test let the pig's hit push the player off the platform.
- Corrected scenarios were not in the reports as JSON, only in a scratch file; the budget closed the shell first.
- Tests by Haiku: 27 of about 50 could not pass as written (`ctl player`, `state.sleeping`, "function" key, push off the platform); one expectation changed (cost of level 3, engine limit).
- Harness, not an agent: survival before the platform exists; a stall of 2 s killed the player. Fixed in run_part.py.

### Graves, second agent, 2026-12-30: 124 calls, 81 minutes, 357k context, 3M billed, all 8 beads marked partial by the budget
- Fixed one real behaviour mistake of the first agent: a second `/ob_inventory restore` doubled the items (Java: same slots, nothing changes).
- The 7 failures of the first replay: 6 were tests that could not pass as written (Haiku), 1 was code (cave air did not count as air).
- It reported two possible losses honestly as unclear; both were the test player picking things up or a throw off the platform.
- Did not paste its scenarios as JSON and left its zz file: the lead merged them.
- Its own scenarios: 4 of 24 failed at the lead's replay for reasons in the test (pick-up, name list not open yet), none in the code.
- The lead found no mistake against the Java.

### XP bottler and vacuum hopper, 2026-12-30: 9 beads, 170 calls, 117 minutes, 241k context, 3M billed, all marked partial by the budget
- Code against the Java: no mistake found by the lead. One missing original behaviour (falling cannon items are caught) came from the LEAD's brief ("leaves it alone"), not from the agent.
- Its open question (956 counted for 640) was the harness: `break` counts merging stacks twice; a plain chest shows 927 for 640. Ground + picked up is 640 both times.
- Tests by Haiku: 10 of 27 contract scenarios could not pass as written (orbs taken by the player, chest in the way, gauge frame, `insert` after `data merge`, moving bar); none expected against the Java.
- Scenarios were again not in the reports as JSON; the lead merged them from its scratch script. New rule in the briefs: leave the zz file, cleaned up.

### Maps part 1 and the cartographer's flight, 2026-12-30: 8 beads, 153 calls, 116 minutes, 174k context, 3M billed, all marked partial by the budget
- Code against the Java: no mistake found by the lead in the store, recipes and flight. Report exact, with run names and builds; it did not count a cut run.
- Found three mistakes in Haiku's outline (chunk order, middle row, in front of the owner). The first had led the LEAD to a wrong decision (`openblocks-maps-decide`).
- Its reports used `description` instead of `why`, without a type.
- Tests by Haiku: 7 of 24 could not pass as written (harness does not see mod entities; a wait missing).

### The lead, 2026-12-30 afternoon
- Slowed the clock for all test clicks to stop double right clicks; that lost LEFT clicks on entities. Cost two plays (jl7, jl8), found within ten minutes; both agents were told. Only right clicks are slowed now.

### Auto anvil and flying items, 2026-12-30: 7 beads, 114 calls, 78 minutes, 342k context, all 7 done within the budget
- Code against the Java: no mistake found by the lead (anvil rules, counter, sides, hopper).
- Left its zz file cleaned up; report exact, named what was not tried (torches, other mods' anvil rules).
- Tests by Haiku: 6 of 17 contract scenarios corrected (price of level 3 instead of today's level 1, look too late, wrong slot).

### Found late by the improved contract check, 2026-12-30
- XP shower (Opus, group xp, 02:13): model uses the wrong picture (`block/xpshower` instead of the 32x32 `models/xpshower`), so its texture coordinates are wrong too. The lead had looked at the picture and let it pass.
- The check itself was blind to every model whose parent is `block/block` (18 models): a tooling gap, not an agent's.
- Lead's gap tests: 7 of 15 could not pass as written (view off the platform, photo step that does not count, particle names).
- Outline by Haiku: "no neighbour chain" for the sponge was wrong (setBlockToAir notifies neighbours); the port (Opus) follows the Java. Found by the lead's gap test qa1/qa9.

### Maps part 2 (cartographer's mapping and look, projector block), 2026-12-30: 5 beads, 138 calls, 119 minutes, 181k context, 3M billed, 2 beads done, 3 partial by the budget
- Code against the Java: no mistake found by the lead. Found two mistakes of Haiku's outline (80 instead of 96 ticks, eye direction) and one wrong picture part.
- Report: one false claim. "Right click opens the screen ... mj4 and mj6" for its corrected scenario, which is in no run's log (the sister scenario passed in mj4). It also dropped the stone step of the contract, and said so. The lead restored and played it (qb3).
- Own tests that could not pass as written: 1 of 22 (light under the open sky).
- Reports of 4 beads not written: the budget was used up. New rule in the brief: write them while 500k are left.
- Lead: one wrong slot number in the corrected scenario (qb2).
- Somebody (one of the two running agents) wrote the creative tab file anew in another layout: 2 lines became 900. New rule: never write a shared file with a script.

### Auto enchantment table (Opus), 2026-12-30: 5 beads, 122 calls, 68 minutes, all 5 done, reports written in time, 2 builds of 5
- Code against the Java: no mistake found by the lead (level formula, power, cost, a book losing one enchantment, slot rules, order of the steps in a tick). It found one mistake of Haiku's outline (order of the tabs).
- Own mistakes in build 1, seen by itself in pictures and fixed in build 2: the book was missing in the world, a label read "%s".
- Tests that could not pass as written: its own about 5; Haiku's contract 8 (wrong checks, no wrong expectation).
- Report: every claimed run holds the claimed result. Not proven parts are named.
- Lead: staged broken fragments of another agent's lib.rs with a line filter; seen before the commit.

### Sprinkler (Opus), 2026-12-30: 5 beads, 95 calls, 38 minutes, 341k context, all 5 done, reports in time, 2 builds (the first did not compile)
- Code against the Java: no mistake found by the lead. It added what the material water means (farmland, lava, pistons), which outline and contract had left open.
- Own tests that could not pass as written: 1 of 28. Haiku's contract: 4 of 13 (timing: first read after tick 20).
- Report: every claimed run holds the claimed result; differences and unproven parts named.
- The check called 4 real tests placeholders: the lead widened the rule.

### Projector's floating map, model, screen, XP shower picture (Opus), 2026-12-30: 4 beads, 126 calls, 67 minutes, 363k context, 3M billed, 4 builds; reported partial (budget used up before it read its last results)
- Code against the Java: no mistake found by the lead (planes, order of water over ground, mirrored button, trackball, marker, model).
- Own tests that could not pass as written: 2 of 12 (a colour range, a picture region on the wrong slot).
- Report: honest; it named what it had not seen. All of build 4 passed when the lead read it, but for one wrong region.
- **Lead's false claim:** run qb1 (projector's light, boxed in) had FAILED with three missed checks; the lead wrote it down as passed, told the user so and committed the test. Found by pj13. Cause: light also came in at the open sides of the half-high projector. Corrected, seen passing in pj14. All other runs of the lead (qa1-qb3, mj7, mj8) checked again: no other false claim.

### Luck, registry, commands, inventory pranks (Opus), 2026-12-30: 5 beads, 90 calls, 39 minutes, 313k context, 1 finished build; 4 done, 1 partial (needs two players)
- Code against the Java: no mistake found by the lead. It found one mistake of Haiku's outline (the bane also takes buckets, saddles, potions), which stood there as "the conductor's answer": the lead's own mistake too.
- Own tests that could not pass as written: 6 of 21.
- Report: every claimed run holds the claimed result.

### Crane part 1 (Opus), 2026-12-30: 7 beads, 182 calls, 67 minutes, 282k context, 4 builds; budget used up, all 7 partial
- Found by itself, fixed but not built: the right button moved nothing in any build played (on_use_tick names no entity for the acting player).
- Code against the Java: no mistake found by the lead. Lead's runs crx1 to crx10 on the build with the fix: 40 of 40 seen passing.
- Own tests that could not pass as written: 7 (line length carried over between scenarios, a stone in the magnet's way, blinking picture, items picked up before the count, /tp does not move a mod's entity, y -500, drop not collected). Cost the lead about 10 runs.
- Report: honest (named what was not proven and two passes that prove nothing).

### Lead's own mistake, 2026-12-30
- Commit eed398e5e (luck) held hooks/src/lib.rs with lines in wrong places: the staging helper used --recount with zero context. The build came from the working tree, so no test saw it. Found by rustfmt on the staged file at the next commit, repaired in 4964ebea6. Now: stage_group.py plus rustfmt --check on the staged file each time.

### The other thirteen pranks (Opus), 2026-12-30: 4 beads, 115 calls, 52 minutes, 357k context, 2 builds; all done
- Code against the Java: no mistake found by the lead. Found by itself in the game: sheep-dye said "failed" when the colour stayed the same.
- It found a mistake of Haiku's outline: the squid rides the player, not the player the squid.
- 48 own scenarios, all seen passing; first try of 17 failed because of the trial or the one bug.
- Report: every claim checked holds.

### Golden eye (Opus), 2026-12-30: 6 beads, 120 calls, 64 minutes, 365k context; all done
- Code against the Java: no mistake found by the lead. One difference reported by itself and kept as a ticket (golden-eye-horizon): a nearer village can be passed over; to be repaired.
- It found 4 faults in the older contract (written in step 1/2 by Haiku): one picture test that passed with nothing drawn, two that could not work, one that stops the run.
- 30 own scenarios, all seen passing; its trials named two contract files that do not exist (lead moved them).
- Report: every claim checked holds; its doubt about the crane's y -500 test was already settled.

### Crane part 2, drawing and last ends (Opus), 2026-12-30: 4 beads, 119 calls, 64 minutes, 356k context, 3 builds; budget used up before the last two runs were read, all 4 partial
- Code against the Java: one difference, and it is the outline's (Haiku): "full brightness" for a carried block; the 1.0F is the colour factor. The writer followed the outline here without reading how the game lights an entity.
- It found one mistake of the outline itself: the first-person line ends over the eyes, not over the feet.
- 17 own scenarios, all seen passing (cc3e to cc3g); 7 of them failed at first because of the trial.
- Report: honest (said itself that the last two runs were not read, and which photo was overwritten).

### Lead's own mistakes, 2026-12-30/31
- Two crane scenarios corrected by the lead left the line long for the next ones; twelve scenarios read any animal of the world instead of the test's own. Both looked like a fault of the crane until the trace was read.
- A line in a closing command would have closed an unrelated engine ticket with no reason; auto mode stopped it, nothing was closed.

### Seven small leftovers (Opus), 2026-12-30: 7 beads, 58 calls, 40 minutes, 279k context, 4 builds; all done
- 3 needed code, 4 were already right and only got their proof. Lead found no mistake in the code.
- 13 own scenarios, all seen passing; 3 failed at first because of the trial. One was named "fix" though no old one exists (lead renamed it).
- Report: every claim checked holds.

### Golden egg and Mini Me (Opus), 2026-12-30: 7 beads, 165 calls, 88 minutes, 3 builds; budget used up (3.07M billed) before the last run was read
- Code against the Java: lead found no mistake (stages, lift, fall, hatch, tasks, model, star, skin, saved forms).
- 31 own scenarios, all seen passing at least once; 11 had failed before (trial faults, one real: health cut from 10 to 8 at every load by the wolf template, repaired). One old contract scenario (swimming) read its start too late; lead corrected it.
- Broke two rules of its brief: ran content-gen over the creative tab, patched lib.rs with a script; both said by itself and repaired.
- Report: honest; lists what it had not seen.
- Egg, replay on the final build (eg1 to eg5, 21 played): 19 ok; 2 failed because of the trial (items fell past the hovering player; the hatched mini me had 900 ticks to walk off the platform). Lead corrected both.

### Creative tab and names (Opus), 2026-12-30: 1 bead, 85 calls, 28 minutes, 266k context, 3 data builds; done
- Found mistakes of earlier writers: 16 flags instead of 1 (outline, Haiku), four empty maps that all act as scale 0 (Opus, luck/maps group), two items the original hides shown in the search, three names not the original's, order.
- Its own first scenario passed though the maps were broken; it saw it in its own photo and made the scenario stricter.
- 9 scenarios, all seen passing. Lead checked flag, sky and order: right. Report honest.

### Proof of the 335 untested statements (Opus), 2026-12-30/31: 1 bead, 153 calls, 88 minutes, 298k context, 5 builds; done
- 137 proven by unit tests, 105 by scenarios that were there, 48 by 43 new scenarios (all seen passing in their last run), 29 by reading, 2 left for a person.
- Found: a luggage that finds no way never jumped to its owner (Opus, luggage group; mended). 13 wrong sentences in the outline (Haiku), 1 wrong tab order.
- Failures of its own new scenarios before they passed: about 12, all faults of the tests (timing, place, picture region).
- Lead's sample of 22 rows: all held.

### Lead's own mistake, 2026-12-30
- Misread ticket contract-hopper-keeps and changed a right scenario into a wrong one; seen in the run, taken back.

### Atlas names, sky tint, crafted map (Opus), 2026-12-31: 3 beads, 98 calls, 56 minutes, 332k context, 2 builds; all done
- Its first repair of the map recipe did not stack in the game (int instead of byte); seen in its own run, mended.
- Doubted its own bead (the tint may never have shown in 1.7.10) and said so.

### Independent review 1 of 4 (Opus), 2026-12-31: 80 calls, 15 minutes, 190k context; transport, redstone, simple, gadgets, world, decor
- 0 blockers, 4 major, 7 minor follow-ups. All these groups are Opus code on Haiku contracts. The lead checked wrench, support, /dev/null, cannon, bricks: right.

### Independent review 2 of 4 (Opus), 2026-12-31: 96 calls, 15 minutes, 215k context; paint, imaginary, guide, glider, base
- 0 blockers, 1 major, 7 minor. The major one (used paint can refused by the mixer) comes from the contract (Haiku: "a paint can with damage 0"), taken over by the code (Opus) and proven by a scenario: the scenario proved the mistake, although the outline's Hazards had it right.

### Independent review 3 of 4 (Opus), 2026-12-31: 70 calls, 13 minutes, 143k context; machines, xp, enchant, luggage
- 0 blockers, 1 probable major (cost of a full luggage among items, to be measured), 3 minor; machines and enchant without a finding. Lead checked tank, water, lead: right.

### Independent review 4 of 4 (Opus), 2026-12-31: 63 calls, 12 minutes, 175k context; maps, death, crane, egg, eye, sleep
- 1 blocker: fire and lava break a carried block (Opus, crane part 1; two scenarios proved the mistake). 1 major: the wrong set of blocks is lifted: LEAD's own mistake (answer 4, "render type 0 is every full cube"). 6 minor.
- All four reviews together: 309 calls, 55 minutes, 1 blocker, 7 major, about 24 minor. They found what the contracts' scenarios (1340 in the files on this day) had not: in two cases (used paint can; fire and lava) a scenario proved the mistake.

### Repairs after review 1 (Opus), 2026-12-31: 10 points, 103 calls, 58 minutes, 358k context, 3 builds; stopped by the budget (3M billed), report honest
- 29 trials pass in their last run. Its own mistakes on the way, all seen in its own runs: rope ladders doubled by the placer, ladder and /dev/null rules one try each.
- Old scenarios not replayed by it; the lead did (194 without clicks, build 2cb536e0586b): 5 failed, none a fault of the code: player picks the drop up (flag, ladder, path), bricks now lie in the grave as in the original (tasty clay; the test is older than the graves), ladder climbing passed on the second try.
- Frame rate question settled by the lead: 140 x 140 active sky blocks 28.8 fps against 30.0.

### Repairs after review 4 (Opus), 2026-12-31: 6 points, 76 calls, 58 minutes, 324k context, 1 build; done
- 18 trials pass. Corrected the lead's brief: the original does not place a block into lava. Replayed the old scenarios itself.

### Repairs after reviews 2 and 3 (Opus), 2026-12-31: 10 points, 142 calls, 102 minutes, 146k context, 3 builds; done
- 37 trials pass in their last run (checked in the logs). It named what it did not replay.
- It doubted a finding of review 3 that the lead had passed on unchecked (luggage never enters water). It was right: the luggage uses the game's own follow task, which switches the avoidance off. Mistake of the reviewer (Opus) and of the lead (Opus); cost: one build and about 6 runs, then a second round.
- Harness fault found on the way: a `screen` query without a window hangs the game (14 of 19 cases; 337 of 337 fine with a window). run_part.py now plays such scenarios with a window.

### Review 5 (Opus, read only), 2026-12-31: what the first four did not look at, and the repairs; 110 calls, 19 minutes, 125k context
- 12 findings: 3 major (four models with left and right swapped, worn sonic glasses a sixth too small, chest loot far too rare), 9 minor. Nothing wrong found in the repairs of 80b451427.
- The three major ones were all written by Opus agents; photos of them had been looked at (by them and by the lead) without the swap being noticed. Lead checked: mirror flag after addBox in all four Java models, scale 1.2 in ModelSonicGlasses.

### Replay of older click and photo scenarios after the repairs (rd0-rd7, build c16aa0d3d3e9, two agents working beside it)
- 3 failures in 8 parts: two cursor scenarios (pass when repeated, cu1), one cartographer scenario (the hit missed; to be repeated). One run froze at a guide scenario; the 11 guide scenarios pass alone (gd1). Three parts were cut at 560 s.

### Leftovers of the repairs (Opus), 2026-12-31: 4 points, 57 calls, 28 minutes, 168k context, 2 builds; done
- 8 trials pass in their last run. Its own mistakes: a time limit of its own cut run fx9d; one trial clicked a hopper.
- Corrected the lead's brief: /dev/null ends a click where the block has no room (ItemDevNull 56-78), the lead had read only the second method. Second wrong brief by the lead in this round (the luggage in water was the first), both caught by the agent before landing.
- Replay complete (rd0-rd11, rl, rld, dv; 259 with a window, 53 without): 6 failures in all, none a fault of the code: 2 cursor clicks lost, 1 hit missed, 1 frozen run, sprinkler read a tick too early, crane line's picture limit met by moving water (66 for 60 pixels). Each passes when repeated or corrected.

### Repairs after review 5 (Opus), 2026-12-31: 12 points and one more, 99 calls, 44 minutes, 338k context, 2 builds; done
- 14 scenarios, all pass in their last run; photos of cannon, grave, mixer, piggy, glasses, trophies looked at by the lead: right. Two of its trials failed at first by its own mistakes.
- Corrected the lead's brief: 8 to 11 rolls in a mineshaft chest, not 8 to 12 (Forge's upper bound is exclusive, from memory).

### Review 6 (Opus, read only), 2026-12-31: drawing and models nobody had opened, and the repairs after review 5; 84 calls, 17 minutes, 245k context
- 0 blockers, 0 major, 7 minor: the paint can's sides, five icons turned the wrong way, the glider in the hand. Nothing wrong in the repairs of 9cb604b9e. The mistakes thin out: 1 blocker and 10 major in the first five reviews, none here.
- The paint can's sides were wrong in the contract already (Haiku) and taken over by the code (Opus).

### Repairs after review 6 (Opus), 2026-12-31: seven points and three checks, 67 calls, 39 minutes, 258k context; done
- 5 new trials pass, 27 older ones pass again; the can and icon trials fail on the old build, as they should. It found one more icon (projector) a quarter off.
- One failed run by a badly chosen measuring spot of its own.
- The wrong wording stood in the contract, the attribute and the outline; the lead corrected all of them.

### Found by the user while playing, 2026-12-31
- The info book's page of the fan has no picture (also auto anvil, sprinkler, vacuum hopper): the page draws the placed block's model, which is empty where a renderer draws the block. Made by the info book's coding agent (Opus). Neither its trials nor six reviews saw it: nobody had looked at every page.
- The showcase world held the golden egg, which wrecked it (tooling, `scripts/play.py`; the egg itself does what the original does).
- The guide's shape flickers with glass placed in it. The slabs that carry the drawing lie on the faces of the blocks (assumed; being checked). Made by the guide's coding agent (Opus); its scenarios had no glass.
- In a village the highlighter powers itself through the block under it, so its lines show without redstone. It had been noted as an accepted difference by the lead (decision 17 of the groups page and openblocks.differences.md), although the guide book says otherwise.
- For a frame a placed trophy is drawn as a zombie pigman: the client draws the default kind until the server's data comes. Found by the user while playing (2026-12-31); no test looks at the first frame of a placed block.
- The user's play of everything without a page in the book (2026-12-31): the trophy's first frame was the only fault. A Mini Me that carries its owner seemed to stand still; it sets off about every 18 seconds, now tested. The cartographer needs the mod's own empty map; the game's own becomes the game's own map, now tested.
- Agents of 2026-12-31: translations (52 calls, 20 min), info book pictures (97 calls, 68 min), switches (141 calls, 134 min, mostly waiting for builds and runs beside others). Two agents in one worktree: the gate of one stopped at a file the other was still editing.

### Repairs of what the user found (Opus), 2026-12-31: guide among glass, highlighter, sonic glasses, first frame of a trophy; 133 calls, 118 minutes, 325k context, 2 builds; done
- 8 new trials pass; 4 of the 5 drawn ones fail on the old build, as they should. The first frame could not be photographed: only a unit test holds it. Photos looked at by the lead: right.
- Its own mistakes: a wrong expected kind in the trophy trial; a dark patch behind stained glass in its first build, repaired in the second.
- It found the same fault in flag, imaginary block and both guides and repaired it; the golden egg's beams behind stained glass and the paint can's lid stay open.
- Two older photo trials of the sonic glasses hung on the random world's sea (kelp moved in the picture). They have a wall behind them now and pass twice (sg1, sg2).

### Merge of main and its new rules, 2026-12-31 (lead, and one Opus agent: 37 calls, 18 minutes, 149k context)
- main's newest commits hold unresolved conflict markers in 67 files; the last clean one (6ccf0edea) is merged.
- The lead's mistake: took the gate for passed because the last command of the line was a `tail`; the tests did not compile (9 comparisons with an empty list became ambiguous through rekkit_core). The merge commit has that fault, the next one mends it.
- The lead's brief promised the agent a gate that works in a worktree; main's new step in guard.py did not. Mended in guard.py.
- Sample on the merged build (native-050b304-8b38fa38c6d2): about 175 scenarios from nearly every block and item, each passed at least once; no fault of the mod. Mended on the way: 8 creative tab scenarios that hung on the tab an earlier one left open (now they click the tab), and the relog step, which main's rule on Escape had blocked. Two failures only with three or four games beside each other (/reload over 10 s, death screen late).
- main was repaired the same day (8cc850e50) and is merged up to 89d561daa. On that build (native-050b304-f5bdc8a4b5c3) 95 scenarios played, each passed at least once; 3 failed first with three games beside each other (/reload, death screen late, the washed-away rope ladder's item missing: being repeated).
- main's new look_checks.py wants Pillow, so agent-gate, check-mods, contract-check and the harness stop without it. With an empty placeholder in its place the contract check names about 39 points in this mod.

### main's look checks met, 2026-12-31 (two Opus agents: 189 calls, 154 minutes, 304k context; 100 calls, 123 minutes, 358k context)

- 39 points became 0. Most were missing contract fields and photo scenarios; none was a fault a player sees with this mod alone.
- **29 photo checks had never compared anything.** They used a key, `same_as`, that no script read, so they always passed. The harness reads it now, and the contract check refuses a key no script reads. Of the 18 scenarios 10 then failed, all on things that may move (a blinking icon, swaying arms, dark picture edges), none on the mod.
- The sleeping bag's photo check passed without a bag: its limit was below the picture's own movement. A new photo check is played once with the thing left out.
- The washed away rope ladder, the glider and the cartographer were unsteady scenarios: an item carried out of the searched area, sped up waits, clicks ignored after a change of dimension.
- Lead: merging scenarios, a wrong `for` from the agent's file was kept out only because the old entry was compared. Compare before replacing.
- Lead: two starts lost because `try.py` matches names inside a longer text, so `^` never fits. Names go in a file: `@file`.

### Replay after the merge of 2027-01-02: 165 scenarios on `native-050b304-a134910311d8`

- No fault in the mod. Four scenarios had a scene or a measure that another world or a busy computer upset:
- A picture of the sky taken low caught a hill in front of it. Look at the sky from 60 blocks up.
- A picture compared down to 0.95 of the screen holds the hotbar, where the chosen slot moves. End the region at 0.85.
- Purple particles were taken for the pink of a missing texture. `"no_magenta": false` where the check is for something that is gone.
- A wait is counted in the server's ticks, a player falls by the client's: 83 of the one were 14 of the other. Divide a player's way by the `ticks` of `state`.
- A scenario that needs a structure looks for it first (`locate structure`), so that a world without one says so.
