---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a golem taken with the casting wand drops what it holds; its flash and its screen's colour

# thaumrust_3: a golem taken with the casting wand drops what it holds; its flash and its screen's colour

1. ItemWandCasting:126-128 calls EntityGolemBase#x (371-383), which drops the golem's inventory and the stack it carries. hooks casting_wand.rs:483-503 gives back only the placer and discards the golem: its load is lost.
   Scenario: a golem with a load and a carried stack, taken with the wand; both lie on the ground, the placer keeps what it kept.
2. EntityGolemBase:135-137 sends the green flash only with its own healing from the aura; ours guesses it from any gain of up to 1 health (golems/render.rs:230, 274). Mark the golem's own healing (a synced value or packet).
3. GuiGolemStone:48 draws the name in 0xDDDDDD (14540253); golem_screens.rs:424 uses 0xFDFDFD for every golem. Check the other golem screens' colours at their own lines.

Acceptance
- [ ] The three as the original.
- [ ] Tests for each; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/src/entities, mods/thaumrust_3/src/items, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/golems.json

## Comments

### 2026-12-29T08:31:33Z · @hook-engineer

[hook-engineer] done: A golem taken with the casting wand drops its slots and carried stack; the green flash comes only from its own aura healing; the stone golem's colour name is 0xDDDDDD. The new contract scenario has not been played in the game yet.
Files: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, planning/mods/thaumrust_3.contract/golems.json
STATUS: done
HOOKS: interact with a golem (casting_wand take_golem) -> body::unload -> filter stacks at the feet, carried stack 0.5 up (EntityGolemBase#x:371-383, InventoryMob#dropAllItems:202-209), then discard. living_drops -> body::drops uses the same unload, so on death the carried stack now also starts 0.5 up (it was at the feet). general_entity_tick -> body::heal starts Motion::Heal in the synced golem_look attachment when the aura paid (EntityGolemBase:135-137); render.rs no longer guesses from health. menu_screen_draw -> name_color: stone 0xDDDDDD (GuiGolemStone:48); clay (:48), tallow (:54) and both advanced screens (:73) are 0xFDFDFD in the Java and stay; wood and iron have no colour picker; speech lines and the guardian's check labels match.
GAPS: none
TESTS: it_lets_go_of_its_slots_and_what_it_carries_once (pure: which stacks and heights, and nothing twice), only_the_stone_golem_names_its_colour_in_grey, it_flashes_green_for_five_ticks_once_told (length and tint only). FakeHost has no spawn_item or entity position, so the wand's spawning is covered only by the scenario, and no test covers that other healing gives no flash or that the aura heal starts it.
CONTRACT: added 'clay golem taken with the casting wand drops its filter and the stack it carries beside its placer' to golems.json; NOT PLAYED in the harness. It is filed under the existing shift-click cover, as the outline has no attribute for the drop.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass (an earlier run failed to compile in named_item.rs / recipes/bonus.rs, files outside this ticket that were being edited at that moment; it passed on the rerun without a change from me).

## Resolution

### 2026-12-29T08:31:33Z · @conductor

A golem taken with the casting wand drops its slots and carried stack; the green flash comes only from its own aura healing; the stone golem's colour name is 0xDDDDDD. The new contract scenario has no
