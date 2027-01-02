---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-candles1-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Candles 1 of 3: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:12-48, BlockCandle:57-96, BlockCandleRenderer:26-56, BlockMarkerItem:4-9
Files: planning/mods/thaumrust_3.contract_b/tallow_candle.json, planning/mods/thaumrust_3.contract_b/orange_tallow_candle.json, planning/mods/thaumrust_3.contract_b/magenta_tallow_candle.json, planning/mods/thaumrust_3.contract_b/light_blue_tallow_candle.json, planning/mods/thaumrust_3.contract_b/yellow_tallow_candle.json, planning/mods/thaumrust_3.contract_b/lime_tallow_candle.json

## Comments

### 2026-12-27T23:49:46Z · @test-smith

[test-smith] done: Contract B written for 6 tallow candles (white, orange, magenta, light blue, yellow, lime): all fields, 24 scenarios covering all 4 attributes each. Not yet run in a game: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/tallow_candle.json, planning/mods/thaumrust_3.contract_b/orange_tallow_candle.json, planning/mods/thaumrust_3.contract_b/magenta_tallow_candle.json, planning/mods/thaumrust_3.contract_b/light_blue_tallow_candle.json, planning/mods/thaumrust_3.contract_b/yellow_tallow_candle.json, planning/mods/thaumrust_3.contract_b/lime_tallow_candle.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 24 scenarios added, none run live (no port yet, so none has been seen to fail or pass); cargo test passes (1 existing test). E2E: dry-run pass. CONTRACT-CHECK: make contract-check reads only the .contract folder, so I ran contract_check.py on the outline plus copies of these six files in target/tc3_b; the only lines left for them are 'in the contract, not in the port'. UNTESTED: no collision (BlockCandle.e returns null), hardness 0.1, the 1-5 drips and wick 66 (BlockCandleRenderer), smoke and flame at 0.7 (BlockCandle.a display tick): none is an outlined attribute. TO CONFIRM AT FIRST LIVE RUN: the light scenario uses vanilla 'execute positioned .. if predicate' with an inline minecraft:location_check and expects the reply 'Test passed'; no contract I searched uses that form, so if every light step fails, including light 0 in the empty sealed room, suspect the command syntax and not the block. SOLID TOP: the Java calls World.v at y-1; I took its meaning (solid top surface) from the spec, not from decompiled Minecraft. The scenarios expect stone and a top slab to hold a candle, and a bottom slab, an oak fence and another candle (isBlockSolidOnSide returns false) not to. INDEPENDENCE: I did not open the other writer's folder, but the brief printed the names of its 24 scenarios (including stone, top slab and bottom slab for placement), so the choice of those supports is not fully independent. The e2e-gen draft for pink_tallow_candle showed the same supports. E2E_ACTIONS: the e2e-gen run the brief asks for added one draft entry, pink_tallow_candle, to mods/thaumrust_3/tests/e2e_actions.json; I left it as generated since it is not in this ticket.

## Resolution

### 2026-12-27T23:49:46Z · @conductor

Contract B written for 6 tallow candles (white, orange, magenta, light blue, yellow, lime): all fields, 24 scenarios covering all 4 attributes each. Not yet run in a game: the blocks do not exist.
