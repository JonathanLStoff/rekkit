---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o1-contract-client-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: HUD and particles: contract A

Write the contracts from the Java and the spec: a scenario for each attribute at its level, with the numbers of the section. The Flying Carpet and the Rod of the Nine Hells are deferred: leave them out. Done: make contract-check has no complaint about the shape of these files. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~110k tokens.
Covers: hud, particles
Read first: spec Goggles HUD, Wand HUD, Aspects shown in screens, Thaumometer in the hand, Particles
Java: GUITicker:135-173, GUITicker:176-282, ClientProxy#particleCount
Files: planning/mods/thaumrust_3.contract/hud.json, planning/mods/thaumrust_3.contract/particles.json

## Comments

### 2026-12-28T00:57:35Z · @test-smith

[test-smith] done: Contract A for the HUD (9 scenarios) and the particles (9 scenarios): every outlined attribute has a scenario at its level. The file shape is checked; none has been played in a game yet.
Files: planning/mods/thaumrust_3.contract/hud.json, planning/mods/thaumrust_3.contract/particles.json, tmp/thaumcraft_3_hud_gen.py
STATUS: done
TESTS: 18 scenarios added (hud 9, particles 9); no Rust tests added. cargo test passes (1 existing test). contract-check names neither file; it still exits 1 on 558 problems of other tickets' files. e2e-gen: nothing new.
E2E: dry-run pass (41856 steps, 40862 before these files). NOT PLAYED: the mod has no code yet, so no scenario has been seen to pass or fail. Contract B was not opened.

HOW THEY MEASURE: photos compared in regions computed from the Java's pixel positions for a 427x240 GUI (854x480 window, GUI scale 2). That window size is assumed, not confirmed; each scenario starts with a `status` check for 854 x 480, so a different size fails there and the regions need recomputing (W, H at the top of tmp/thaumcraft_3_hud_gen.py). The min_changed / max_changed limits are my estimates from the drawn sizes and need tuning on the first live run. Name `min_changed` was taken from the harness's own failure text; no contract uses it yet.
OTHER ASSUMPTIONS TO CONFIRM ON THE FIRST RUN: `options-set particles` takes 0 all / 1 decreased / 2 minimal; `scroll-at` moves the cursor over a slot; `key shift down` stays held in a chest screen; `node flux` on a new node gives exactly that flux and `fire` is accepted; the Wand of the Apprentice's bar is full at 50.
SCRIPT READS: I grepped scripts/ once for 'photo' to find the step's fields. Two later reads of harness scripts were refused by the hook and not retried.

UNTESTED:
- gauge arrow (level rose/fell) and the flux bubble: shown only between two node updates, and the brief gives no update interval; best as a unit test.
- exact text and colours ('A: 100/100', the five flux colours, bolt type 5, sparkle colour types): photo checks see that pixels change, not what they say; the parity critic should look at the photos.
- vis bar at 29 under water; the trade wand's place in creative; display_aspects on (inverted Shift).
- particle count on 'decreased' (x1 against x2): sparkles are random (1 in 3 against 2 in 3), so only all against minimal is proven in play; particleCount(base) = 0 / base / 2 x base should be a unit test.
- 50 / 25 block limit of wisps, arcs and bubbles; coloured crucible bubbles, falling froth above 500, alembic spill; bolt limit of 10 nodes.
- 'look as the original's' is proven only as: drawn in the right place, moving, and gone when it should be.
Deferred as told: Flying Carpet, Rod of the Nine Hells.

## Resolution

### 2026-12-28T00:57:35Z · @conductor

Contract A for the HUD (9 scenarios) and the particles (9 scenarios): every outlined attribute has a scenario at its level. The file shape is checked; none has been played in a game yet.
