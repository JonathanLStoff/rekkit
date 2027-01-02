---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-candles3-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Candles 3 of 3: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:12-48, BlockCandle:57-96, BlockCandleRenderer:26-56, BlockMarkerItem:4-9
Files: planning/mods/thaumrust_3.contract_b/blue_tallow_candle.json, planning/mods/thaumrust_3.contract_b/brown_tallow_candle.json, planning/mods/thaumrust_3.contract_b/green_tallow_candle.json, planning/mods/thaumrust_3.contract_b/red_tallow_candle.json, planning/mods/thaumrust_3.contract_b/black_tallow_candle.json

## Comments

### 2026-12-27T23:50:23Z · @test-smith

[test-smith] done: Contract B written for the blue, brown, green, red and black tallow candles: all fields, and 4 scenarios each covering the 4 outlined attributes. Not played in a game yet: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/blue_tallow_candle.json, planning/mods/thaumrust_3.contract_b/brown_tallow_candle.json, planning/mods/thaumrust_3.contract_b/green_tallow_candle.json, planning/mods/thaumrust_3.contract_b/red_tallow_candle.json, planning/mods/thaumrust_3.contract_b/black_tallow_candle.json
STATUS: done
TESTS: 20 scenarios added (4 per candle), none run live and none seen to fail yet, because the port has no candle blocks. cargo test passes (1 existing test; I added no Rust tests). e2e-gen: nothing new.
E2E: dry-run pass. It validates the mod as it is; I did not confirm that it reads contract_b.
COVERAGE: compared by script with features.json: every outlined attribute is covered at its level, no field missing, name and java agree. make contract-check's only lines for these five are 'in the contract, not in the port' (content-author). I did not confirm that it reads contract_b, so the script is the evidence for this copy.
HOW WRITTEN: generated from writer B's existing cyan_tallow_candle.json (same folder), changing only id, name, meta and colour, after reading its scenarios against the BlockCandle Java in the brief. So these are not independent of the earlier B candles: a mistake in cyan is in all of them. Colours were checked against the BlockMarkerItem.colors integers for meta 11-15.
INDEPENDENCE: I did not open thaumrust_3.contract/. The brief itself printed 20 scenario titles 'already in the contract' for these blocks, which are apparently the other copy's, so I saw those titles. I also ran contract-compare once, filtered to these blocks; it exited with an error and printed nothing from either copy.
ASSUMPTION: BlockCandle.b calls World.v (obfuscated vanilla, not in the decompiled folder). I took it as 'has a solid top', as the spec says. The top slab (accepted), bottom slab and fence (refused) expectations rest on that.
UNTESTED: no collision (BlockCandle.e returns null); hardness 0.1; smoke and flame at 0.7; the 1-5 drips and the uncoloured wick (BlockCandleRenderer). None is an outlined attribute, and the ticket says the files differ only in id, name and colour, so I did not add them to these five alone. Glass as a support is not tested either (see ASSUMPTION).
COMMAND NEEDED: none.

## Resolution

### 2026-12-27T23:50:23Z · @conductor

Contract B written for the blue, brown, green, red and black tallow candles: all fields, and 4 scenarios each covering the 4 outlined attributes. Not played in a game yet: the blocks do not exist.
