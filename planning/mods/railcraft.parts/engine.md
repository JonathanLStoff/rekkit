# Engine calls for RustyRails (Horizon, read-only)

Paths are relative to `horizon/` unless they start with `mods/` or `docs/` (then relative to the repo root). Facts only; guesses are marked.

## 1. Multiblock inventory from a non-master block

- Items: `level.capability(host, &ITEMS, pos, side)` (`docs/modding/src/concepts/capabilities.md:26`). A block entity's slots, by side, follow hopper rules, and `r.block_container(&block, ModContainer)` declares them (`crates/horizon-mod-vocab/src/parts/default_capabilities.rs:38`, `item/containers.rs:215`).
- Any block can answer with another position's container. Register `r.block_entity_capability_offer(&ITEMS, &kind, |level, pos, side, offer| ...)` (`parts/block_entities.rs:444`) or `r.block_capability_offer(&ITEMS, &block, ...)` (`parts/blocks.rs:121`). The provider gets a read-only `LevelHost`, `pos`, `Option<Direction>`, and calls `offer.offer(|host, at| Box::new(...))`. Doc: `capabilities.md:32` names "forward a multiblock port to its controller" as the use.
- Non-offer providers (`block_entity_capability`, `parts/block_entities.rs:409`, and `block_capability`, `parts/blocks.rs:73`) take `&mut dyn ServerHost` and can call `level.capability(...)` on the master's position.
- Lookup order and "first `Some` wins, no merge": `capabilities.md:36-44`.
- Working forward, same shape: `mods/buildrust/hooks/src/glue/refinery.rs:63` (`self.0.level.capability(host, &FLUIDS, self.0.pos, None)`), and `mods/buildrust/hooks/src/glue/fluids.rs:38-41` (a tank column answers per side).
- IC2 reactor chambers (`mods/inrustrialcraft_2/hooks/src/glue/reactor.rs:336-356`): each chamber is its own block entity with no slots. Its `use_item_on` finds the reactor beside it (`beside(&game, pos, REACTOR)`) and opens the reactor's own menu with `game.open_menu(reactor, player)`. The chamber's ticks (`reactor.rs:197-208`) read and write the reactor's grid through its position. Chambers do not expose the reactor's slots as ITEMS. That is the menu route, not a capability route.

## 2. Opening block B's screen from a click on block A

- Call: `PlayerRef::open_mod_menu(host, menu, title, extra, pos, replace)`, with `pos = Some(B)`. Wire form `player_open_mod_menu(player, menu, title, extra: Vec<u8>, pos: Option<[i32;3]>, replace: MenuReplace) -> Result<Option<i32>, OpenMenuError>` (`host/players.rs:1602`). Real use: `mods/buildrust/hooks/src/glue/pipe_gate.rs:33`.
- Block-entity shortcut in our helpers: `Game::open_menu(pos, player) -> bool` (`crates/rekkit_hooks/src/game.rs:623`), used by IC2's chamber (`reactor.rs:355`).
- Staying open: `menu_still_valid` (`hooks/menu_still_valid.rs:4-13`) is asked on the server each tick while a player has the menu of the block at `pos` open, and before each click. Vanilla's answer is "block entity present and eye within block interaction range plus 4 of each block behind the menu". A part can keep it open or close it. Menus with no block: `hooks/blockless_menu_still_valid.rs`.
- Menu slots and clicks: `native_menu_clicked` and the menu hooks in `hooks/menu_*.rs`.

## 3. Fluids: capability, per face and position, buckets and cells

- Capability: `FLUIDS: CapabilityKey<dyn ResourceHandler<FluidResource>>` (`block/fluid_capability.rs:249`). Name `horizon:fluids`. Per side and position: `level.capability(host, &FLUIDS, pos, Some(face))`, with `None` for no side (`crates/rekkit_hooks/src/game.rs:404`, `:425`; `mods/rustpower_2/hooks/src/glue/liquids.rs:176`).
- Our helpers: `Game::fill_fluid(pos, side, fluid, mb, commit) -> u32` (`game.rs:393`) and `Game::drain_fluid(pos, side, mb, commit) -> Option<(String,u32)>` (`game.rs:418`). Both run in a host transaction. `commit=false` previews.
- Declarative tanks: `ModFluidTanks` with `tanks` (capacity mB), `inputs`, `outputs`, `faces` (tank indices per side), registered with `r.block_fluids(&block, tanks)` (`mods/buildrust/hooks/src/glue/fluids.rs:31-45`, pump at 48-56).
- Custom logic: `r.block_entity_capability(&FLUIDS, &kind, |host, at| ...)` (`mods/buildrust/hooks/src/glue/pipes.rs:70`; before the game's own: `..._before_game`, `fluids.rs:38`, `refinery.rs:38`).
- Held bucket or cell on a click: `fluid_util::interact_with_fluid_handler(host, player, hand, level, pos, side: Option<Direction>) -> bool` (`block/fluid_util.rs:44`). Called from a `use_item_on` part: `mods/buildrust/hooks/src/glue/fluids.rs:158-168` (passes `Some(Direction::Up)`). Its doc example is at `fluid_util.rs:30-43`.
- Fuel bucket placed on a tank: `mods/buildrust/hooks/src/glue/fluids.rs:196` (`game.fill_fluid(below, None, ...)`).

## 4. Fluids drawn inside a block or on a screen

- Hook: `block_entity_submit(&self, client, event: &mut BlockEntitySubmitEvent)` (`hooks/block_entity_submit.rs:5-25`). Runs once a frame per visible block entity of your type. `event.entity.nbt` holds the data; `event.draw.quad(&sprite, corners, uv, tint)` draws a quad.
- Our use: `mods/buildrust/hooks/src/glue/fluids.rs:228-242` (tank level as a box from `block_box`, sprite and tint from `fluid_sprite`).
- Sprite lookup: `rekkit_hooks::page::fluid_sprite(&fluid) -> (String, Option<u32>)` (`crates/rekkit_hooks/src/page.rs:113`).
- Whole-box fluid draw: `BlockEntityDrawContext::fluid_box(stack, bounds: [f32;6], options) -> Result<(), FluidBoxError>` (`host/draw.rs:867`). Not used in our mods (not checked for a call site).
- Bounds: `block_entity_render_bounding_box` (`hooks/block_entity_render_bounding_box.rs:21`), view distance `block_entity_view_distance`.

## 5. Defining a fluid (creosote, steam)

- Content file: `data/<id>/horizon/fluid/<name>.json` (`horizon/docs/api/data-formats.md`, the fluid paragraph). Keys: `sprite` (atlas id), `tint` (`0xAARRGGBB`, optional), `light_level` (0-15), `bucket_item`, and `world`.
- `world` fields (`world/world_fluid.rs:6-24`): `tick_delay` (default 5, >=1), `drop_off` (1-7), `slope_find_distance` (1-4), `source_conversion`, `bucket` (default true), `bucket_item`, `flowing`. Without `world`, or with `world.bucket: false`, the bucket item must already exist. Otherwise the game generates it in the fluid's namespace.
- Examples: `mods/buildrust/content/data/buildrust/horizon/fluid/oil.json`, `fuel.json` (both `"world": {}`).
- Native declaration replaces `world`: `WorldFluid` values through code (`world/world_fluid.rs`). Exact registrar method not confirmed; `register_fluid_models` hook (`hooks/register_fluid_models.rs:17`) is for the model.
- Lookup by id: `r.fluid_key(...)` / `host.fluid_key(id)` (`host/block_states.rs:14`).
- Steam is not a fluid in the vanilla sense; Horizon also has `Chemical`/`ChemTank` (`parts/capabilities.rs:159-170`), used by our mods? Not checked.

## 6. Block change hooks (server)

- `on_place(dimension, pos, state, old, moved, handled)`, on placement (`hooks/on_place.rs:21`). Used: `mods/rustyrails/hooks/src/glue/tracks.rs:376`.
- `on_block_placed_by(stack, placer: Option<PlayerRef>, pos, state, face, click)` (`hooks/on_block_placed_by.rs:30`). Used: `tracks.rs:387` (`set_placed_by`, which is the `set_placed_by` hook).
- `break_block` (`hooks/break_block.rs:22`), `BreakBlockEvent`. Used: `mods/inrustrialcraft_2/hooks/src/lib.rs:140`, `mods/equivalent_rust_2/hooks/src/lib.rs:109`.
- `remove_block` (`hooks/remove_block.rs:19`): choose the state left when your block is removed.
- Neighbour: `neighbor_changed(dimension, pos, ...)` (`NeighborChangedEvent`, used `tracks.rs:382`); `neighbor_changed_v2` (`hooks/neighbor_changed_v2.rs:24`), which can write, asked after every `neighbor_changed`.
- After a commit: `block_changed` (`hooks/block_changed.rs:12`) and `block_changed_by` (`hooks/block_changed_by.rs:19`, with the cause).

## 7. Minecarts

- Spawn: `host.summon(dimension: &str, kind: &str, pos: [f64;3], nbt: Compound) -> Option<u32>` (`host/entities.rs:95`). Kind `minecraft:chest_minecart`, `minecraft:minecart`, etc. Use: `mods/inrustrialcraft_2/hooks/src/glue/explosives.rs:86`. Returns None on a client, a chunk not loaded, or a kind a mod refused.
- Our data on the cart: put it in the `nbt`, or attach mod data to the entity with `AttachmentType<T>` and `Holder::Entity(id)` (`horizon/docs/modding/src/concepts/attachments.md`, around lines 50-82). Attachments are the documented route; the `nbt` route is a guess for persistence.
- Item used on a rail: the item's `use_item_on` hook at the rail's position, then `summon` above it. Exact wiring not checked.
- Minecart API: `host.minecart(entity) -> Option<MinecartRef>` (`host/minecarts.rs:11`), `minecart_kind` (`:27`), `minecart_is_on_rails` (`:38`), `minecart_set_push(cart, [f64;3]) -> bool` (`:90`), `minecart_set_fuel` (`:124`), `minecart_prime_fuse` (`:130`), `minecart_set_command` (`:142`). Use: `mods/rustyrails/hooks/src/glue/carts.rs:230`, `tracks.rs:291-296`.
- Velocity: `entity.set_velocity(host, [f64;3])` (used `mods/rustyrails/hooks/src/glue/tracks.rs:~289`, `mods/equivalent_rust_2/hooks/src/glue/armour.rs:349`). Host side: `entity_set_velocity(entity, velocity) -> bool` (`host/entities.rs:1121`). Not for players.
- Inventory: register `r.entity_capability(&ENTITY_ITEMS, "mymod:cart", |host, entity, ()| ...)` (`docs/modding/src/concepts/capabilities/entity-items.md:34`). `ENTITY_ITEMS` (`entity/entity_capability.rs` ~line 72-90) answers chest/hopper minecarts with their container. `ENTITY_AUTOMATION` (~line 97-110) is what hoppers and loaders reach.
- Reading a chest cart: `game.take_from_entity(cart, gate)` (`mods/buildrust/hooks/src/glue/pipe_suck.rs:131-150`); check the kind first with `cart.kind(host)`.
- Open a menu for the cart: `player.open_mod_menu(host, menu, title, extra, None, replace)` with `pos = None` for a menu not tied to a block (the signature is at `host/players.rs:1602`; EE2 uses the call at `mods/equivalent_rust_2/hooks/src/glue/bags.rs:612`, args not checked). Its slots are the mod's `ModContainer`/menu slots; a cart-bound menu validity hook is `blockless_menu_still_valid`.
- Loader finding carts above/below/beside: `level.capability(host, &ENTITY_AUTOMATION ...)` needs an entity, not a block. Find entities in a box with the host entity queries (`host/entities.rs`, not checked). Guess.
- Drops: no minecart-drop hook was found. `entity_drop_item` (`hooks/entity_drop_item.rs:12`) is for mobs, and `living_drops` is for living entities. Unverified for minecarts.
- Entity interact: `entity_interact(host: HostSide, event: &mut EntityInteractEvent) -> Option<InteractionResult>` (`hooks/entity_interact.rs:22`). Use: `mods/inrustrialcraft_2/hooks/src/lib.rs:48`.

## 8. Armour, tools and equipment from item JSON

- Tool (works from JSON): `mods/equivalent_rust_2/content/data/equivalent_rust_2/horizon/item/dark_matter_pickaxe.json`. Fields: `template` (base item), `max_stack_size`, `rarity`, `components.minecraft:max_damage`, `minecraft:tool` (`default_mining_speed`, `damage_per_block`, `rules` with `blocks`, `speed`, `correct_for_drops`), `minecraft:attribute_modifiers`.
- Armour piece (equip part, from JSON): `dark_matter_helmet.json`: `components."minecraft:equippable"` with `slot` ("head"), `asset_id` (an `equipment` asset), `equip_sound`. The asset is `mods/equivalent_rust_2/content/assets/equivalent_rust_2/equipment/darkmatter.json` with `layers.humanoid` and `humanoid_leggings` textures.
- Armour value: no armour attribute appears in the EE2 helmet JSON (grep for `minecraft:armor` in `data/*/horizon/item` found none). EE2's armour protection is code: `mods/equivalent_rust_2/hooks/src/glue/armour.rs:1-3` (the worn pieces take a share of a hit). Whether a `minecraft:armor` attribute gives vanilla armour points: guess, not verified.
- Plain item shape: `mods/applied_energistics/content/data/applied_energistics/horizon/item/quartz_pickaxe.json` (template `minecraft:iron_pickaxe`, `max_stack_size`, `minecraft:max_damage`).

## 9. Keeping chunks loaded

- Controller: `r.register_ticket_controller(name, validates) -> TicketController` at startup (`parts/tickets.rs:17`). Name `quarry` or `mymod:quarry`; the namespace must be the mod's own. Store the handle once (`OnceLock`, as `mods/buildrust/hooks/src/glue/quarry.rs:24-27`).
- Force: `chunk.set_mod_forced(host, controller, owner, forced, natural_spawning)`. Use: `mods/buildrust/hooks/src/glue/quarry.rs:76-84` (`TicketOwner::Block(pos)`, one call per chunk in the area). Host side `chunk_set_mod_forced` (`host/levels.rs:1325`). Doc: `hooks/notes.rs:719`.
- Saved tickets of a controller no loaded mod registers are dropped on load (`parts/tickets.rs:17` doc). `validates` runs `validate_tickets`.
- `ChunkLoader { block, monsters }` (`world/ticket_controller.rs:39`) with `ChunkLoader::at(block)`. It is declared as a type; no registration call using it was found in the vocab crate. Guess: it is a value for the loader feature; use `set_mod_forced` as the working route.

## 10. Humidity, rain, sky

- Biome climate: `level_biome_properties(level, biome_id) -> Option<BiomeProperties>` (`host/levels.rs:256`; `downfall` is a field, `world/biome.rs:66`). Biome at a position: `level_biome_at(level, pos) -> Option<String>` (`host/levels.rs:179`).
- Precipitation at a position: `level_precipitation_at(level, pos) -> Option<BiomePrecipitation>` (`host/levels.rs:272`): None, Rain (height-adjusted temperature >= 0.15), or Snow.
- Rain: `level_is_raining(level) -> Option<bool>` (`host/levels.rs:877`), `level_is_raining_at(level, pos) -> Option<bool>` (`:884`), `level_weather(level) -> Option<(f32,f32)>` (`:871`), `level_is_thundering` (`:896`). Read-only `LevelHost::is_raining_at(pos)` (`world/level_host.rs:152`).
- Sky: `LevelHost::can_see_sky(pos) -> Option<bool>` (`world/level_host.rs:211`); the trait method at `block/block_tint.rs:126`. Does not load chunks. A server-side `level_can_see_sky` was not found.

## Not verified

- Exact registrar call for a native fluid (item 5), the loader's entity query (7), minecart drops (7), item-on-rail placement (7), `fluid_box` call sites (4).
