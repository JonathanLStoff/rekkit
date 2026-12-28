### Armed ore entity
`EntityArmedOre#func_70071_h_`, `#explode`. Size 0, no collision or picking, no gravity or movement: it stays at the block's centre. Tracking range 80, every 5 ticks.
- Fuse 80, `fuse-- <= 0`: it explodes on its 81st tick, and is gone whether it explodes or not.
- It explodes only if the block at its position is still the block it was made for: power 2, fire, blocks broken, no source entity. It ignores `mobGriefing`.
- Smoke each tick at its y + 0.5 (the top of the block) while that block is there.
- Saves `Fuse` (byte) and `STarget` (block id). With no target it never explodes.

### Armed ore on Horizon
Spawning, ticking and exploding are all in the mod API:
- `Registrar::declare_general_entity("armed_ore", GeneralEntityCategory::Misc, 0.0, 0.0, GeneralSavePolicy::Save, true, 5, 5, 1, &[])`: 5 chunks is the original's 80 blocks. Pickable and collidable are off by default.
- `Registrar::entity_part_with_state("rusty_nether_ores:armed_ore", part)`: the state (`EntityPartState`, an `AttachmentType` with a codec) is the fuse and the target block id. The part's `general_entity_tick` has a `ServerHost`.
- Spawner (the hazards ticket): `level_spawn_entity(level, "rusty_nether_ores:armed_ore", centre, &EntitySpawn::new(SpawnBody::General))`, then the state on the returned handle in the same call.
- Explosion: `level_explode(level, None, pos, 2.0, true, ExplosionInteraction::Block, ExplosionSettings::default())`. `Block` ignores `mobGriefing`; `Mob` would not.
- Smoke: `level_send_particles` from the tick, count 1, no spread. Removal: `entity_discard`.
- `register_entity_renderers`: a renderer for the type that draws nothing.

### Hellfish entity
`EntityHellfish`, on the silverfish. Tracking range 160.
- Health 12.5. Rolled per mob: speed 0.925 to 1.025, attack damage 1.5 to 2.5, knockback resistance 0 to 1. Fire immune, step height 1.
- `#func_70652_k`: before each hit, also one that is blocked, the victim burns for 3 seconds.
- The 1.7.10 silverfish it extends looks for players within 8 blocks (from vanilla, which is not in our archives).

### Hellfish calling and hiding
`EntityHellfish#func_70626_be`, each tick. It first runs the silverfish's own turn (`super.func_70626_be`, vanilla, not in our archives) with the countdown saved and put back, so **a hellfish also does what a silverfish does with stone**: idle, it hides in stone it can infest, and hurt, it frees silverfish from infested blocks around it. Then its own part, in this order:
- **Calling**: 20 ticks after a hit by an entity or by magic (a hit during the count does not restart it), it goes through y, then x, then z offsets in the order 0, 1, -1, 2, -2 up to 5, 10, 10. Each `hellfish_netherrack` found is broken without drops (`mobGriefing` off: set to netherrack), then a 1 in 2 chance stops the search.
- **Two come out of each called block**: removing it frees one (`BlockHellfish#func_149749_a`) and the call spawns another.
- **Hiding**: with no target and no path it looks at one of its 6 neighbours, at random, of the block at its y + 0.5. If that is netherrack, 1 in 3: the block becomes `hellfish_netherrack` with no block update, the mob puffs and is gone. Otherwise it picks a new place to walk to. `mobGriefing` does not matter here.
- With a target but no path to it, it forgets the target. The port waits 20 ticks and never does so within 2 blocks: Horizon's path is also done for a moment when it reaches its target.
- `#func_70783_a`: it prefers to walk on netherrack.

### Hellfish on Horizon
- Content file `data/rusty_nether_ores/horizon/entity_type/hellfish.json`: `template` `minecraft:silverfish`; `attributes` `minecraft:max_health` 12.5, `minecraft:movement_speed` 0.312 (Q6), `minecraft:attack_damage` 2, `minecraft:step_height` 1, `minecraft:follow_range` 8. Tracking is the template's: a file cannot set it.
- Rolls on the first tick, once, kept in the part's state: `living_set_attribute_base` for speed (`sqrt(0.1 * old)` of the original's 0.925 to 1.025, so 0.304 to 0.320), attack damage and knockback resistance. `finalize_spawn` does not run on every spawn path.
- Keep the template's `SilverfishWakeUpFriendsGoal` and `SilverfishMergeWithStoneGoal`: they are the silverfish's own turn above, at today's vanilla rates, and the second is also its stroll.
- Calling and hiding: the part's `general_entity_tick` (after the template's own tick), with `level_set_block`, `level_destroy_block`, `level_random`, `mob_target`, `mob_is_done`, `entity_discard`.
- `living_damage_post` cannot write to the level. It notes the hurt hellfish and the burning victim; the next tick starts the count, and burns the victim with `entity_set_remaining_fire_ticks` (60, if it has less).
- **Fire immunity is not in the entity type file.** `entity_invulnerability_check` sets `invulnerable` for damage in `#minecraft:is_fire`, and the tick calls `entity_clear_fire`.
- No call for the walking preference (`getWalkTargetValue`): left out.
- Texture: an entity type file has no texture key. `register_entity_renderers` replaces the template's model, so the renderer builds the silverfish model (vanilla's `SilverfishModel`: 7 body segments and 3 scale layers, with its wriggle) as a `ModelPart` tree and draws it with `model_part` and the original 64x32 `hellfish.png`.
