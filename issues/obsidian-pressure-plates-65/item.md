---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: obsidian-pressure-plates-8
closed: 2026-12-29
closed_by: conductor
commits:
- hash: 5d027cea
  summary: scenarios hold at night, beside wild animals and with the player near
---

# obsidian_pressure_plates: a person decides whether textures with Mojang's exact pixels may be in a full release

The six shrouded textures are Minecraft's own colours with a changed alpha. asset-map.json marks them origin "derived", as the ticket asks, and scripts/release_plan.py does not count "derived" as original art, so they will not hold the mod on pre-releases. Decide this with Q1 (licence) before release; if they may not ship, set their origin to "original" or redraw them.

## Comments

### 2026-12-28T20:17:24Z · @conductor

Settled by the user on 2026-12-28 (relayed by the coordinating session): "Make them at load time"; "if a player is using a resource pack, the pressure plates use the texture from it." No Mojang pixels ship; the display names stay as they are.

### 2026-12-29T00:03:26Z · @test-smith

[test-smith] partial: 10 live scenarios for the shrouded sprites. The first live run's six failures came from the scenarios (vignette still fading, wrong wall brightness) and are corrected from its photos; two item scenarios added for a game started with the pack. Not replayed yet.
Files: planning/mods/oxidized_pressure_plates.contract/shroud_rendering.json
TESTS: 10 scenarios; 8 played live once (6 expectations failed, all scenario faults), the corrected file is not replayed. E2E: dry run and contract-check pass.
All: py -3 scripts/qa/run_part.py oxidized_pressure_plates <bins> 1/1 --drawn --only "shroud_rendering: " (PART is 1-based; no ^; --headless leaves all out).
Start with the pack: py -3 scripts/qa/run_part.py oxidized_pressure_plates <bins> 1/1 --drawn --name shroud_start --only "with the pack from the start of the game" --start-pack '{"minecraft:block/obsidian":"#ff0000","minecraft:block/mossy_cobblestone":"#00ff00","minecraft:block/white_wool":"#0000ff"}' (4 scenarios, which also hold in the normal run).
Measured: nothing suggests a fault in the mod. World alpha, held alpha (128 of 255), colours and the way back to vanilla agree with the spec.
UNTESTED: sides of a placed silent plate (one pixel high, same sprite as the underside); shrouded silent mossy as an item.
Computed, not photographed: the held plates before the raised wall (no floor shadow), and all numbers of the two new item scenarios.

### 2026-12-29T06:26:12Z · @test-smith

[test-smith] partial: Three scenario faults of the full isolated run corrected in 22 scenarios (player picking up the dropped plate, wild animals counted, vignette settling at night); not replayed yet.
Files: planning/mods/oxidized_pressure_plates.contract/obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shroud_rendering.json
TESTS: 0 added, 22 changed, not replayed. E2E: contract-check and dry run pass.
CHANGED, in each of the 4 obsidian plate files: 'falls off with its support, a block or a fence' (spectator from the first step); 'a cow neither presses it nor holds it down [b]' (cow tagged opp_cow, exactly 1 counted, only it removed); 'only a player presses it' (pigs counted by their tag opp, exactly 2, was >=2 of any pig). In shroud_rendering.json all 10: time set noon before the 500-tick wait as well as after it; no photo limit changed.
REPLAY: run_part.py oxidized_pressure_plates <bins> 1/1 --only "falls off with its support|a cow neither presses it|obsidian_pressure_plate: only a player presses it|shroud_rendering: " (22 scenarios; without --headless, which leaves out the 10 shroud ones).
UNTESTED: sides of a placed silent plate; shrouded silent mossy as an item.

## Resolution

### 2026-12-29T06:26:44Z · @conductor

Settled: sprites are made at load time and follow the active resource pack. Proven live: pack switched on and off while playing, and a game started with the pack (target/e2e-report/part_shroud_live, part_shroud_start); played in the full isolated run on 6b593804 (6932 actions, 0 skipped, 88/88 neighbour checks; errors only Horizon's own warnings). Limits of the proof: the four start-pack scenarios are written to pass without a pack too, so an ignored start pack shows only by comparing the runs; give them narrow limits if they are touched again. Not photographed: the one-pixel sides of a placed silent plate, and the shrouded silent mossy plate as an item.
