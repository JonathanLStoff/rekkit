---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-candles1-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Candles 1 of 3: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:12-48, BlockCandle:57-96, BlockCandleRenderer:26-56, BlockMarkerItem:4-9
Files: planning/mods/thaumrust_3.contract/tallow_candle.json, planning/mods/thaumrust_3.contract/orange_tallow_candle.json, planning/mods/thaumrust_3.contract/magenta_tallow_candle.json, planning/mods/thaumrust_3.contract/light_blue_tallow_candle.json, planning/mods/thaumrust_3.contract/yellow_tallow_candle.json, planning/mods/thaumrust_3.contract/lime_tallow_candle.json

## Comments

### 2026-12-27T23:44:43Z · @test-smith

[test-smith] done: Contract A written for the six candles (meta 0-5): all fields, 4 scenarios each (24). contract-check lists only 'not in the port' for them. No scenario has been played live, since the blocks do not exist yet.
Files: planning/mods/thaumrust_3.contract/tallow_candle.json, planning/mods/thaumrust_3.contract/orange_tallow_candle.json, planning/mods/thaumrust_3.contract/magenta_tallow_candle.json, planning/mods/thaumrust_3.contract/light_blue_tallow_candle.json, planning/mods/thaumrust_3.contract/yellow_tallow_candle.json, planning/mods/thaumrust_3.contract/lime_tallow_candle.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 24 contract scenarios added, none run live (never seen to pass or fail). No Rust tests added; cargo test passes (1 existing test).
E2E: dry-run pass (validates and builds the action list only).
UNTESTED: the candle's colour on its body, the 1-5 drips chosen from the position and the uncoloured wick (ss_core.png#66): the contract format has no documented tint or part field, so each file has an extra 'colour' field from BlockMarkerItem.colors that no check is known to read. Smoke and flame at 0.7 high: no documented step reads particles. No collision and hardness 0.1: not outlined, no scenario of their own (the light and pick-up steps move the player into the candle's cell).
TO CONFIRM on the first live run: (1) the light scenario uses 'execute at @s if predicate' with an inline location_check, light 0 in a closed stone box before the candle and exactly 14 in its cell after, and marks the roof iron, then gold; (2) the placing scenario stands the player on a stone at [0,1,-0.6] so that 'use' hits the top face. A bottom slab must refuse the candle; stone and a top slab must take it.
e2e_actions.json: make e2e-gen drafted 6 candle entries. I checked them, removed the bottom slab (the candle cannot stand there, so the click does nothing) and the draft marks. Draft stage_5 entries for research_table, hungry_chest and infusion_altar were left alone: not this ticket.
The other writer's folder was not opened. No COMMAND NEEDED. The generator is target/fleet/scratch/candles_a.py (scratch): the other two candle tickets could extend its ROWS.

## Resolution

### 2026-12-27T23:44:43Z · @conductor

Contract A written for the six candles (meta 0-5): all fields, 4 scenarios each (24). contract-check lists only 'not in the port' for them. No scenario has been played live, since the blocks do not ex
