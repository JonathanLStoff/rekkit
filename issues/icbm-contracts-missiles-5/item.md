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

# rustbm: Contracts of missiles, open attributes

## Description

## Comments

### 2026-12-28T11:42:53Z · @test-smith

[test-smith] partial: Landing scenario fixed to the cruise_launcher control's shape (target via execute positioned, merges at {x},{y},{z}); the launch itself is seen only when no blast pad is built at the target. Recipes, stack, blast for the other kinds, tracker and identity not done.
Files: mods/icbm/gen_contracts_missiles.py, planning/mods/icbm.contract/*.json (27 missile files regenerated)
Setup finding for the coordinator: the control cruise_launcher scenario passes; my condensed landing scenario fails the launch check (no missile tagged icbm_missile within 120 at 30 ticks) only when a stone pad is built at the target (3x3 at 39..41, y 0, z 1..3, by setblock or by fill). With no pad the launch check passes; a wide fill of air and stone along the path (x 0..44) also breaks it. Pad currently set to [] in the generator so the launch check is isolated; the blocks check of the landing will fail until the launch works with a pad. Do not treat the condensed landing as proof of blast. Game runs: condensed landing 4 runs in build 11 (bins_icbm.txt). Not run: other kinds' landings, the stack, recipe and tracker work. Recipes: craft() from gen_craft.py not yet wired in (the generator still leaves recipe open). Identity and model stay open: contract-check compares the item sprite pixel for pixel but no scenario proves the picture and the schema does not let the sprite field mark an attribute proven. Stack stays open: the features line 'item stack 1, meta N = kind id, icon index 32, creative tab RustBM' also claims icon and creative tab that no step reads, and covers must name the whole line. Attribute count dropped from 265 to 238 between runs; features file may have changed under this bead, check. Hand-held fire and flight scenarios are expected to fail in build 11 (platforms and rocket_launcher not working yet); not chased. Open for the coordinator: the features line for missile_module 'input of every special missile' is not covered by any scenario.
