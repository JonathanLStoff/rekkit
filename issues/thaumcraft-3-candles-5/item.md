---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-candles3-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Candles 3 of 3: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:12-48, BlockCandle:57-96, BlockCandleRenderer:26-56, BlockMarkerItem:4-9
Files: planning/mods/thaumrust_3.contract/blue_tallow_candle.json, planning/mods/thaumrust_3.contract/brown_tallow_candle.json, planning/mods/thaumrust_3.contract/green_tallow_candle.json, planning/mods/thaumrust_3.contract/red_tallow_candle.json, planning/mods/thaumrust_3.contract/black_tallow_candle.json

## Comments

### 2026-12-27T23:49:19Z · @test-smith

[test-smith] done: Contract copy A written for the blue, brown, green, red and black tallow candles: all fields and 4 scenarios each, one per outlined attribute. Not run live: the port has no candles yet.
Files: planning/mods/thaumrust_3.contract/blue_tallow_candle.json, planning/mods/thaumrust_3.contract/brown_tallow_candle.json, planning/mods/thaumrust_3.contract/green_tallow_candle.json, planning/mods/thaumrust_3.contract/red_tallow_candle.json, planning/mods/thaumrust_3.contract/black_tallow_candle.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 20 scenarios added (4 per candle), none run in the game: the blocks do not exist in the port yet. cargo test passes (1 existing test, none added).
E2E: dry-run pass
CONTRACT-CHECK: its only line for each of the five is 'in the contract, not in the port' (content-author); no missing field or untested attribute. The command as a whole still exits 1 for the unbuilt mod. test-gaps lists none of the five.
HOW: generated from purple_tallow_candle.json in this same copy (contract A), after checking its fields and steps against the BlockCandle Java in the brief, so a mistake in that file would be repeated here. Colours are BlockMarkerItem.colors[11..15]: blue #253192, brown #51301A, green #3B511A, red #B3312C, black #1E1B1B. I did not open the other copy.
E2E_ACTIONS: e2e-gen drafted 5 item-on-block entries from these contracts; I removed the bottom slab target (no solid top, BlockCandle#b_) and the draft marks, as the finished candle entries do. The dry run was repeated after that.
UNTESTED: the uncoloured wick (ss_core.png 66), the 1-5 position-seeded drips, the smoke and flame at 0.7, hardness 0.1 and no collision: none is an outlined attribute, and 'faces' has no name for the wick.
No COMMAND NEEDED.

## Resolution

### 2026-12-27T23:49:19Z · @conductor

Contract copy A written for the blue, brown, green, red and black tallow candles: all fields and 4 scenarios each, one per outlined attribute. Not run live: the port has no candles yet.
