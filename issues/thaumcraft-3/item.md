---
created: 2026-11-12
updated: 2026-12-30
type: epic
status: deferred
priority: low
labels:
- mod
- mod:thaumrust_3
- needs:rekkit_core
- path:mods/thaumrust_3
- tier:Hard
- wave:3
beads_id: rk-g99v
---




# thaumrust_3

rk-hic

## Beads import

- Beads id: `rk-g99v`
- Beads status: `open`
- Beads priority: `3`
- Beads type: `epic`
- Created (Beads): 2026-11-07T05:45:45Z

## Comments

### 2026-12-27T22:21:47Z · @conductor

Started at the person's request while buildrust and thermal_expansion are still in progress; neither may be touched by this run. Work stays on main (AGENTS.md branch rule; other sessions share the checkout). Scope: union of Thaumcraft 3 (1.4.7, assets/decompiled/Thaumcraft) and Thaumcraft 4.2.3.5 (1.7.10, assets/decompiled/Thaumcraft-1.7.10-4.2.3.5), newest wins where shared, per .agents/start.md. Decided name: ThaumRust 3 / thaumrust_3 (planning/mod-names.json). Bug policy: aura nodes regenerate very slowly toward their base cap.

### 2026-12-27T22:22:32Z · @conductor

SCOPE CHANGE by the person, 2026-12-27: only Thaumcraft 3 for now. The port is the 1.4.7 version alone (assets/direwolf20/mods/Thaumcraft.zip, assets/decompiled/Thaumcraft). Thaumcraft 4.2.3.5 is out of scope: no spec, tickets, code or art from it. This replaces the union scope in the earlier note and overrides the merge-every-version rule for this mod.

### 2026-12-27T22:22:59Z · @conductor

Thaumcraft 4's decompiled folder is renamed to assets/decompiled/out-of-scope-Thaumcraft-4.2.3.5 so make fleet-parts skips it (it matches folders by archive name). Do not decompile the 4.2.3.5 jar again for this run. fleet-context still lists that archive: step 5 must extract art and sounds from assets/direwolf20/mods/Thaumcraft.zip only.

### 2026-12-27T22:30:17Z · @conductor

Engine support is in the spec under '8. Hooks > Engine support', with the choices for golems, carpet, aura and research. Two partial gaps filed as horizon features (carpet rider steering; iron golem and bat templates); both have workarounds and do not block.

### 2026-12-27T22:43:58Z · @conductor

AGENTS.md changed during the run (2026-12-27): never commit on main; branch feat/thaumrust_3 from origin/main and hand over by PR. Nothing is committed yet. Create the branch when the first commit is due, not before: other sessions share this checkout and switching it would move them too. The claim runs out 2026-12-28 22:18 UTC; the conductor may renew it with make claim MOD=thaumrust_3.

### 2026-12-27T22:50:04Z · @conductor

The person, 2026-12-27: ticket dispatching (make fleet-dispatch) must run its agents on Claude, never on agy. Set it explicitly on every run; if Claude runs out of quota, stop and tell the person, do not fall back to agy.

### 2026-12-27T22:52:42Z · @conductor

Decided by the person, 2026-12-27: (1) Flying Carpet left out for now: item, entity, riding, renderer and particles all deferred. Replaces the conductor's earlier default of registering the item. (2) Rod of the Nine Hells deferred, because it is creative-only in the original. (3) Wand of Fire: fix the early release bug. The original zeroes its counter before charging it, so a pull let go early is free; the port charges the wear for the time actually used, and marks it as a deliberate change.

### 2026-12-27T23:05:43Z · @conductor

The mod is built as mods/thaumrust_3 (every ticket and tool uses that id); make rename-mod MOD=thaumrust_3 applies thaumrust_3 after the tickets, then scripts/convert_mound.py must run again with the new id. Tickets are filed once tc3-spec-other3's registration comparison is in.

### 2026-12-27T23:13:14Z · @conductor

Dispatch settings by the person, 2026-12-27: Claude only and three agents at a time: make fleet-dispatch MOD=thaumrust_3 AGENT=claude MAX=3. Each run has the default 20,000,000 token budget. rustfmt and clippy are installed.

### 2026-12-28T03:11:18Z · @conductor

Step 2 done: contracts compared, merged (2,682 scenarios), gate closed. Found on the way: (a) second writers' briefs showed writer A's facts and scenario titles, so the pairs were not fully independent (of B's 1,509 scenarios 6 share a title, none its steps); brief.py fixed; the parity-critic should check facts against the Java, not lean on A = B. (b) nothing called the glue modules' register functions: ticket lk-register. (c) test commands node list and generate added. (d) false quota stop fixed (models.py). Budget: dispatcher run 4 has 4.24M, what was left of run 3's 20M, so the person's check-in comes at about 33M in all. tc3-contract-fixes running.

### 2026-12-28T03:22:33Z · @conductor

Dispatcher run 5 (log target/mound/dispatch5.txt), BUDGET 3.44M = what is left until the check-in promised to the person at about 33M in all; the question whether to go on with another 20M is asked and not answered. All code tickets now say: done = own files complete and unit tests pass, scenarios are played in step 8 (config was partial twice for that reason).

### 2026-12-28T03:41:03Z · @conductor

Dispatcher run 6 (target/mound/dispatch6.txt), BUDGET 1.43M = the rest until the person's check-in. Run 5: 15 agents, 2.0M tokens. Fixed: packer refused entity_type files, generator listed undefined items in the creative tab (tooling-packer-entities); tc3-creative-tab cleans the tab file. Contract faces of a block drawn by code: "drawn by the original's code".

### 2026-12-28T03:59:49Z · @conductor

Compiling other mods to test a rekkit_core change rewrites their hooks/Cargo.lock; version_sync then raises their versions. Restored in ten mods (buildrust and thermal_expansion are to be left alone, the person's instruction). From now on: test other mods with cargo test --locked, or restore the lock files at once. Before the commit: only thaumrust_3, rekkit_core, the tool fixes and planning may be in it; core_tests.rs changed line endings throughout, put them back. The mods other than thaumrust_3 will need a version and rebuild by their owners to ship rekkit_core 0.1.6.

### 2026-12-28T04:12:17Z · @conductor

BLOCKED on the person: the token check-in promised at about 33M is reached (dispatcher agents 33.3M, plus about 0.35M for two agents started by hand). Needed: a go-ahead with a budget. State: step 3, 227 tickets open (22 asset-smith, 64 content-author, 41 domain-builder, 24 domain-builder-pro, 76 hook-engineer), code agents average about 105k, so about 25-30M for steps 3 and 5. 258 + 1 domain tests and 3 hooks tests pass, check-mods passes. To go on: issuectl update thaumcraft-3 --status in-progress; make fleet-dispatch MOD=thaumrust_3 AGENT=claude MAX=3 BUDGET=<agreed>. Nothing is committed yet.

### 2026-12-28T04:31:19Z · @conductor

The person approved going on with up to 30M more tokens, three agents at a time (2026-12-27). Dispatcher run 7, target/mound/dispatch7.txt, BUDGET=30000000; next check-in when it is spent.

### 2026-12-28T04:40:39Z · @conductor

First hook-engineer ticket cost 525k, nearly all engine look-ups. Engine tickets wait behind tc3-gate-engine until (1) planning/mods/thaumrust_3.engine/*.md exists (tc3-engine-api-a and -b, running as my own agents), (2) lk-register (thaumcraft-3-registration) has given hooks/src/lib.rs its structure for global hooks, (3) every ticket that touches hooks/src says: read engine/<topic>.md first; you may add your own lines to lib.rs. Meanwhile the dispatcher runs with MAX=1 (dispatch8.txt, budget 29.47M left of the approved 30M). After the gate: MAX=3 again. Lesson: do not set the epic to deferred when waiting for the person, use needs-info.

### 2026-12-28T04:51:33Z · @conductor

Engine reference written (planning/mods/thaumrust_3.engine/*.md, 6 files; tc3-engine-api-a and -b done). Next: thaumcraft-3-registration runs as my own agent. When it is done: close tc3-gate-engine, pause the dispatcher after a ticket (dispatch8, MAX=1), cmp.py/repair.py, restart with MAX=3 and what is left of the 30M (count the four reference and registration agents too, about 0.8M so far with the first alumentum run counted apart).

### 2026-12-28T04:56:53Z · @conductor

Gate open. Since the go-ahead about 2.0M used (alumentum 0.53M, run 8 0.70M, four own agents about 0.75M). Run 9: MAX=3, BUDGET=28000000, log target/mound/dispatch9.txt. Run 8 stopped on a second false quota alarm, fixed in scripts/fleet/models.py.

### 2026-12-28T05:07:48Z · @conductor

Engine reference: limit now 16,000 characters a file, agents add each call they look up at once. Tickets: function first, then the lib.rs line. rekkit_core as dependency of the hooks crate is fine (as railcraft). agent-gate and check-mods pass while the hooks crate does not compile: run cargo test in mods/thaumrust_3/hooks yourself at each pause. Budget outlook given to the person: 35-45M, rough.

### 2026-12-28T05:47:55Z · @conductor

Forecast given to the person at 10M of 30M: finishing steps 3 and 5 needs about 50-60M since the go-ahead (189 tickets open: 63 hook-engineer at 300-440k, 37 domain-builder at 270k, 23 pro at 200k, 54 content at 130k, 12 asset at 85k). They may name what can wait; the 30M limit stands.

### 2026-12-28T05:53:46Z · @conductor

Run 9 ended at 9.66M (40 tickets done). pack_mod.py and content_gen.py accept creative tab stacks {id, components}; look in step 8 whether the harness (e2e_harness.py:179 passes the tab's items on) can read them. Run 10: BUDGET=18300000, target/mound/dispatch10.txt; that ends the approved 30M.

### 2026-12-28T06:33:41Z · @conductor

Run 10 ended at 6.27M (34 done). Follow-ups sorted into their tickets and four bundles: tc3-wire-2, tc3-tex-missing, tc3-content-loose-2, tc3-recipes-rest. Run 11: BUDGET=12000000 (the rest of the approved 30M), target/mound/dispatch11.txt. When it is spent: ask the person.

### 2026-12-28T06:50:50Z · @conductor

Run 11 ended at 2.43M. Run 12: BUDGET=9570000 (the rest of the approved 30M), target/mound/dispatch12.txt. Keep bundles of small fixes under ten lines: tc3-wire-2 with 20 cost 0.71M. A ticket closed while the dispatcher is between passes is still restarted: close before its report is filed or leave a note in its progress file.

### 2026-12-28T07:02:58Z · @conductor

Run 12 ended at 2.0M: arcane worktable took 0.9M without code (engine reading filled two contexts); split into crafting (thaumcraft-3-arcane-12) and tc3-worktable-screen. Every engine ticket now says: write by the tenth turn, let the compiler name the calls. Run 13: BUDGET=7570000, target/mound/dispatch13.txt.

### 2026-12-28T07:35:08Z · @conductor

Run 13 ended at 5.24M. Run 14: BUDGET=2330000, target/mound/dispatch14.txt; with it the approved 30M is spent: then status needs-info and ask the person.

### 2026-12-28T07:54:55Z · @conductor

BLOCKED on the person: the approved 30M is spent (runs 7-14 29.9M, about 0.75M by my own agents; 0.6M over, the last agents were let finish). State: 110 tickets open (52 hook-engineer, 20 domain-builder, 15 domain-builder-pro, 19 content-author, 4 asset-smith), about 30-35M at the latest averages. 602 logic and 197 hooks tests pass, check-mods passes, contract-check 149 (74 scenario faults for step 4). Offered: (a) core first, about 13M: worldgen, crucible, altar, research table, Thaumonomicon, aspects, wands' service, jars and phials, then a first run in the game; (b) all of it, 35M; (c) stop here. To go on: status in-progress, BUDGET=<agreed>, log dispatch15.txt; for (a) set these tickets to priority high. Before any run in the game: ./setup.sh wants Minecraft 26.4.1 resources.

### 2026-12-28T14:08:58Z · @conductor

DECISION by the user, 2026-12-28: core first, with as many tokens as necessary; no more token approvals for this mod. Any BUDGET given to the dispatcher from here is only the conductor's own checkpoint (test, sort follow-ups, first run in the game), never a reason to stop and ask. Still 3 agents at a time, Claude only.

### 2026-12-28T14:57:04Z · @conductor

2026-12-28: first start in the game with the mod's own code succeeded (content accepted, recipe types and worldgen registered). Tests then: 703 logic, 256 hooks. Short run of every block and item under way (target/mound/firstrun2.txt); dispatcher run 16 under way (dispatch16.txt, checkpoint 7M).

### 2026-12-28T15:20:38Z · @conductor

First full pass in the game (target/mound/firstrun2-summary.json; no contract scenarios): 57 of 84 blocks, 163 of 166 creative items, 143 errors, 1217 s. Faults: tc3-first-run (ticket), tc3-entity-types (ticket); expectations: tc3-first-run-expectations (step 8). Repeat at each checkpoint: scratchpad firstrun.py = e2e_harness without the 10_ stages. Dispatcher run 17 under way (dispatch17.txt, checkpoint 7M).

### 2026-12-28T16:02:54Z · @conductor

Checkpoint after run 17 (29 done): 309 hooks tests pass, logic has one failing test (render::arcane_bore beams, be1-render-bore continues), check-mods OK. Follow-ups sorted (assign5). Run 18 started (dispatch18.txt, 8M checkpoint); second full pass in the game running (firstrun3.txt, group3.txt).

### 2026-12-28T17:00:03Z · @conductor

All 58 core tickets done; 937 logic tests pass. Second full pass (firstrun4-summary.json): 59 of 100 blocks (16 warded stones are new and rightly do not break), 182 of 185 creative items, log clean of mod errors. Core contract scenarios being played now (scratchpad scen.py; target/mound/scenA.txt, scenB.txt).

### 2026-12-28T17:25:26Z · @conductor

Contract scenarios filled the arcane worktable and infusion altar by the original's storage numbers (grid 0-8, output 9, wand 10); our blocks store in screen order (output 0, wand 1, grid 2-10), as the GUI sections say. 4,516 steps in 15 contract files translated once (scratchpad slots-done.py; never again). Harness: --only/ONLY= plays chosen scenarios, each starts clean (stop, respawn, close), an empty slot satisfies '==0'.

### 2026-12-28T19:37:14Z · @conductor

Core tests: warded jar, crucible, alchemy, alembic, worktable, altar pass in the game (test faults fixed: plot size, own items, setup file planning/mods/thaumrust_3.setup.json against natural nodes). Open: tc3-aura-triple-tick (nodes 3x too fast), tc3-golem-wand, then tc3-golem-loose-2. check-mods COMPLETE=1 and contract-check pass (111 false alarms were the checker's: fixed in scripts/contract_check.py).

### 2026-12-29T13:22:55Z · @conductor

Last independent review (tc3-verdict): pass. Build 241c96ae1f61-bfb2dc9d3445 is the candidate; final full run P1-P4 (scripts/qa/run_part.py) under way; replays R*. Then: e2e_harness --no-scenarios, scripts/qa/merge_parts.py, make fleet-contract, gate, step 3/4/7 close, step 8 all mods.

### 2026-12-29T18:34:24Z · @conductor

All tickets done. 477 mob tests replayed on bundle 6608df074d93, the 5 failures were test faults, corrected and passed three times. Now: make rename-mod (thaumrust_3), mound reconverted, build, then one final full run on the final id. Backup before the rename: target/mound/backup/thaumcraft_3-before-rename.tgz

### 2026-12-29T22:33:51Z · @conductor

Final full run Y1-Y4 on build 241c96ae1f61-faa0a8538623 (since 14:58 on 12-29). Failures so far: 9, tests corrected in the contract, NOT yet replayed: flux (Poison/Plant, Fire events), greatwood_sapling B, node_placement obsidian totem (gold marker was ambiguous: real gold in the world; now barrier), aura_nodes hand mirror, golem_spectacles (leaf decay items), brain_in_a_jar xp, green_warded_stone B, hungry_chest. Next: replay them on that build, then --no-scenarios stock check, flat world, merge_parts, fleet-contract.

### 2026-12-30T03:11:25Z · @conductor

Waiting for a person. Steps 0-8 are closed; the work is committed locally on feat/thaumrust_3 (4 commits on 655db90bc, not pushed, not merged with origin/main, not packed).

origin/main changed AGENTS.md on 2026-12-29 (c59b4bd9): clean-room; no Java names cited in code or comments; for all-rights-reserved originals work only from gameplay behaviour; all replacement textures from scratch. This port was written under the older rule, with the decompiled original read method by method, and cites it (56 files, 365 Class#method names in .rs). The original states no licence. Removing the citations would not change how it was written.

The person decides: keep it private / ask the original's author for permission / rewrite from behaviour / ask the maintainers whether work begun under the old rule may stay. Then step 9: merge origin/main (371 commits, 21 files changed on both sides, some mods are submodules now), run the gate again, pack.

### 2026-12-30T03:42:32Z · @conductor

The user, 2026-12-29: option 1 is cleared with Jonathan (maintainer): this port, begun under the older rule, may stay. Going on with step 9: merge origin/main, gate, pack. Pushing and the PR stay with a person.

### 2026-12-30T04:06:27Z · @conductor

Paused by the user on 2026-12-29 and resumed the same evening: the port follows AGENTS.md's rule as intended, do not copy or cite the original's Java.

### 2026-12-30T04:47:49Z · @conductor

The user, 2026-12-29 late: merge the newest main again, play the full tests, fix what they find; they playtest in the morning.

### 2026-12-30T09:22:35Z · @conductor

Full run after the second merge of main: 2,709 scenarios, 52 failed at first. Harness: a read of blocks right after a command that changes blocks now waits 2 ticks. Three scenarios that count real time play in real time. Three bugs of the mod found and fixed: the Wand of Equal Trade's short left-click, the brain in a jar not turning to players, no cracks on hurt golems. 11 scenarios with Thermal Rustpansion and 2 flat-world ones pass. Not played after the merge: 21 scenarios that need buildrust, rustpower_2 or inrustrialcraft_2, whose submodules a person must fetch.

### 2026-12-30T09:31:15Z · @conductor

Steps 0 to 9 are closed; step 10 waits for a person: the playtest (py -3 scripts/play.py --mod thaumrust_3 --bin-dir target/e2e/bin/241c96ae1f61-15e080101954 --resources target/e2e/source/241c96ae1f61/.local/horizon-client/26.4.1; plain make play first needs bash scripts/qa/native_build.sh thaumrust_3), fetching the buildrust, rustpower_2 and inrustrialcraft_2 submodules for 21 scenarios, the push and the PR. thaumrust-3-once stays open: seen once, not reproduced in 70 tries.

### 2026-12-30T09:31:31Z · @conductor

Blocked on a person: playtest the mod, then push the branch and open the PR (step 10). Nothing is left for an agent: the open tickets under step 3 are gaps of the Horizon engine and of the tools.

### 2026-12-30T15:25:06Z · @conductor

Playtest by a person, 2026-12-30, on build 241c96ae1f61-15e080101954: blocks, Thaumonomicon, Wand of Equal Trade, brain in a jar, golem and its screen, cracks, Wand of Fire, Portable Hole and free play are all good, nothing to fix. Not played: a golem's screen with two players. Left for a person: push and PR.
