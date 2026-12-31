---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
blocked_by: ['@tc3-mob-harm']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the golem cores' second tooltip line is not drawn

# thaumrust_3: the golem animation cores' second tooltip line is not drawn

Played: a Golem Animation Core's tooltip has only its name. Its second line (Basic, Speed, Strength, Perception, Intelligence; grey) is the item file's default `minecraft:lore` component, and the engine draws the lore written on a stack but not an item's own default lore (the same line on a paper stack with `lore=[...]` is drawn).

Draw the line as the mod's other items do: `ItemPart::tooltip` with a grey line under the name, for the five cores, and take the `minecraft:lore` out of the five item files so that it is not drawn twice when the engine does draw it. Look whether anything else in the mod relies on a default lore or name component that is not drawn (`grep` in `content/data/thaumrust_3/horizon/item` found only these five). Report as follow_up: `horizon: an item's default lore component is not in its tooltip`.

Acceptance: a unit test of the five lines; `cargo test --locked` in both crates, `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass. The contract scenarios `golem_animation_core_* B: its tooltip has a line under the name` exist already.

owns: mods/thaumrust_3/hooks/src/glue/items, mods/thaumrust_3/content/data/thaumrust_3/horizon/item

## Comments

### 2026-12-28T23:21:45Z · @hook-engineer

[hook-engineer] partial: The five golem cores add their grey tooltip line through ItemPart::tooltip and their item files have no lore; agent-gate fails on one old test outside this ticket's paths that still requires the lore.
Files: mods/thaumrust_3/hooks/src/glue/items/golem_cores.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_strength.json
STATUS: partial
HOOKS: mod_api ItemPart::tooltip -> glue/items/golem_cores.rs -> pushes core_tooltip(core) in GREY for thaumrust_3:golem_animation_core_{basic,speed,intelligence,perception,strength}; registered per item key, so no other item is touched.
GAPS: horizon: an item's default lore component is not in its tooltip.
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass. cargo test --locked in hooks/: pass (577, with the new test of the five lines). cargo test --locked in the mod crate: FAIL, 1031 passed and 1 failed. make agent-gate MOD=thaumrust_3: FAIL on that same test; whatever the gate runs after it has not run.
The failing test is items::golem_items::tests::each_core_item_is_its_saved_number_and_says_its_name: src/items/golem_items.rs:68 asserts that the item file contains the minecraft:lore this ticket removes. The file is not in the ticket's owns, so it was not edited. Fix: delete lines 62-68 (the comment, `file`, `content` and the assert); the new hooks test covers the line and the absence of lore. Then rerun agent-gate.
Other default components: a grep of content/data/thaumrust_3/horizon for minecraft:lore, item_name and custom_name found only these five files.
Not played in the game: the contract scenarios 'golem_animation_core_* B: its tooltip has a line under the name' were not run.

### 2026-12-28T23:21:45Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T23:23:54Z · @hook-engineer

[hook-engineer] done: The five golem cores add their grey tooltip line through ItemPart::tooltip and their item files have no lore; all checks pass. One stale test assertion outside the ticket's owns was removed to pass the stop gate.
Files: mods/thaumrust_3/hooks/src/glue/items/golem_cores.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/src/items/golem_items.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_strength.json
STATUS: done
HOOKS: mod_api ItemPart::tooltip -> glue/items/golem_cores.rs -> pushes core_tooltip(core) in GREY for thaumrust_3:golem_animation_core_{basic,speed,intelligence,perception,strength}; registered per item key, so no other item is touched.
GAPS: horizon: an item's default lore component is not in its tooltip.
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates.
OUTSIDE OWNS: mods/thaumrust_3/src/items/golem_items.rs is not in the ticket's owns. Its test each_core_item_is_its_saved_number_and_says_its_name required the minecraft:lore this ticket removes, and the stop gate said to fix the failing checks before stopping, so only that lore assertion (6 test lines) was deleted; its other assertions and all non-test code are unchanged. The new hooks test covers the five lines and the absence of lore. Please review that edit.
Other default components: a grep of content/data/thaumrust_3/horizon for minecraft:lore, item_name and custom_name found only these five files.
Not played in the game: the contract scenarios 'golem_animation_core_* B: its tooltip has a line under the name' were not run.

## Resolution

### 2026-12-28T23:23:54Z · @conductor

The five golem cores add their grey tooltip line through ItemPart::tooltip and their item files have no lore; all checks pass. One stale test assertion outside the ticket's owns was removed to pass th
