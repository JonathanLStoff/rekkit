---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-candles2-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Candles 2 of 3: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for pink_tallow_candle, gray_tallow_candle, light_gray_tallow_candle, cyan_tallow_candle, purple_tallow_candle from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: pink_tallow_candle, gray_tallow_candle, light_gray_tallow_candle, cyan_tallow_candle, purple_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:12-48, BlockCandle:57-96, BlockCandleRenderer:26-56, BlockMarkerItem:4-9
Files: planning/mods/thaumrust_3.contract/pink_tallow_candle.json, planning/mods/thaumrust_3.contract/gray_tallow_candle.json, planning/mods/thaumrust_3.contract/light_gray_tallow_candle.json, planning/mods/thaumrust_3.contract/cyan_tallow_candle.json, planning/mods/thaumrust_3.contract/purple_tallow_candle.json

## Comments

### 2026-12-27T23:48:04Z · @test-smith

[test-smith] done: Contract A written for the pink, gray, light gray, cyan and purple tallow candles: all fields and 4 scenarios each, covering all 4 outlined attributes. Not yet run live (the blocks are not in the port).
Files: planning/mods/thaumrust_3.contract/pink_tallow_candle.json, planning/mods/thaumrust_3.contract/gray_tallow_candle.json, planning/mods/thaumrust_3.contract/light_gray_tallow_candle.json, planning/mods/thaumrust_3.contract/cyan_tallow_candle.json, planning/mods/thaumrust_3.contract/purple_tallow_candle.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 20 scenarios added (4 per candle), none run live: the blocks do not exist yet. cargo test passes (it does not exercise these scenarios).
E2E: dry-run pass.
CONTRACT-CHECK: exits 1 for the mod as a whole (756 problems, nothing is built). With VERBOSE=1 the only line for each of these five is 'in the contract, not in the port'; no missing field or uncovered attribute.
SOURCE: the scenarios are not a fresh design. They follow lime_tallow_candle.json in this same folder (contract A, Candles 1), as the ticket says the files differ only in id, name and colour; I checked them against the BlockCandle Java in the brief. A mistake in the lime file would therefore be in these five too. contract_b was not opened, listed or searched directly.
COLOURS (BlockMarkerItem.colors 6-10): pink #D88198, gray #434343, light gray #A0A0A0, cyan #287697, purple #7B2FBE.
E2E_ACTIONS: make e2e-gen, a required check, changed mods/thaumrust_3/tests/e2e_actions.json. I did not edit that file by hand, as it is not in this ticket's files. Entries for these five candles (use on stone, bottom slab, top slab) are still marked draft; they match the fourth scenario of each contract.
UNTESTED (not outlined attributes): the uncoloured wick (ss_core.png 66), the 1-5 position-seeded drips, smoke and flame at 0.7 high, no collision box, hardness 0.1. The colour is recorded in 'colour', but no scenario checks the rendered tint.
COMMAND NEEDED: none.

## Resolution

### 2026-12-27T23:48:04Z · @conductor

Contract A written for the pink, gray, light gray, cyan and purple tallow candles: all fields and 4 scenarios each, covering all 4 outlined attributes. Not yet run live (the blocks are not in the port
