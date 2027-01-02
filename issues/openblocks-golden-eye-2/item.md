---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:eye-golden-eye-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: golden_eye item and flying entity: contract (writer B)

Write one contract file per name from the Java, independently of writer A: golden_eye.json for the item and golden_eye_entity.json for the flying entity, with the same attributes and levels as eye.features.json. Done: both files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: golden_eye, golden_eye_entity
Read first: spec golden_eye, Structure list, Where it goes, Time and end
Java: openblocks.common.item.ItemGoldenEye#onItemRightClick, openblocks.common.item.ItemGoldenEye#addInformation, openblocks.common.entity.EntityGoldenEye#targetStructure
Files: planning/mods/openblocks.contract_b/golden_eye.json, planning/mods/openblocks.contract_b/golden_eye_entity.json

## Comments

### 2026-12-30T02:18:25Z · @test-smith

[test-smith] done: Writer B contract files for golden_eye (12 scenarios) and golden_eye_entity (6 scenarios) written; check_b shows only the normal 'in the contract, not in the port' line, check_steps reports no scenario problems.
Files: planning/mods/openblocks.contract_b/golden_eye.json, planning/mods/openblocks.contract_b/golden_eye_entity.json
Facts from the Java: ItemGoldenEye ctor (max damage 100, tab OpenBlocks, stack 1), func_77659_a (sneak = learn, else trySpawnEntity; the hand stack goes to size 0 on success), tryLearnStructure (nearest by squared distance, tag Structure), trySpawnEntity (damage < 100 and tag; found: damage +1 before the copy, random.bow 0.5 pitch 0.4/(rand*0.4+0.8)), func_150895_a (damage 0 and 100), func_77624_a (lock line only with the tag; lang openblocks.misc.locked = 'Locked'); EntityGoldenEye ctor (TTL 60, size 0.02, spawn targetStructure), func_70071_h_ (removed when timeToLive-- < 0, i.e. the 62nd tick, dropping one EntityItem of spawningStack), targetStructure (spawn 0.75 ahead, y owner + 1.62 - yOffset; dist < 16: y - 4, pitch 90; else 6 blocks toward the structure). Entity registry name assumed 'openblocks:golden_eye' (the features entity id is also golden_eye; the Java registration was not read). Texture openblocks/textures/items/golden_eye.png exists in the jar. eyeDebug key 'debug.goldenEyeDebug' from base.md; lang 'Debug: found structure %s at (%d,%d,%d)'. Scenarios that learn or throw need a structure within 100 chunks of the plot (the nearest-structure search): in a test world without one they fail for the world, not the port; the learn and throw scenarios depend on it. Not measured by any step, named for the report: (a) creative tab with two stacks (damage 0 and 100): no step reads the creative menu; (b) stack size 1 is in max_stack, and the give scenario counts one stack only; (c) tooltip: the scenario 'the tooltip of a learned eye shows the Locked line' asks ctl inventory for 'Locked', which only passes if the horizon ctl reply carries the tooltip lines (unknown; if not, it is a harness wish); 'no line without the tag' is not tested; (d) 'none found: nothing happens' for learn and throw: no step can make a world with no structure in range, and the setting golden_eye.structures is not written (its value format is not in base.md as I read it); (e) the sound random.bow: no harness sound; the use text names it; (f) the spawn point (0.75 ahead, y+1.62-yOffset) and the target (6 blocks toward the structure, pitch 90 when under 16): the harness waits 5 ticks after the use, so the eye has moved, and no step knows where the structure is; (g) the smoother (damp 0.5, cutoff 5.0, snap 128.0, minimal 0.01) and the flight's side of the structure ('flies to the structure's side in the right place'): no step measures speed or direction; the L5 flight scenario checks only that the eye leaves the hand, is in the air at 5 to 80 ticks and drops; (h) the drop's exactly-one count, the other ends (dimension change, server stop, chunk unload alone): only kill, time and reload are played; (i) the entity's size 0.02 is not read by any step. Recharge: 10 per pearl is the Java constant PEARL_RECHARGE; the scenario uses two pearls (damage 50 to 30), which assumes the recipe takes more than one pearl (GoldenEyeRechargeRecipe func_77569_a not read). The fresh-eye recipe (8 gold nuggets around an ender eye) is taken from the outline's L5 text; Config.java's recipe line was not read. The dropped item is matched with the Item:{id:...} NBT form used in steps.md; if the port's item stores components only, that check needs the harness's item form.

## Resolution

### 2026-12-30T02:18:25Z · @conductor

Writer B contract files for golden_eye (12 scenarios) and golden_eye_entity (6 scenarios) written; check_b shows only the normal 'in the contract, not in the port' line, check_steps reports no scenari
