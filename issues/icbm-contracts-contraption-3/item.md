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

# rustbm: Contracts of spikes, camouflage, glass plate and detector, in game

## Description

## Comments

### 2026-12-28T11:29:03Z · @test-smith

[test-smith] partial: Generator rewritten: placeholders replaced with lamp/state/item checks, spikes support/torch/piston/mob-poison scenarios, camouflage copy/wrench/sneak/photo/reload, detector and disrupter levels. Game runs icn1-icn3 (build 9eb3d7f5df43): spikes mostly pass; button, detector, camouflage stack and flammable/poison mob effects fail.
Files: mods/icbm/gen_contracts_contraption.py, planning/mods/icbm.contract/{glass_pressure_plate,glass_button,spikes,poison_spikes,flammable_spikes,proximity_detector,camouflage,sulfur_ore,antidote,signal_disrupter}.json
{"contract_check_findings": "67 before, 18 after (for my ids; cc file target/fleet/progress/icbm-contraption-cc.txt)", "game_passed": ["spikes placed on stone walk-through", "spikes hurt a mob", "spikes breaks into exactly one item when support removed (spikes, poison_spikes)", "spikes stays on full face on side", "spikes held by piston", "spikes not held by torch", "glass plate pressed by mob lights adjacent lamp and releases", "glass button clicked/arrow: NOT passed"], "game_failed": {"flammable_spikes": "mob fire Fire=0 after touch; exactly-one item not found within 8 blocks of player after support removed", "poison_spikes": "mob data shows no poison after touch (player poison passes)", "glass_button": "click does not set powered=true (look-at + right click tried); arrow lamp not lit; test or mod, unresolved", "camouflage": "stone copy: stack ends at 0 in survival (stone consumed or not kept) - mod or test to verify", "proximity_detector": "no lamp lit in any detector scenario (powered, sides, include mode, disrupter pairing); joules merge or the detector's redstone output unverified"}, "not_run_in_game": ["signal_disrupter scenarios", "sulfur_ore", "sulfur", "poison_powder", "antidote"], "untested_attributes": {"camouflage": "EMP clear (no level), grass colour (visual, not written)", "antidote": "crafted recipe (contract-check compares recipes, cc still lists it)", "poison_powder": "L2 missing in outline (linter needs item-use level-2 scenario); L4 recipes via contract-check", "sulfur": "L2 missing; L4 recipes via contract-check; duplicate of minecraft:sulfur and rustyrails sulfur (spec-writer)", "signal_disrupter": "frequency typed in screen (L4), no key-typing step", "proximity_detector": "wrench Include/Exclude toggle (L4)", "sulfur_ore": "fortune (L3) not written; generation (L7) outline", "multiblock_filler": "middle-click pick (L2), saves mainBlockPosition (L5), was not revised this pass"}, "level_note": "wrench scenarios are at L4/L5 with with:[inrustrialcraft_2] (brief said level 7; attributes are L4/L5)"}
