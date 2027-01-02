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
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: tools and Repair as the original: one cluster an ore, a full-grown plant a use, only hotbar and armour mended

# thaumrust_3: tools and Repair as the original: one cluster an ore, a full-grown plant a use, only hotbar and armour mended

Found by the recheck; the conductor decided each: follow the original.

1. Pickaxe of the Core (ItemElementalPickaxe:128-137, Utils:792-817; ours tools.rs:237-250). In 1.4.7 an ore dropped itself, one block, whatever the Fortune, so one ore gave
   one cluster. Ours makes a cluster of each raw metal, multiplied by Fortune (and copper drops 2 to 5 raw). Make it one cluster for each ore block, whatever the Fortune.
2. Hoe of Growth (Utils:54-82; ours tools.rs:619). The original calls the plant's own grow methods: a crop is full grown and a sapling becomes its tree after one use
   (if the tree has room), for the wear it takes now. Ours gives one bone meal, which may do one or two stages or nothing. Grow it whole: e.g. the engine's bone meal again and
   again until the block is another one or takes no more, at most some 64 times. What bone meal does to grass and other plants stays one use of it.
3. Repair (EventHandler:224-240: the loop runs over qw.h(), the hotbar's size, then the armour; ours worn.rs:174-215 mends the whole pack). Only hotbar and armour.
Check that no scenario of the contracts expects the old behaviour; correct those that do.

Acceptance
- [ ] The three behave as said.
- [ ] Each change has a unit or hook test; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/items, mods/thaumrust_3/src/items, mods/thaumrust_3/hooks/src/glue/worn.rs, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/pickaxe_of_the_core.json, planning/mods/thaumrust_3.contract/hoe_of_growth.json, planning/mods/thaumrust_3.contract/enchantments.json

## Comments

### 2026-12-29T07:37:13Z · @hook-engineer

[hook-engineer] partial: The three behaviours follow the original and are unit tested, and the gate passes; 12 Repair scenarios in 10 contract files outside this ticket's owns still expect the pack to mend and will fail in the game until corrected.
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs, mods/thaumrust_3/src/items/core_pickaxe.rs, mods/thaumrust_3/src/items/growth_hoe.rs, mods/thaumrust_3/src/items/vis_repair.rs, planning/mods/thaumrust_3.contract/pickaxe_of_the_core.json, planning/mods/thaumrust_3.contract/hoe_of_growth.json, planning/mods/thaumrust_3.contract/enchantments.json
STATUS: partial (code done; contract files outside owns remain)
HOOKS: block break (tools::mines) -> one roll an ore: one cluster instead of all its drops, else the plain drops. ItemPart::use_on (tools::grow) -> #minecraft:crops, #minecraft:saplings and cocoa get bone meal until the block changes or refuses it, at most 64 times, for 5 wear; anything else gets one. ItemPart::inventory_tick (worn::VisRepair) -> only slots 0-8 and 100-103; the off hand no longer mends (the original had none).
CONTRACTS: Fortune 10 scenarios now want exact cluster counts (6/3/3 and 4/2/2); both wheat scenarios want age 7 after one use; new: oak sapling to tree in one use, Repair by slot (hotbar and armour mend; pack and off hand do not).
NOT RUN: no scenario was played in the game, neither the changed nor the new ones.
KNOWN: each bone meal of one use sends its own growth effect (level event 1505), so a sapling with no room sends 64 in one tick.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check pass; make agent-gate MOD=thaumrust_3 pass; hooks clippy has no warnings.

### 2026-12-29T07:39:32Z · @hook-engineer

[hook-engineer] partial: The three behaviours follow the original, with unit tests, and the gate passes. Still open: 12 Repair scenarios in 10 contract files this ticket does not own expect the pack to mend and will fail in the game.
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs, mods/thaumrust_3/src/items/core_pickaxe.rs, mods/thaumrust_3/src/items/growth_hoe.rs, mods/thaumrust_3/src/items/vis_repair.rs, planning/mods/thaumrust_3.contract/pickaxe_of_the_core.json, planning/mods/thaumrust_3.contract/hoe_of_growth.json, planning/mods/thaumrust_3.contract/enchantments.json
STATUS: partial. This run changed no code or contract; it confirmed the earlier work is in place and ran both checks again. `files` lists the earlier run's changes. Nothing is left that this ticket's owns allow: do not send it out again without the 10 files of the follow_up in owns.
HOOKS: block break (tools::mines) -> one roll an ore: one cluster instead of all its drops, else the plain drops. ItemPart::use_on (tools::grow) -> #minecraft:crops, #minecraft:saplings and cocoa get bone meal until the block changes or refuses it, at most 64 times, for 5 wear; anything else gets one. ItemPart::inventory_tick (worn::VisRepair) -> only slots 0-8 and 100-103, no off hand.
NOT RUN: no scenario was played in the game, neither the changed nor the new ones.
KNOWN: each bone meal of one use sends its own growth effect, so a sapling with no room sends up to 64 in one tick (reported by the earlier run, not seen in the game).
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-29T07:39:32Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T07:59:03Z · @conductor

Done; the ten contract files outside its paths were corrected by the conductor.
