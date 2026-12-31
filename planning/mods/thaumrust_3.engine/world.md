# World, messages, data (thaumrust_3)

`h` = `host: &dyn Host` (server or client), `S` = `host: &mut dyn ServerHost`, `P` = `[i32; 3]`, `F3` = `[f64; 3]`. Hooks `(&self, host, event)` belong to the one `impl Hooks` of `lib.rs`. `None`, `Err`, `false`: mostly "not loaded".

## 1. Level (`level: LevelRef`, `Copy`)

Get it: `host.level(dimension: &str) -> Option<LevelRef>`; `block_entity_ref.level(h)`; `event.level` in level ticks.
- Read (h): `is_loaded(h, P) -> bool`; `block_state(h, P) -> Option<BlockState>`; `block(h, P) -> Option<BlockKey>` then `.id(host)`; `block_property(h, P, key: &str) -> Option<String>`; `biome_at(h, P) -> Option<String>`; `biome_in_tag(h, biome, tag)`; `brightness(h, LightLayer, P)`; `can_see_sky(h, P)`; `game_time(h)`, `seed(h) -> Option<i64>`; `is_raining(h)`; `structures_at(h, P) -> Option<Vec<StructureAt>>`.
- Entities (h): `entities_in(h, min: F3, max: F3) -> Option<Vec<EntityRef>>`; `online_players(h) -> Option<Vec<PlayerRef>>`; blocks on a line: `clip(h, from: F3, to: F3, ClipBlock, ClipFluid) -> Option<ClipHit>`.
- Write (S): `set_block(S, P, BlockState, BlockUpdateFlags) -> Result<bool, LevelWriteError>` (`BlockUpdateFlags::{NEIGHBORS, CLIENTS, KNOWN_SHAPE, SUPPRESS_DROPS, ..}`); `remove_block(S, P, moved: bool) -> bool`; `destroy_block(S, P, drop: bool, tool: Option<&ItemStack>, collect: bool) -> Result<Option<Vec<ItemStack>>, StackWriteError>`; `block_drops(S, P, tool, entity)`, same result; `bone_meal(S, P)`; `set_weather(S, clear_ticks: i32, weather_ticks: i32, raining: bool, thundering: bool) -> bool`; `strike_lightning(S, at: F3, visual_only: bool) -> bool`.
- Spawn (S): `spawn_mob(S, kind: &str, F3, SpawnReason) -> Option<EntityRef>`; `spawn_entity(S, kind: &str, F3, &EntitySpawn) -> Option<EntityRef>`; `pop_resource(S, P, ItemStack) -> Result<Option<EntityRef>, StackWriteError>`; `award_experience(S, x, y, z, u32)`.
- Sound (S): `play_sound(S, sound: &str, at: F3, SoundSource, volume: f32, pitch: f32) -> bool`.
- Explosion (S): `explode(S, source: Option<EntityRef>, center: F3, radius: f32, fire: bool, ExplosionInteraction, ExplosionSettings) -> Result<(), ExplodeError>`; `ExplosionInteraction::{None, Block, Mob, Tnt, Trigger}`.
- Random (S): `level.with_random(S, |r| r.next_int_bound(500)) -> Option<T>`; `r`: `next_int_bound(i32) -> Result<i32, InvalidBound>`, `next_gaussian() -> f64`. `level.random(h)` is only a copy.

## 2. Ticks and later work

- `fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent)`: match `HostSide::Server(host)`: it runs on the client too.
- Block: `schedule_block_tick(P, BlockKey, delay: i32) -> bool` on `LevelTicksHost`, answered by the part's `tick_block`; random: `random_tick`.
- `host.schedule_task(delay_ticks: u32, token: u64) -> Result<TaskId, ScheduleError>` (S), answered by `scheduled_task` (S): `owner: &str, token`; check `owner`. Tasks are not saved: use an attachment for that.

## 3. Chunks: load, save, first generation

- `fn chunk_load(&self, host: S, event: &mut ChunkLoadEvent<'_>)`: `dimension: &str, chunk: [i32; 2], new: bool`. Only queue here; write from the level tick once neighbours are loaded.
- Chunk attachments save with the chunk: no save hook.

## 4. Saved data (attachments)

```rust
static REGEN: AttachmentType<i32> = AttachmentType {
    namespace: "thaumrust_3", name: "regen", default: || 0,
    codec: Some(AttachmentCodec {
        encode: |n| Ok([("n".into(), Tag::Int(*n))].into()),
        decode: |c| match c.get(&"n".into()) { Some(Tag::Int(n)) => Ok(*n), _ => Err(AttachmentError::Decode) },
    }),
    copy_on_death: false, sync: false,
};
```
Trap: `set` runs `encode` at once, so a big value once a tick. `Tag::String` holds 65,535 bytes, `ByteArray` more.
- `REGEN.get(host, holder) -> Result<T, AttachmentError>` stores the default; `get_existing`, `has` do not; `set(host, holder, value)`; `remove(host, holder)`; `get` clones.
- `Holder::{Level, Chunk([x, z]), BlockEntity([x, y, z]), Entity(id), Player(uuid)}`. The first three mean the host's current level (`host.dimension()`): write from its own tick.
- `codec: None` is not saved. `sync: true` sends to everyone. Only to its player (research): `OwnerAttachmentType::new("thaumrust_3", "research", default, AttachmentCodec { encode, decode }).copy_on_death()`, then `X.set(host, event.player, value)`.

## 5. Messages, chat, login

- Register in `register(r)`: `let mut p = r.payload_handlers(); let mut v = p.registrar("1");` then
  `v.play_to_server_typed::<Msg>(PayloadId("thaumrust_3:msg".into()), |value, cx| { let player = cx.player()..; Ok(()) })`; to the client `v.play_to_client_typed::<Msg>(PayloadId(..), |value, cx| ..)`. Keep the answers (`ToServer<Msg>`, `ToClient<Msg>`) in a `OnceLock`. `#[derive(PayloadCodec)] struct Msg { n: VarInt }`. Handlers only queue for a tick. Use: `mods/equivalent_rust_2/hooks/src/glue/charged.rs:119`, `:281`.
- Send: `to_server.send(host: &mut dyn ClientHost, &value)`; `to_client.send(S, player: PlayerRef, &value) -> Result<PayloadAccepted, PayloadSendError>`; `to_client.send_to_all(S, &value)`. By distance: loop `level.online_players(host)`.
- Chat: `player.tell(S, Text) -> Result<bool, TextFormError>`; `player.action_bar(S, Text)`. `Text::literal`, `Text::translate(key, Vec::new())`.
- `player_logged_in`, `player_logged_out` (S): `player: u128, name: &str`; `player_clone` (S). `host.player(uuid) -> Option<PlayerRef>`.

## 6. Commands

- `fn register_commands(&self, _: S, event)`: `event.commands.push(Command::op("thaumrust_3 node <pos:block_pos> <flux:integer>", 2))`. Kinds: `integer, block_pos, vec3, dimension, player, players, id, nbt` (`how-to/entities/server-commands.md`).
- `fn run_mod_command(&self, host: S, event: &mut RunModCommandEvent<'_>) -> Flow`: `event.command: &CommandInvocation { literals: Vec<String>, dimension, position, player, .. }`, `.argument(name: &str) -> Option<&CommandArgumentValue>`. Check `literals.first()`. `Cancel` = handled.
- Answer: `host.commands().feedback(Text) -> Result<(), TextFormError>`.

## 7. Generation

- Feature: `r.register_feature_type("x", config: Vec<DatapackField>, X)`, no namespace (`buildrust/hooks/src/glue/ground_gen.rs:30`); `trait FeatureType { fn place(&self, context: &mut dyn FeatureContext, origin: [i32; 3]) -> Result<bool, FeatureError>; }`. `context`: `random() -> &mut dyn RandomSource`, `block(P) -> Option<BlockState>`, `set_block(P, BlockState, BlockUpdateFlags) -> bool`, `biome(P)`, `height(HeightmapType, x, z) -> Option<i32>`, `block_entity(P, Compound) -> bool` (always false: `worldgen.md`), `state(BlockKey)`, `state_with(BlockKey, &[(&str, &str)])`. Biomes: `data/thaumrust_3/neoforge/biome_modifier/*.json`, `add_features`.
- From a tick (S): `level.place_feature(S, feature: &str, P) -> Result<bool, PlaceFeatureRefusal>`, `place_placed_feature`.
- Template: `host.structure_template(id: &str, at: P, StructureRotation, StructureMirror) -> Option<StructureTemplateSnapshot { size, blocks: Vec<{ pos, state, nbt }>, entities }>` (S) only reads: `set_block` each block.
- Village house: a pool file of our own with `"horizon:add_to": "<village pool>"` and `elements`; at most one: `lithostitched:limited`. `how-to/content-mods.md:1311`, `:1528`.
- Chest loot: `level.roll_loot(S, table: &str, origin: F3, tool: Option<&ItemStack>, entity: Option<EntityRef>) -> Result<Option<Vec<ItemStack>>, StackWriteError>`; `block_entity_ref.set_loot_table(S, table: &str, seed: i64) -> Result<bool, BlockEntityError>` (not for vanilla chests: `worldgen.md`); `host.block_entity(level, P) -> Option<BlockEntityRef>`.

## 8. Recipes, config, villagers, enchantments

- Own types: `r.register_recipe_type("thaumrust_3:arcane"); r.register_raw_recipe_serializer("thaumrust_3:arcane", "thaumrust_3:arcane");`, read `host.recipes_of_type(kind: &str) -> Arc<[Recipe]>`, `Recipe { id, kind, ingredients, results, json: Arc<Value>, .. }`; ours are in `json`. Client copy: push the types in `datapack_sync` (S, `recipe_types: &mut Vec<String>`), rebuild in `recipes_received` (C).
- Config: `glue::config::current(host.config_files())`, asked anew each time (`thaumrust_3 config set` changes it while the server runs; do not keep it); not in `client_setup` (refused); lib.rs reads it in `register_configs`.
- Profession: `fn register_villager_professions(.., event)`: `event.professions.register(ProfessionDefinition { key: ProfessionKey(Identifier), workstations, held_poi, acquirable_poi, requested_items, secondary_blocks, work_sound, trades: Vec<(u8, TradeSetKey)> })`. Skin: `textures/entity/villager/profession/wizard.png`, over the biome type's. The engine draws it by itself (adults only, a baby shows just the biome skin), then the level badge; `.png.mcmeta` `{"villager":{"hat":"full"}}` hides the biome's head and hat (`mobs/render.rs:1391`, `villager_hats.rs`).
- One villager (S): `host.merchant(entity) -> Option<MerchantRef>`, then `set_profession(S, &str) -> bool`, `set_level(S, i32)`, `set_xp(S, i32)` (keeps the job), `add_offer(S, MerchantOffer) -> Result<bool, StackWriteError>` on it.
- Enchantment: data file `data/thaumrust_3/enchantment/<x>.json`; `stack.enchantments() -> Vec<(String, u32)>`, `living.enchantment_level(h, EquipmentSlot, enchantment: &str) -> Option<u32>`.

**Cannot:** use a host in features, particle providers or entity renderers: queue in `chunk_load`, or pass state in.

## Learned by tickets (from the engine's source, not from play)
- Finished research: `glue::research`. (S) `is_complete`, `complete(S, player: u128, key) -> bool` (true if new; shows the popup), `known(S, player) -> Arc<Known>`; (C) `client_known()`, `client_is_complete(h, key)`, as of the last client tick; both `list(h) -> Arc<ResearchList>`. Requirements: `Known::has_requirements(&list, key)` on `known` or `client_known()`. `research give all` shows no popup.
- Attachments need `&mut` host, on the client too, so drawing hooks (`&dyn ClientHost`) cannot read them: copy them in a client tick. For an `OwnerAttachmentType` read there `X.key().get_existing(host, Holder::Player(uuid))`.
- Our messages go through `glue::net`: `to_player(S, PlayerRef, &Message)`, `to_near(S, level, from: F3, range, &Message)`; the client's handlers are in its `receive`; new ones are explained at the top of `src/net.rs`. Client code reads the server's options with `glue::net::client_config(h) -> ServerConfig`, not `config::current`.
- Effects others see (S): `glue::net_effects::block_sparkle(S, by: EntityRef, P, colour: i8)`, `block_bubbles(S, by, P, rgb: [f32; 3])`, `wisp_zap(S, source: EntityRef, target: EntityRef)`, `furnace_sparks(S, level, P, front: Facing)`; 64 blocks around `by`, `source` or the block. The bolt's drawer asks `net_effects::take_zaps() -> Vec<Zap { from, to }>` once a client tick (C).
- A payload handler runs on the receiving main thread by default: `cx.client_host()? -> &mut dyn ClientHost`, `cx.server_host()?`. `ToClient::send_near(S, level, center, radius, exclude: Option<PlayerRef>, &value)` leaves out a player at exactly `radius`.
- `client_player_logging_out(&self, host: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent)`: before the client's teardown; the player may be gone already.
- `glue::aura` offers add_node, draw_vis (doit false only tests), give_vis, spill_flux, closest, within_base, all_keys, is_nearby, node, change, pay: all take the host and work on the level it is in.
- `pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event)`: {pos, state (the removed one), entity, drops}, server, every removal but a block entity's removal of its own block in its tick. It has no dimension and may not change the world: put what must follow in a `Holder::Level` attachment and act on it in the level tick (glue/blocks/alembic.rs, `queue` and `tick`).
- `LevelHost::state_block(BlockState) -> Option<&str>` is the block's id, `block_state([i32; 3]) -> Option<BlockState>`; `context.hit_pos` in `state_for_placement` is the clicked block, `pos` the new one.
- `execute in <dimension> run ...` enters that level before a mod command runs.
- Coloured chat: `use mod_api::text::TextStyle;` (not in the root); `let mut s = TextStyle::default(); s.color = Some("blue".into()); s.italic = Some(true); Text::literal(..).with_style(s)`.
- Ground height (S): `host.surface_heights(host.dimension(), &[(x, z)], Heightmap::MotionBlockingNoLeaves) -> Result<Vec<Option<i32>>, String>`, one above the highest block; `Heightmap`, not `HeightmapType`. `level.dimension()` is a `DimensionKey`, not a `&str`.
- `bone_meal` is true only if something grew, also in water. `strike_lightning` strikes exactly at the point. `set_weather` has one time for rain and thunder, and is refused inside the weather hooks.
- `living.add_effect` is false when a stronger effect is active already; `host.living` also answers for armour stands.
- Our recipes: `glue::recipe_types::server_book(h)` / `client_book(h) -> Arc<RecipeBook>` (cached; JSON shape and look-ups in `src/recipes/book.rs`). `book::grid_item(&rekkit_core ItemStack) -> GridItem` for the grid; `GameFacts(h).in_tag(item, tag)` (aspect_table) answers `in_tag`.
- `tags_updated(&self, _: HostSide<'_>, _: &mut TagsUpdatedEvent)`: on the server the new recipes are in force by then, on first open and `/reload`; no world handles. The client's recipes arrive with `recipes_received(&self, &mut dyn ClientHost, &mut RecipesReceivedEvent<'_>)`: drop recipe caches there too.
- Client: `glue::aura_sync::with_known(host: &dyn ClientHost, |known: &mut KnownNodes, dimension: i32| ..) -> Option<R>` gives the aura nodes the client was told of; None outside a world. `Host::dimension() -> &'static str` needs an open world: on the client ask `host.local_player()` first.
- Our commands: `glue/commands.rs` (`node` in `glue/aura.rs`); add a usage and an `Order` there. A block that `aspect get|set` must reach: implement `AspectHolder` and add it to `HOLDERS`. More kinds: `word`, `text` (greedy, spaces too), `player` (a live `PlayerRef`), `[x:kind]` optional (then absent). Refuse with `host.commands().failure(Text)`. Tests: `CommandArgument::new(name: String, value)`; a `DimensionKey` cannot be made in a test, so parse from the literals and arguments.
- Recipes made in code: `data_pack_files(&self, S, event)`, push `("recipe/<ns>:<path>", json bytes)` to `event.files`, at each load, after the reload listeners' applies. The new tags are not there yet: a listener on `FileToIdConverter::json("tags/item")` reads the tag files, but only the winning pack's file of each. Conditions: `"neoforge:conditions": [{"type": "neoforge:item_exists", "item": ".."}]`, also `neoforge:not` {value}, `neoforge:tag_empty` {tag}.
- Items of a tag (both sides): `host.tags().items(host.tags().key(&Identifier::parse(tag)?)?) -> Option<Vec<ItemKey>>`; the client has its server's tags. `glue::smelting_bonus::metal_found(h, Metal) -> bool` says whether copper, tin, silver or lead is there; `roll(S, level, input, result, bellows) -> Option<ItemStack>` is the infernal furnace's bonus.
- `server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent)`: once, after the last save; the world is gone. Clear statics there: in single player they outlive the world.
- Particles of our own are made on the client: `client::particle_light::{sparkle, wisp, ..}`, `client::particle_block::{crucible_bubble, furnace_lava, ..}`. A server that knows more than the client sends a message (`net_effects`) or sets a `sync: true` attachment that the client tick reads (`TRAIL` in special_items.rs); a trail behind an entity is a branch in `projectiles::client_tick`, which leaves out paused ticks. A `ParticleProvider` sees no world and cannot make particles: pass the ground's height in `state` (`furnace_lava`). `particles/<x>.json` may name the game's sprites (`minecraft:lava`).
- Feature biomes: `context.biome(P)` is an opaque key. New chunk: `noise_biome_is([x>>2, y>>2, z>>2], id) -> Option<bool>`; running world (`None` there): compare with `host.biome_key(id)` from a level tick (`glue/worldgen/infused.rs`).
- `context.block_in_tag(P, TagKey)`: `host.tags().key(&Identifier)` once in `tags_updated` (S). Before a read `ensure_can_write(P)`: one outside ends the feature.
- Light at this hour (both sides): `level.get_sky_darken(h) -> Option<i32>`; `max(Block, Sky - darken)` of `brightness` is the old `getBlockLightValue`. `LevelWriteHost` has no such call: roll in `random_tick`, queue, read it in the level tick. A tree on a sapling from a tick, also for the hoe (S): `glue::blocks::magical_saplings::{grow_greatwood, grow_silverwood}(host, level, P) -> bool`; false changes and costs nothing.
- Far chunk (S): `level.load_chunk(host, [cx, cz]) -> bool` blocks until it is there, in any open dimension; held one tick. Mirrors in any dimension: `glue::blocks::magic_mirror::Worlds(host)` with `tc::magic_mirror::{Mirrors, valid_link}`.
- `block_entity_tick` runs on the server only. On the client: `block_entity_client_ticks` (`event.ticks = true`) and `block_entity_client_tick`, of a part keyed by type (examples: glue/blocks/nitor.rs, render_infusion_altar.rs). Another way for particles: let its `block_entity_submit` note what is in view (`event.pos`, `event.entity.nbt`, every frame) and make them in `client_tick_post`; it hears nothing of a block event, so count in the synced state. A creature burnt by a block: `entity_inside` queues, the level tick calls `entity.hurt(S, "minecraft:magic", 1.0, None, None)`, `entity.set_velocity(S, F3)`. Example: glue/blocks/crucible.rs (compiled, not played).
- Crucible (S): `glue::blocks::crucible::{get, set_aspect, add, take, eject, spill}`; `take` makes the rest spill at its next tick, `spill(game, pos, Some(left))` spills what a recipe left.
- Wand on a crucible (S): `glue::crucible_wand::vis_cost(&mut Game, P) -> Option<u32>` (full price; 0: it only spills; None: no crucible), pay it, then `perform(&mut Game, P, PlayerRef) -> bool` (research, notes, messages, result, spill). Compiled, not played.
- Aspects for the infusion altar (S): `glue::blocks::infusion_altar_sources::{find, tick, take, load, store}` with `tc::infusion_altar::sources::Sources` (`satisfy`, `needs` for the screen, `used` for the streams); `pos` is the north-west part.
- Own placement modifiers, a chunk's tree roll, flat worlds, the wizard: `worldgen.md`.
- Put a block in another's place (S): `level.update_from_neighbour_shapes_typed(S, P, state) -> Result<BlockState, _>` gives the state fitted to its neighbours (air: it cannot stand there), then `set_block`; `level.block_break_effect(S, P, old) -> Result<(), _>` shows and sounds the old one breaking (event 2001). The old `isBlockNormalCube`: `host.block_states().is_redstone_conductor(state) -> Option<bool>`. A state as data: `host.block_state_nbt(state) -> Option<Compound>` {Name, Properties}. Example: glue/items/world_wands.rs (compiled, not played).
- `level.is_thundering(h) -> Option<bool>`, like `is_raining`. Kind tags (both sides): `host.entity_type_in_tag(kind: &str, "minecraft:undead") -> bool`; block tags `host.block_in_tag(BlockKey, tag: &str) -> Option<bool>`. Effects: `host.effect_key(id) -> Option<EffectKey>`, `living.effect(h, key) -> Option<ActiveEffect>`. No read of the old `isAirBorne` was found: `entity.on_ground(h) == Some(false)`. Example: glue/blocks/research_table_bonus.rs (compiled, not played).
- Registering a villager profession whose trade_set files are missing stops every world from opening ("villager professions refused: UnknownTradeSet"): add data and registration together (seen in the game 2026-12-28).
