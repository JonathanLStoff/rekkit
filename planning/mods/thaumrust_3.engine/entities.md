# Entities: engine calls

`XEvent` = `event: &mut XEvent<'_>`. Global hooks (`impl Hooks`) hear every mod's entities: return at once unless `event.kind` starts with `thaumrust_3:` (or is the vanilla kind you want). Id to handle: `host.entity(id: u32) -> Option<EntityRef>`; then `host.mob(entity) -> Option<MobRef>`, `host.projectile(entity) -> Option<ProjectileRef>`, `LivingRef::new(entity)`, `host.player(uuid: u128) -> Option<PlayerRef>`, `player.entity()`. Reads take `&dyn Host`, writes `&mut dyn ServerHost`.

## Can `entity_tick_pre` steer a projectile? Yes.
- It reaches snowballs, mod thrown types and the rest of the projectile list (`horizon-client .../creatures/projectile_targets.rs:286`, called at `creatures/mod.rs:5530`); the rustdoc of `entity_tick_each` is wrong.
- `entity_tick_listened(host: &mut dyn ServerHost, EntityTickListenedEvent)` must set `event.listened = true`, or no Pre comes.
- `entity_tick_pre(host: &mut dyn ServerHost, EntityTickPreEvent) -> Flow`: {dimension, entity: u32, kind, cancelled}. `host.entity(event.entity)` works there, and `set_velocity` counts in the same tick's move. `Flow::Cancel` skips the engine's tick (it hangs still). Server only.
- Trap: all Pres of the projectile family come first, then all moves, then all Posts (unless `r.entity_tick_each(kind)`).
- Our own: `mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs` (`tick`, `shard_tick`, `for_engine`).

## How the engine moves a thrown type (`horizon-client/src/projectiles.rs:2420`)
Each tick, in this order: `v.y -= 0.03` (0 with `set_no_gravity(true)`); `v *= 0.99` (0.8 in water); then it moves by `v` and looks for hits. To move by exactly `step`, give in Pre: `v = step / drag`, then `v.y += 0.03`.
## Types
- JSON `data/thaumrust_3/horizon/entity_type/<name>.json`. Thrown: `{ "template": "minecraft:snowball", "item": "thaumrust_3:x", "damage": 2.0 }`, one type per item. Living: {template, attributes, width + height, baby, sounds, experience_multiplier, allowed_in_peaceful, shadow_*}.
- Neither; nothing can move it (`teleport_to`, `set_velocity`: true, no effect): `r.declare_general_entity(path: &str, category: GeneralEntityCategory, width: f64, height: f64, save_policy: GeneralSavePolicy, summonable: bool, tracking_chunks: i32, update_interval: i32, payload_version: u16, required_features: &[&str]) -> Result<(), GeneralEntityRegistrationError>`. Categories Misc, Monster, Creature, WaterCreature; policies Save, NoSave.

## Per tick
`r.entity_part("thaumrust_3:x", Part)`, then `EntityPart::general_entity_tick(host: &mut dyn ServerHost, GeneralEntityTickEvent)`: {kind, entity: EntityRef}. Runs for general types, and for our templated mobs after the template's tick. Not for thrown types nor vanilla ones: use `entity_tick_pre` / `entity_tick_post`.

## Goals
- `EntityPart::register_goals(&self, goals: &mut GoalRegistrar<'_>)`: `goals.add_goal(priority: i32, goal)`, `goals.add_target_goal(priority: i32, goal)`.
- `trait Goal`: required `flags(&self) -> GoalFlags`, `can_use(&mut self, cx: &mut GoalContext<'_>) -> bool`; optional `can_continue`, `start`, `stop`, `tick`, `requires_update_every_tick(&self) -> bool`, `is_interruptable`, `name(&self) -> &'static str`.
- `cx`: `mob()`, `host() -> &dyn Host`, `random()`, `move_to(at: [f64; 3], speed: f64) -> bool`, `stop_navigation()`, `look_at(at)`, `set_target(Option<LivingRef>) -> bool`, `attack(LivingRef) -> bool`, `jump()`, `delta_movement()`, `set_delta_movement(v) -> bool` (flight).
- Trap: `cx` cannot write the world. Note what to do, do it in `general_entity_tick`.
- Template's goals: `MobRef::goals(host) -> Option<Vec<MobGoalEntry>>` {priority, id, running}; `remove_goal(host, id: &str) -> Option<usize>`, `remove_target_goal(host, id: &str) -> Option<usize>`, `reset_goals(host) -> bool`. Do it in `entity_join_level(host: &mut dyn ServerHost, ..) -> Flow` {entity: u32, kind, pos, loaded_from_disk}, also after a load (that the goals are readable there: UNCONFIRMED).
- `set_target(host, Option<LivingRef>)`, `set_persistence_required(host)`, `set_no_ai(host, bool)`, `move_to(host, at, speed)`: all `-> bool`.

## Spawning
| what | call |
|---|---|
| mob | `LevelRef::spawn_mob(host, kind: &str, pos: [f64; 3], SpawnReason) -> Option<EntityRef>` |
| general type | `LevelRef::spawn_entity(host, kind: &str, pos, &spawn) -> Option<EntityRef>`, `let mut spawn = EntitySpawn::new(SpawnBody::General); spawn.velocity = v;` |
| thrown, by an owner's look | `host.spawn_projectile_from_rotation(owner: LivingRef, &Identifier, &ItemStack, offset: f32, power: f32, inaccuracy: f32) -> Option<ProjectileRef>` |
| thrown, any place and motion | `host.summon(dimension: &str, kind: &str, pos: [f64; 3], nbt: Compound) -> Option<u32>` with `Motion` in the nbt (`moving()` in our projectiles.rs), then `ProjectileRef::set_owner(host, Option<EntityRef>) -> bool` |
| item | `LevelRef::spawn_item(host, x, y, z, stack, pickup_delay: u32) -> Result<Option<EntityRef>, StackWriteError>` |

Traps: `SpawnBody::Thrown` always answers `None`; so does any `spawn.owner`. `summon` works only in the level in place. Dispensers do not throw our types: `ItemPart::dispense_item` + `summon`.

## Projectile impact
`hears_projectile_impacts(&dyn Host, ..)`: set `event.hears = true`. `projectile_impact(host: &mut dyn ServerHost, ProjectileImpactEvent) -> Flow`: {dimension, projectile: u32, kind, owner: u32, entity: Option<u32>, entity_kind, block, face, at}. Cancel leaves the projectile alive: `entity.discard(host)` yourself.

## Damage, drops, clicks
- `EntityRef::hurt(host, damage_type: &str, amount: f32, direct: Option<EntityRef>, causing: Option<EntityRef>) -> Option<bool>`.
- `living_incoming_damage(level: &mut dyn LevelRandomHost, ..) -> Flow`: {entity: i32, kind, source, victim, weapon, container}. No ServerHost.
- `living_drops(host: &mut dyn ServerHost, ..) -> Flow`: {entity: u32, kind, player: Option<u128>, recently_hit, drops: &mut Vec<ItemDrop>}. `living_death(host: &mut dyn ServerHost, ..) -> Flow`.
- `living_change_target(host: &dyn Host, ..) -> Flow`: {mob, new_target: &mut Option<LivingRef>}.
- Right click: `entity_interact(host: HostSide, ..) -> Option<InteractionResult>`: {hand, entity: i32, kind, stack}. The player: `host.acting_player()`.

## Other `EntityRef` calls
`position`, `velocity`, `rotation`, `eye_position`, `view_vector`, `bounding_box`, `is_alive`, `on_ground` (all `Option`); `set_velocity(host, [f64; 3])`, `push(host, delta)`, `teleport_to(host, pos, Option<[f32; 2]>)`, `set_no_gravity(host, bool)`, `set_remaining_fire_ticks(host, i32)`, `discard(host)`, `start_riding(host, vehicle: EntityRef, force: bool)`, `stop_riding(host)`, `eject_passengers(host)` (all `bool`). Players: `PlayerRef::set_velocity`. Nearby: `LevelRef::entities_in(host, min: [f64; 3], max: [f64; 3]) -> Option<Vec<EntityRef>>`. Dropped items: `ItemEntityRef` `stack`, `set_stack`, `set_pickup_delay`.

`fire_immune(h) -> Option<bool>` (S, by type), `fire_ticks(h) -> Option<i32>` (S). An xp orb with a speed (S): `host.summon(dimension, "minecraft:experience_orb", pos, {Value: Short, Motion: [Double; 3]})`; `award_experience` picks its own.

## Saved data and owner
```rust
static SHARD: AttachmentType<Shard> = AttachmentType {      // ours: projectiles.rs:64
    namespace: "thaumrust_3", name: "frost_shard", default: Shard::default,
    codec: Some(AttachmentCodec { encode, decode }), copy_on_death: false, sync: false,
};
```
- `get_existing(store, holder) -> Result<Option<T>, AttachmentError>`, `get -> Result<T, _>`, `set(store, holder, value) -> Result<(), _>`, `remove -> Result<Option<T>, _>`; `store` is the `host`; `Holder::Entity(u32)`, `Player(u128)`, `BlockEntity([i32; 3])`, `Chunk([i32; 2])`, `Level`.
- encode `fn(&T) -> Result<Compound, AttachmentError>`, decode `fn(&Compound) -> Result<T, AttachmentError>`. Trap: `codec: None` is not saved, and with `sync` or `copy_on_death` it is an error.
- Only to its own player: `OwnerAttachmentType::new(namespace, name, default, codec)`.
- `r.entity_part_with_state(..)`: mobs and general types only.

## Learned by tickets (from the engine's source, not from play)
- A general entity cannot be moved inside its level (`teleport_to` does nothing for it): anything that flies or falls is a thrown type (`horizon/entity_type/<name>.json`, template minecraft:snowball), moved in `entity_tick_pre`, its hits taken in `projectile_impact`.
- Thrown types, two ways to move: velocity set each tick (smooth; the engine stops it at an entity even when the impact is cancelled, and applies a cobweb's slowing itself), or cancel the tick and `teleport_to` (exact, but looks stepped at 20 a second).
- `EntityRef::level(host)` returns `Option<LevelRef>`; `BlockKey::id(host)` returns `String`; `next_int_bound` returns a `Result`; `BlockPos` has no `Into<[i32; 3]>`.
- Mob goals: replaced in `entity_join_level`; a mob's own rules used in glue/entities/mobs/zombies.rs: `finalize_spawn` (no babies, gear), `mob_spawn_placement_check` (where it may spawn), `living_incoming_damage` (each hit), `living_conversion_pre`. A second skin or scale: `register_entity_layers`, `render_living_pre`, `register_entity_render_state_modifiers`, same file.
- A mob's own root keys: `/summon` and `/data` keep keys the engine does not know. Read `EntityRef::nbt(host) -> Option<Compound>` in `entity_join_level`, write `merge_nbt(host, Compound) -> bool` (S). Trap: a merge reloads the mob; its goals stay, its hurt cooldown is lost (`damage_cooldown_time(host)`, `set_damage_cooldown_time(host, ticks)`).
- Goals: `MobRef::goals(host)`, `target_goals(host)`; `remove_goal(host, goal.id)`. With none left, move the mob from `general_entity_tick`: `set_velocity` there is the next tick's move, then the engine takes drag 0.91 and gravity 0.08 * 0.98.
- Blaze template: fire immune, hurt by water and rain, `v.y *= 0.6` in the air before the move when falling, rises to a vanilla target; its client makes large smoke and `entity.blaze.burn`, dropped in glue/entities/mobs/firebat.rs by `client_particle_added` and `play_sound` (both get a `LoopContext`, no host).
- `PlayerRef::entity()` is an `EntityRef`, not an `Option`; `bounding_box` is `[[f64; 3]; 2]`; `EntityRef::kind(host)` is a key: `.id(host)`. `LivingRef::last_attacker(host)`, `has_line_of_sight(host, EntityRef)`; `LevelRef::online_players(host)`, `is_redstone_conductor(host, pos)`, `level_event(host, id, pos, data)`. Immunity: `entity_invulnerability_check(_: LevelSide, event)` {kind, source, invulnerable}.
- A mob spawn check has no random (`&dyn Host`): firebat.rs `draws` makes one from place and time.
- Golems (glue/entities/golems/body.rs, compiled, not played): `mob.ai_paused(host) -> Option<bool>`, `mob.set_ai_paused(host, bool) -> Result` (saved with the mob: undo it in `entity_join_level`), `mob.stop(host)` ends its path. `living.attribute_base(host, id) -> Option<f64>`, `set_attribute_base(host, id, f64)`, `equipment(host, EquipmentSlot)`, `set_equipment(host, slot, Option<ItemStack>) -> Result`, `effect(host, key)` with `host.effect_key(id) -> Option`.
- `level.state_is_suffocating(host, state, pos)`, `level.block_face_sturdy(host, pos, BlockFace::Up, SupportType::Full)`: `Option<bool>`. `level.send_particles(S, &ParticleOptions, None, at, spread, speed, count)`.
- Golem goals (glue/entities/golems/goals_common.rs, compiled, not played): `Walk::begin / step` goes to a place and gives up; `home(cx)`; doors open by themselves. Work goals take priorities 1 to 4, in a second `entity_part` of the same type. A goal reads no attachment (`get_existing` needs a `&mut` store): leave a note in `general_entity_tick`, where the mob is back in the level and all `MobRef` calls answer.
- `MobRef` (S): `is_done`, `wanted_position` (next point of the way), `target`, `can_open_doors`, `can_pass_doors`, `can_float` (`Option`), `set_can_open_doors / set_can_pass_doors / set_can_float(host, bool) -> bool`, `set_navigation_speed(host, f64) -> bool` (a factor). `EntityRef::horizontal_collision(host)`, `is_in_water(host)`, `is_in_lava(host)`: `Option<bool>`; `nbt` needs `&mut dyn ServerHost`.
- A golem that brings its load home (glue/entities/golems/gather.rs, compiled, not played): `gather::put_home(S, entity) -> bool` each tick, and the goal `gather::AtContainer` at priority 1. `ItemEntityRef::set_stack(S, stack) -> Result<bool, StackWriteError>`; `entity.discard(S)` for the last one. A chest's lid (S): `level.block_event(host, pos, BlockKey, 1, viewers: i32)`, its sound is yours.
- A golem that fetches from marked containers (glue/entities/golems/supply.rs, compiled, not played): the pure `plan` answers Take, Walk or Nothing from the markers, the home's slots and a reader of slots; the tick does it, `GoToSupply` only walks. The stone golems do the reverse in provide.rs (compiled, not played): `Game::at(S, level).native_fits(pos, side, &Stack) -> bool` asks for room without changing anything.
- A golem that harvests (glue/entities/golems/harvest.rs, compiled, not played): `level.block_drops(S, pos, None, None)` only rolls the loot: it ignores the rule `minecraft:block_drops`, so ask `host.game_rule(id) -> Result<GameRuleValue, _>` (S). `state.property(&host.block_states(), name) -> Result<Option<&str>, _>` borrows from `block_states()`: bind that first. A crop that cannot stand becomes air in `update_from_neighbour_shapes_typed`; cane and cactus do not, they break in a tick of their own.
- The tallow golem at a crucible (glue/entities/golems/water.rs, compiled, not played): it acts only with `tallow_job` Crucible, its goal has priority 3. Trap: when a walk ends, the walk home may start before the next look, so the goal notes `arrived` and the tick looks at once. `make agent-gate` and `check-mods` passed a file that did not compile: run clippy with `--manifest-path mods/thaumrust_3/hooks/Cargo.toml`.
- The tallow golem at an alembic (glue/entities/golems/essence.rs, compiled, not played): only with `tallow_job` Alembic, goals 1 and 3. Glass phials are in its slot (`filter()[0]`), filled ones in `carried`. The pure `plan` asks the world through the trait `Look`, so tests give it a made-up one. The alembic's `facing` points at its crucible.
- No call tells a creeper's fuse: root key `ignited`, or its goal `Swell` running with the target within 7 blocks and in sight. No call opens a door: set `open` on both halves and play the sound. `host.block_in_tag(BlockKey, "minecraft:mob_interactable_doors") -> Option<bool>`; `host.block_states().sound(state) -> Option<BlockSoundType>` {step, volume, pitch, ..}.
- `living_drown(_: &dyn LoopContext, LivingDrownEvent) -> Flow`: Cancel, no drowning. `entity_leave_level(S, ..)` {entity, kind, reason}: drop there what you keep per entity id.
- A general entity saves only its own fixed keys, `Payload` bytes and attachments: other root keys of a `/summon` (`Item`, `Age`) are lost. A thrown type keeps them (`Item` is its own; the rest stay as they were summoned: `merge_nbt` does not reload a thrown type, so live values belong in an attachment). Read them in the first tick with `EntityRef::nbt(host)`; ours: glue/entities/special_items.rs.
- Stack to and from NBT: `ItemStack::to_saved_nbt(&self, host: &dyn Host) -> Option<Compound>`, `from_saved_nbt(host, &Compound) -> Option<ItemStack>` (S and C). A renderer has no host: build the stack in the `EntityRenderStateModifier`, draw it with `draw.item(&stack, ItemDisplayContext::Ground, None, seed)`.
- Pickup: `PlayerRef::give_stack` drops what does not fit, so count the room first (`inventory_slots(host) -> Option<Vec<(u32, ItemStack)>>`, slots under 36, `ItemStack::is_stackable_with`); it plays the pickup sound itself. `is_spectator(host)`, `is_creative(host)`: `Option<bool>`.
- Moving a player (glue/blocks/arcane_levitator.rs, compiled, not played): `EntityRef::set_velocity` is false for players. Client: `host.set_local_player_velocity([f64; 3])`, `reset_local_fall_distance()`; own speed and box from `local_player()?.entity()`. Server, each tick: `PlayerRef::hold_up(host)` (no fall, no kick for flying; lasts through the next tick). Others: `EntityRef::reset_fall_distance(host)`. Entity to player: `living.player(host) -> Option<PlayerRef>`.
- See-through faces in a renderer: `ClientHost::create_dynamic_texture(&Identifier, w, h, rgba)` in `client_tick_post` with a world open, never in `model_baking_completed` (render.md), `render_assets().entity_translucent(&id)`, then `draw.textured_quad(ty, corners, uv 0..1, 0xRRGGBB)`; `draw.unlit(true)` for full light.
- "registered for thaumrust_3:x, which is no entity type" (renderer or render-state modifier): the content file `horizon/entity_type/x.json` is missing; the registration is not too early.
- "Native entity parts asked off a game thread (horizon-worker-N)": chunk generation (`vanillagen/structure_mobs.rs`) builds a throwaway mob, vanilla ones too, only to save it into the chunk; it is built again, with its goals, when the chunk loads. Any mod with an `entity_part` can get it: nothing to add in `entity_join_level` (from the source, not from play).
- Phantom template (glue/entities/mobs/wisp.rs, compiled, not played): flies without gravity. With its goals removed its move control still steers it, so also `set_ai_paused(host, true)`; then fly it from `general_entity_tick`. Daylight burns only the tag `minecraft:burn_in_daylight`, which has none of our types. Its client makes `minecraft:mycelium` dust and `entity.phantom.flap`, dropped in wisp_look.rs.
- Our spawners check light, room and liquid themselves before `spawn_mob` (`may_come`, `fits` in glue/flux_events.rs, compiled, not played). `level.difficulty(h) -> Option<&str>` ("peaceful"); `Heightmap::MotionBlocking` counts leaves too.
- The iron guardian (glue/entities/golems/guard.rs, compiled, not played): the tick chooses and strikes, its goal (priority 3) only walks; `guard::target(entity) -> Option<u32>` is whom it may attack now. `EntityTypeKey::category(h) -> Option<MobCategory>` (our golems are Monster, villagers and iron golems Misc), `LivingRef::is_tamed(h)`, `swing(S, Hand::Main, false)`.
- The Dart Launcher (glue/entities/golems/darts.rs, compiled, not played): the goal (priority 2) notes the shot, the next `general_entity_tick` summons the dart with `Motion` and `damage` in its nbt. The dart is steered as an arrow in `entity_tick_pre`; stuck, its tick is cancelled and a synced attachment keeps its direction for the renderer.
- A mob's kill counted as a player's: merge `last_hurt_by_player_memory_time` (Int, enough for experience) and `last_hurt_by_player` (IntArray, an online player's UUID: loot tables need it) into the victim before `hurt`, then restore its damage cooldown.
- What golems show (glue/entities/golems/render.rs, compiled, not played): a synced attachment, written only on a change, read in the `EntityRenderStateModifier` with `host.query(&TYPE)?.get(AttachmentHolder::Entity(entity))`. `render::start(S, entity, Motion::Act)` raises both arms, `Motion::LeftArm` the left one.
- `level.has_collisions(host, [x0, y0, z0, x1, y1, z1]) -> Option<bool>`; `level.with_random(host, |random| ..) -> Option<R>`; `next_float()` is a plain f32. `living_incoming_damage` cannot write the entity: note the hit (`event.source.causing`, `.direct`: i32 ids, 0 is none), read it in the next tick.
- `entity_join_level` hears vanilla thrown types too. `Flow::Cancel` takes the entity out before it ticks, and a `/summon` of it then reports failure; `host.projectile(e)?.owner(&*host)` is asked there for the thrower. Example: glue/owner_rules.rs (compiled, not played).
- What a golem carries (glue/entities/golems/render_extras.rs, compiled, not played): `hold(C, &stack) -> Hold` chooses the pose (block, flat, jar), `draw(draw, &stack, hold, seed)` draws it. An item id on the client: `stack.item().id(host) -> String` (`item_key_id` is not reachable through `mod_api`). `block_sprites` goes by the baked model, so blocks drawn by code (chests, shulker boxes) are named by id there.
