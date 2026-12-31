---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:test-smith
---

# rustbm: Missile landings, recipes and items, proven in game

## Description

## Comments

### 2026-12-28T11:09:50Z · @test-smith

[test-smith] partial: Generator now writes 27 missile files with 68 scenarios (added cruise-launcher landing scenarios for condensed and incendiary). In-game, the hand-held fire, the flight-after-reload and both landings still FAIL; the platform-persistence scenarios pass. Contract problems for the 27 ids: 172 -> 170.
Files: mods/icbm/gen_contracts_missiles.py, planning/mods/icbm.contract/*_missile.json (27 files, written by the generator), planning/mods/icbm.contract/missile_module.json (written by the generator), target/fleet/progress/icbm-missiles-cc.txt
{"problems_before": 172, "problems_after": 170, "generator_fixes": ["data step selectors get a default distance=..32 from the harness; a distance option in the selector is rejected, so it was removed", "launch_steps now tp the player to (1,1,1) before firing (the data step searches near the origin)", "fire check now expects the tagged missile within radius 16 of the player", "module use now clears the item and holds it with count 1 (the give plus hold left 2 in the inventory)", "landing_family added for condensed and incendiary: clear pad, cruise launcher at (2,1,2) with joules 800000 and a missile in Items, target written as [I;{x},{y},{z}] at the absolute point (40,1,2), forceload around it, redstone block above, wait 300, expect blast"], "game_runs": {"iml1": "condensed fire: y0 never saved (data step found no missile within 32 of origin)", "iml2_iml3_iml4": "condensed and incendiary only (plus missile_module)", "passed_in_game": ["condensed_missile and incendiary_missile: the missile item is kept in a platform through a chunk reload (level 5)", "homing_missile: the hand-held launcher does not fire it (refuse scenario, no FAIL seen in iml1)"], "failed_in_game": ["condensed_missile and incendiary_missile: the hand-held launcher fires it: after use_item, no tagged missile within radius 16 of the player (expect_entity got 0); the later reads of Pos[1] fail. Either the hand-held launch does not spawn a missile near the player, or it does not launch; not resolved.", "condensed_missile and incendiary_missile: a fired missile keeps flying after a chunk reload: same cause", "condensed_missile and incendiary_missile: a cruise launcher lands it 40 blocks away: data get block joules finds no key on the cruise launcher at (2,1,2) after the merge; no missile seen after 5 ticks; no blast at the pad (stone stays, fire not placed)", "missile_module: using it launches nothing and keeps the item: result not seen in the run output (cut by head); not confirmed"], "not_run": "the other 19 kinds, homing_missile landings, nuclear, antimatter and red matter (no landing scenario yet)"}, "uncovered_attributes_and_reasons": {"identity and stack size": "no step reads an item's sprite or max stack; no finished-mod scenario to copy (grep for stack or sprite in railcraft.contract found none)", "drawn as the kind model": "only expect_photo could show the model; not used", "shapeless recipe lines": "contract-check compares recipes with the recipe files; no scenario needed", "banned spot lines": "no step sets the ban flags or a protected spot", "tracker and homing target": "the tracker item id is not in the features; no step can give it"}, "other_writer_folder": "not opened, searched or referenced"}
