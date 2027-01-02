---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: independent review 4 of 4: maps, death, crane, egg, eye, sleep

## Description

## Comments

### 2026-12-31T06:22:43Z · @parity-critic

[parity-critic] done: Review 4 of 4 (maps, death, crane, egg, eye, sleep), by reading: 1 blocker (fire and lava break a carried block), 1 major (which blocks the magnet lifts), 4 follow-ups with minor points; nothing lost or doubled at a death; the golden eye has no finding.
Method: reading only. Nothing was built, tested or played.
death: PlayerDeathHandler, TileEntityGrave, BlockGrave, PlayerInventoryStore, CommandInventory, ModelGrave, TileEntityGraveRenderer. 1 minor. No path found that loses or doubles a dead player's things.
maps: MapDataBuilder, MapDataManager, HeightMapData, EntityCartographer, EntityAssistant, EntitySmoothMove, ItemCartographer, ItemEmptyMap, ItemHeightMap, projector (block, tile entity, container, screen, renderers), Trackball, HeightMapRenderer, cartographer model and renderer, MapCloneRecipe, MapResizeRecipe. 2 minor (one follow_up).
crane: EntityMagnet, EntityMountedBlock, EntityBlock, BlockManipulator, CraneRegistry, ItemCraneControl, ItemCraneBackpack, MagnetWhitelists, ModelCraneBackpack; EntityMagnetRenderer and EntityBlockRenderer read, their drawing compared only in part. 1 blocker, 1 major.
egg: TileEntityGoldenEgg, BlockGoldenEgg, TileEntityGoldenEggRenderer, EntityMiniMe, EntityAIPickupPlayer, EntityAIBreakBlock, EntityMiniMeRenderer, ModelMiniMe. 1 minor (two sounds); both crane findings hold for lifted blocks here too.
eye: ItemGoldenEye, EntityGoldenEye, EntityGoldenEyeRenderer, GoldenEyeRechargeRecipe, recipes in Config. No finding.
sleep: ItemSleepingBag, SleepingBagRenderHandler, ModelSleepingBag, recipe in Config. 1 minor.
Decided by the conductor, but not in openblocks.differences.md (no follow_up): a sleeper wakes when the ground under the bag is taken away (the original sleeps on); a command block is never lifted (the original's test would take it).
Not looked at: MagnetControlAdapter and the turtle magnet (left out on purpose), src/death/gzip.rs, ModelEgg's box numbers against ours, src/egg/mini_me_model.rs against the biped model, the unit tests, the contracts except where a finding touches them.
Vanilla 1.7.10 is not decompiled here: what rests on it is said in each finding.

## Resolution

### 2026-12-31T06:22:44Z · @conductor

Review 4 of 4 (maps, death, crane, egg, eye, sleep), by reading: 1 blocker (fire and lava break a carried block), 1 major (which blocks the magnet lifts), 4 follow-ups with minor points; nothing lost
