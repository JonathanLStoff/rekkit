---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:eye-golden-eye-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: golden_eye item and flying entity: contract (writer A)

Write one contract file per name from the Java: golden_eye.json for the item (stack size 1, max damage 100, the two creative stacks at damage 0 and 100, the sneak learn, the throw with its refusals, the tooltip line, the sound) and golden_eye_entity.json for the flying entity (id 707, size 0.02, 60 ticks to live, removed on the 62nd tick, the drop at the end, the target rules). A scenario per attribute of planning/mods/openblocks.features.json (eye.features.json), at its level. Done: both files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: golden_eye, golden_eye_entity
Read first: spec golden_eye, Structure list, Where it goes, Time and end
Java: openblocks.common.item.ItemGoldenEye#onItemRightClick, openblocks.common.item.ItemGoldenEye#addInformation, openblocks.common.entity.EntityGoldenEye#targetStructure
Files: planning/mods/openblocks.contract/golden_eye.json, planning/mods/openblocks.contract/golden_eye_entity.json

## Comments

### 2026-12-30T02:18:27Z · @test-smith

[test-smith] done: golden_eye.json (11 scenarios) and golden_eye_entity.json (7 scenarios) written from the Java; contract-check reports no scenario problem for the entity, and for the item only the tooltip attribute, which no step can read.
Files: planning/mods/openblocks.contract/golden_eye.json, planning/mods/openblocks.contract/golden_eye_entity.json
CHECKS: make contract-check lists for golden_eye only 'missing -> content-author' (normal) and one attribute with no scenario: the tooltip line (L3 'the lock line with the stored entry's name when Structure is set; no line without it'). Left open: no step reads a tooltip (no chat, no JSON field for lore); the check should name it as untested rather than a scenario that cannot fail. check_steps prints 'golden_eye' 22 and 'golden_eye_entity' 7: the name match of 'golden_eye' also counts writer B's file of the same name, so my item file is 11. The brief's Java references (openblocks.common.item.ItemGoldenEye#onItemRightClick etc.) were not found by java-outline; the methods were read by their obfuscated names from the outline (ItemGoldenEye#func_77659_a, #tryLearnStructure, #trySpawnEntity, #func_150895_a, #func_77624_a; EntityGoldenEye#func_70071_h_, #targetStructure, #EntityGoldenEye, #func_70037_a, #func_70014_b; GoldenEyeRechargeRecipe#func_77569_a, #func_77572_b). The fresh-eye shape (8 nuggets around the eye) comes from the spec's Recipes section, not the Java (the spec says the Java was not re-read there); the ring is the shape the name gives. UNTESTED, with reasons: (1) tooltip (above). (2) structure not found: learn with none in 100 chunks, throw with a stored structure not found; needs a world without structures near the plot. (3) Every learn, throw and drop scenario needs a village, stronghold or other listed structure within 100 chunks of the plot; a scenario fails in a world without one. (4) Entity target rules (under 16 blocks: y minus 4, pitch 90; otherwise 6 blocks toward the structure, yaw toward it) depend on the structure's distance: not measurable without a placed structure. (5) Smoother motion (damp 0.5, cutoff 5.0, snap above 128, minimal 0.01, no drag, no velocity cap): not sampled from OpenModsLib; no scenario checks the speed. (6) The sound random.bow (volume 0.5, pitch 0.4/(rand*0.4+0.8)): a person listens. (7) Entity id 707 and size 0.02: only the spawn shows the registration. (8) The 62nd-tick removal and the drop at the far structure: timed as 40 ticks alive and 80 ticks gone (bounds, not the exact tick); the drop at the structure's side is not measurable (far away), so the drop is checked by summoning an eye with its SpawningItem (no target: the drop comes within a few ticks) and by picking the drop up. (9) Drop at the other ends (chunk unload, dimension change, server stop, removal by command): the Java drops only at the 62nd tick; the spec's rule for the other ends is a decision, and no step measures it. (10) The summon scenarios write SpawningItem in the Java's stack format (id, Count, Damage, tag); the port must read the same names. (11) The owner's yaw and the spawn point's sign: the scenarios face the player south (yaw 0), as the plot does.

## Resolution

### 2026-12-30T02:18:28Z · @conductor

golden_eye.json (11 scenarios) and golden_eye_entity.json (7 scenarios) written from the Java; contract-check reports no scenario problem for the entity, and for the item only the tooltip attribute, w
