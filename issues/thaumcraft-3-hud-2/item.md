---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o1-contract-client-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: HUD and particles: contract B

Write the contracts from the Java and the spec: a scenario for each attribute at its level, with the numbers of the section. The Flying Carpet and the Rod of the Nine Hells are deferred: leave them out. Done: make contract-check has no complaint about the shape of these files. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~110k tokens.
Covers: hud, particles
Read first: spec Goggles HUD, Wand HUD, Aspects shown in screens, Thaumometer in the hand, Particles
Java: GUITicker:135-173, GUITicker:176-282, ClientProxy#particleCount
Files: planning/mods/thaumrust_3.contract_b/hud.json, planning/mods/thaumrust_3.contract_b/particles.json

## Comments

### 2026-12-28T00:55:48Z · @test-smith

[test-smith] partial: Contract B for the HUD (6 scenarios, one for each attribute) and particles (3 scenarios) written from the Java. Both particles attributes stay uncovered: the harness cannot count or tell particles apart.
Files: planning/mods/thaumrust_3.contract_b/hud.json, planning/mods/thaumrust_3.contract_b/particles.json
STATUS: partial
TESTS: 9 contract scenarios added, none played (no port yet) and none seen failing. cargo test: 1 passed (it was there before).
E2E: dry-run pass; e2e-gen added nothing new. The dry run does not show that it read contract_b.
SHAPE: both files parse as JSON. make contract-check VERBOSE=1 names neither file, but it also never mentions contract_b and its messages point to thaumrust_3.contract/, so its silence is NOT proof of their shape. contract-compare not run: it would show the other writer's work. I did not open the other folder.
UNTESTED:
- particles L1 'particle counts follow the particle setting': no scenario claims it. Java: 0 on minimal, base on decreased, base*2 on all (ClientProxy#particleCount). The hoe scenario uses options-set particles 2 then 0, but a port that ignores the setting would pass it too.
- particles L5 'look as the original's': the sparkle, wisp and smoke spiral scenarios show only that something is drawn, so their covers are empty on purpose. Arc, bubble, burst, runes and digging have no scenario: they appear beside things that move anyway (altar, water, wisp, crystal core, bore), so a photo diff would always pass.
LIMITS of the HUD scenarios (they do claim their attributes): expect_photo only proves the picture changed. Text, colours, positions and gauge length are in 'facts' (my own key, not in the schema) and nothing checks them. The goggles scenario visits only the flux words None and Dangerous, and does not check the rising bubble. The thaumometer bobs all the time, so its diffs can pass with a needle that never turns. A picture diff cannot show that something is NOT drawn (no goggles, no shift).
UNCERTAIN: options-set particles values 0/1/2 are assumed from options.txt; the chest slot click assumes a 176x168 screen; F1 is tapped off at the end, so a scenario that fails midway may leave the HUD hidden. F1 and particles 0 should be reset by the harness between scenarios.
COMMAND NEEDED: count the live particles by kind on the client.
COMMAND NEEDED: read the HUD's drawn text and quads (text, position, colour, sprite).

### 2026-12-28T00:57:47Z · @test-smith

[test-smith] partial: hud.json covers all 6 outlined attributes and particles.json has 3 scenarios, but both particles attributes stay uncovered: nothing reads a particle count or compares a particle's look with the original's. No scenario has been played.
Files: planning/mods/thaumrust_3.contract_b/hud.json, planning/mods/thaumrust_3.contract_b/particles.json
STATUS: partial.
TESTS: 9 scenarios in the files (6 hud, 3 particles), none played (the port does not exist yet). This session added the Minimal, Moderate and High flux words to the goggles scenario; an earlier agent wrote the rest. cargo test passes (1 example test, none of it about this ticket). e2e-gen: nothing new.
E2E: dry-run pass, but nothing seen shows that it loads contract_b, so do not count it as validating these scenarios.
CONTRACT-CHECK: `make contract-check MOD=thaumrust_3` exits 1 with 558 problems; none names hud or particles, and none names contract_b, so that silence proves nothing. I ran the checker with --contract on a scratch copy of the two files (target/fleet/scratch/hud2, taken before the flux words were added): no complaint about either. That is weak too: with a `covers` in the hud copy changed to text matching no attribute it still gave the same 864 problems and no complaint. So the checker does not check a feature's covers; whether it checks a feature's steps was not established (a second control, a misspelt step, was not permitted). The final hud.json parses as JSON.
PROOF STRENGTH: the hud scenarios are photo comparisons. They prove the picture changed and has no magenta, not that the text, colour, position or gauge length is right; the numbers are in `facts` for a person or a stricter check. In the goggles scenario the rising-flux bubble and the level arrow can also change the picture, so a wrong flux word could pass. The Moderate, High and Dangerous steps assume `node flux` adds to the flux already there (30, +70, +200, +300); if it sets it, the words would be wrong for their photo names.
UNDOCUMENTED FORMS USED: `{"key": k, "action": "down|up|tap"}` and ctl `options-set particles` are not in planning/harness.md's step table and I could not confirm them.
UNTESTED: 'sparkle, wisp, arc, bubble, burst, smoke spiral, runes and digging particles look as the original's' (sparkle, wisp and smoke spiral only have a something-is-drawn photo; arc, bubble, burst, runes and digging have none here). 'particle counts follow the particle setting' (the hoe scenario compares minimal with all; base against base * 2 is not measured). Both are left out of `covers` on purpose.
COMMAND NEEDED: read the number of live particles of a type near a position (for ClientProxy#particleCount: 0, base, base * 2).
The other writer's folder was not opened; contract-check output did print four multiblock names from it (Infernal Furnace, Infusion Workbench, Node Magnet, Research Table), none about this ticket.

### 2026-12-28T00:57:47Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T01:03:49Z · @conductor

Accepted as it is, not split: the HUD half is complete. The particles attributes B could not prove (count by setting, look) are covered by contract A's region photo checks, and the merge keeps both. Exact formulas go to unit tests (follow-ups).
