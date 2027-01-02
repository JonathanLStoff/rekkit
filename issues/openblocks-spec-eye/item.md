---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: open-blocks
labels:
- mod
- mod:openblocks
- path:planning/mods/openblocks
- step:1
- role:spec-writer
closed: 2026-12-29
closed_by: conductor
---

# openblocks: spec part eye

Part mode, part `eye`: the Java in target/fleet/parts/openblocks/eye.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T23:00:47Z · @spec-writer

[spec-writer] partial: Eye part: all its Java read and its facts gathered; no files written yet (budget reached). A fresh agent writes eye.md, eye.features.json and eye.json from the notes here without rereading the Java.
NOT WRITTEN: planning/mods/openblocks.parts/eye.md, eye.features.json, planning/mods/openblocks.tickets/eye.json. Java already read, do not reopen (paths under assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/): ITEM ItemGoldenEye (27-131): registry goldenEye, unlocalized golden_eye, texture golden_eye (Items 594); max damage 100, max stack 1, tab tabOpenBlocks. Right click (37-48, server, player is EntityPlayerMP): if sneaking -> tryLearnStructure (50-81): nearest structure of StructureRegistry.getNearestStructures(world, player x,y,z) by squared distance, name stored in tag Structure (only when one is found; debug chat when Config.eyeDebug). Not sneaking -> trySpawnEntity (83-116): needs damage < 100 and a Structure tag; the same nearest-structure map must still hold that name; if found: damage+1 (written before the entity copies the stack), spawn EntityGoldenEye with the stack, playSoundAtEntity 'random.bow' volume 0.5 pitch 0.4/(rand*0.4+0.8); returns true and the hand stack is set to size 0 (the eye leaves the hand, the entity keeps the copy). Not found or no tag: nothing happens. Tooltip (125-130): 'openblocks.misc.locked' when Structure is set. Creative list (119-122): damage 0 and damage 100. RECIPE GoldenEyeRechargeRecipe (13-67, shapeless): one golden eye (any damage) plus one or more ender pearls (Items.field_151079_bi); valid when eye damage - 10*pearls >= 0; result a copy of the eye with damage - 10 per pearl (Structure tag kept). ENTITY EntityGoldenEye (13-107) extends EntitySmoothMove: TTL 60 (timeToLive, not saved), removed on the 62nd tick, then on the server dropped as an EntityItem holding the spawning stack (copy with the damage). Spawn point (targetStructure 77-101): 0.75 blocks in front of the owner (-sin, cos of yaw), at owner y + 1.62 - yOffset; if the horizontal distance to the structure is under 16: target = owner x,z, y - 4, pitch 90; else target = owner x,z + 6 blocks toward the structure, yaw toward it. Size 0.02. NBT: SpawningItem (stack) only; target not saved, so after reload it drops after about one smoother step toward 0,0,0 (not run; from the code). Client renderer (EntityGoldenEyeRenderer 14-35): the eye's icon 0 as a 13x13 flat sprite, scale 1/6, yaw and pitch interpolated; texture TextureMap block atlas. SMOOTH MOVE (EntitySmoothMove 9-99, base in openblocks.common.entity): server MoveSmoother(damp 0.5, cutoff 5.0 blocks, panic 128 blocks -> teleport to target, minimal 0.01 -> snap and zero velocity); client (0.25, 1.0, 8.0, 0.01); each tick velocity += clamped delta * damp, moved with collision (func_70091_d); no drag and no velocity cap (a velocity guard is needed by the policy). STRUCTURE LOOKUP: openmods.world.StructureRegistry (in D:/Programming/rekkit/assets/decompiled/OpenModsLib-1.7.10-0.10.1): getNearestStructures (139-157) visits every MapGenStructure of the world's providers (visitStructures 114-126), asks structure.func_151545_a (vanilla nearest instance) and names it by identifyStructure (128-137: the registered namers, else structure.func_143025_a()); the namers and the providers are not checked. ENGINE: level_find_nearest_structure (host LevelsBackend, server) takes an id or #tag and a StructureSearch with radius; the Java has no radius (the port must choose one: open question). Names the Java uses are not in names.md (func_145770_h, func_70088_a, func_77964_b, func_77960_j, func_77958_k, func_77656_e, func_77617_a, func_76986_a, func_110775_a, func_94214_a, func_70091_d, func_77569_a, func_77572_b, func_151545_a, func_143025_a, func_70105_a, func_70107_b, func_77946_l): not checked. TODO for the fresh agent: the features file merged outline has golden_eye at 1039 and 1382 (two entries, check for duplicate), and golden_eye_recharge_recipe at 1670 (the recipe feature id is already there; reuse it). Also check mods/openblocks names: the item id golden_eye matches the outline. The eye part's engine gaps: no entity spawn-and-smooth-move hook checked yet (hook-find 'smooth' / 'entity move' not run); the flight is entity-side work. HOOKS: level_find_nearest_structure, entity spawn (not checked). CORE: none used. OPEN: the radius for the structure search; the namers' names; whether an entity-motion hook exists.

### 2026-12-29T23:08:44Z · @spec-writer

[spec-writer] partial: Eye part written (outline, hooks table, features, 8 tickets, about 590k); sleep part brought in line with the conductor's answers (no gap, no block placed). Every eye line and every sleep line checks clean except one stale merged entry, sleep_bag_continue_sleep in planning/mods/openblocks.features.json, which a check run created after I renamed the id; the conductor removes it.
Files: planning/mods/openblocks.parts/eye.md, planning/mods/openblocks.parts/eye.features.json, planning/mods/openblocks.tickets/eye.json, planning/mods/openblocks.parts/sleep.md, planning/mods/openblocks.parts/sleep.features.json, planning/mods/openblocks.tickets/sleep.json
STATUS: partial (the check is clean for eye and sleep lines except the stale merged entry below).
SPEC: planning/mods/openblocks.parts/eye.md (part outline; ## For base and a hooks table included).
REGISTRY: none (part mode).
TICKETS: eye 8 tickets, about 590k tokens (eye-golden-eye-contract-a/-b, eye-golden-eye-content, eye-flight, eye-golden-eye-entity, eye-golden-eye, eye-golden-eye-recharge, eye-golden-eye-render); sleep 6 tickets, 480k, unchanged in count. Keys depended on in other parts: none. The eye keeps its own copy of the smoother (src/eye/flight.rs) because crane.json has no ticket for EntitySmoothMove yet; groups.md lists crane as the eye's dependency, so the conductor may want to re-point eye-flight.
HOOKS: level_find_nearest_structure (radius in chunks), level_spawn_entity, declare_general_entity, general_entity_tick, entity_move_self, entity_teleport_to, entity_set_velocity, entity_remove, level_spawn_item, level_play_sound, use_item, player_is_secondary_use_active, tooltip, custom_data / set_custom_data, register_entity_renderers, register_crafting_recipe_serializer, build_creative_mode_tab_contents, item_bar. Sleep: living_set_sleeping_pos, can_continue_sleeping, living_stop_sleeping, living_clear_sleeping_pos, can_player_sleep, player_counts_for_sleep, sleepers_needed, player_deep_sleep. No engine gap found for the eye except the damage setter (follow-up).
CORE: none used (eye and sleep need no rekkit_core shape; the smoother is a local copy).
SLEEP CHANGES: no block is placed; the bed-like-block gap and the isInBed gap are removed from sleep.md (Gap now says none); the rules ticket names living_set_sleeping_pos and can_continue_sleeping. The feature id stays sleep_bag_isinbed_patch (the merged outline holds that id) but its attributes now describe the can_continue_sleeping answer, with no class patch.
NAMES NOT CHECKED: Java member names used in tickets that the decompiled file may spell differently: EntityGoldenEye#writeEntityToNBT, #readEntityFromNBT, EntityGoldenEyeRenderer#doRender, #getEntityTexture, GoldenEyeRechargeRecipe#matches, #getCraftingResult, EntitySmoothMove#MoveSmoother. The ticket agents confirm them with java-outline. The eye's target y (targetStructure 77-101) and the lang texts are not checked.
OPEN: 6 open questions in eye.md (damage setter; radius 100 chunks; eight searches per click versus one; target y; lang texts; crane smoother copy).

### 2026-12-30T00:27:39Z · @conductor

Closed after a check: eye outline, features file and 8 tickets are written; the stale entry sleep_bag_continue_sleep is gone from openblocks.features.json; fleet-tickets CHECK=1 is clean.
