# Horizon engine gaps

Moved to the issue tracker: every engine gap is a bug labelled `horizon` (`issuectl ls "label:horizon" --all`).

    bd list --label horizon        # all of them
    bd show <id>                   # one, with its notes

Agents file them through their reports (`.agents/skills/horizon-hooks/SKILL.md`); a person triages each one
(upstream a Horizon PR, work around it, or defer). The entry that was here is `rk-yls` (vanilla loot-pool
`conditions` drop nothing).

## rustpower_2 (2026-12-23, pinned Horizon ed102e0)

- ~~No mob health or damage hook~~ (solved 2026-12-24: `native_attack_entity` marks the blow and `native_living_incoming_damage` raises it).
- **Menu for an item: closed on 26.4.1.** `player_open_mod_menu` + `player_back_mod_menu_slots` open an item's own slots; the canvas bag and seed bag use them (`mods/rustpower_2/hooks`, `Bag`). The old 26.3 bundle (`native/`) cannot do either.
- **Basalt volcanoes in world generation.** They need code-driven generation. Rubber trees and indigo are data features since 2026-12-24; no trunk placer makes the 3x3 trunk, so wild trees have 2x2.
- **No crafting grid wear.** A recipe's remainder is a fixed item, so the wool card (63 uses), handsaws, drawplate and paint cans cannot lose durability in a grid (the card and the drawplate stay in it unworn, `crafting_remainder`), and a recipe cannot take a damaged one along. Needed on both engines: a hook for the crafting remainder that sees the stack.
- **An off-hand click follows a click a mod cancels.** When the client expects nothing of a block (template `iron_block`), it sends `UseItemOn` for both hands, and `native_right_click_block` runs twice. Worked round in the mod (`tools::one_hand`); a canceled main-hand click should end the use.
- **`native_chat` is silent in single player.** From a server-side hook it writes to the server half's own chat. The mod uses `native_tell` with the acting player; the hook's doc should say so.
- **The client can hang on a screenshot.** Once, with the full harness, the render thread waited for a GPU readback while the server thread waited for the world. Cause not found.
- **`/item replace block` does not reach a mod's container** ("does not have slot container.N"); `/loot spawn ... mine` calls a mod's block lootless.
- **A mod container's side table cannot depend on its facing.** `native_block_entity_container` is asked once a block id, so the buffer offers all 20 slots on every side; the original gives four per side and all 20 at the back (`TileBufferChest.getStartInventorySide`). It should be asked per block state.
- **One cover a block.** `shapes` picks boxes by one property of the *template*, so a cover, panel or slab (`gen_covers.py`) is one block against one of six faces: no several covers, wires or tubes in one space, and no strips or corners yet.
- **No "would it fit" call in the pinned engine.** `Containers::can_place` is private to `machines`; `tubes::fits` puts one item in and restores the block entity for furnaces, brewing stands and mod containers. A composter is never a tube's destination.

- **Shift-click order of a block entity's menu (rustpower_2 project table, 26.1 and 26.4.1).** The original (`ContainerAdvBench.b`) sends a shift-clicked stack from the player's inventory to the 18 storage slots only, and one from the crafting grid to storage as well. The engine's quick move fills the container's slots in order, so the grid takes it first, and a mod cannot give an order or keep a slot out of it. Wanted: a range of slots (or a hook) for quick moves in and out of a mod container. The result slot is done: the mod takes the shift-press itself and crafts up to a stack.

## inrustrialcraft_2 (26.4.1, `mod_api::Hooks`)

- **A machine screen does not know its place.** `screen()` gets the block only, so the nuclear reactor's screen (3 to 9 columns by its chambers) always has nine; the port covers the closed columns when it draws.
- **Nothing says whether a block burns for ever or a fluid's kind by tag from `Host`.** Fire effects of the reactor's heat judge by the ending of a block's name.
- **`neighbor_changed` and `on_place` cannot reach a `ServerHost`.** What they set off (lighting TNT, reworking a cable's joins) waits in a queue for the next tick.
- Known differences, no engine gap: machines take the effect of upgrades at once; dynamite and industrial TNT fly as the game's primed TNT with the mod's look, so water does not stop their fuse; a mode key of the original is sneaking here.
- **A menu screen always shows the whole player inventory.** `Screen` cannot leave the three main rows off, so the cropnalyzer (hotbar only in the original) has a taller panel.
- **Damage and fall hooks have no `ServerHost`.** The suits' share of a hit is taken from what the last player tick saw of the worn pieces.
- **`hurt_enemy` is not told of a player as the target.** The chainsaw and the nano saber take no EU for a hit on a player.
- **No part write lowers a fall distance by a share** (`EntityWrite` only resets it), so the resin sheet slows a fall but does not soften it.
- **A block's menu has one slot layout for everybody** (`BlockEntityPart::screen` is told the block's name only, and a mod menu opened with
  `open_mod_menu` cannot show a block's slots): InrustrialCraft 2's Trade-O-Mat and Energy-O-Mat have a second screen for customers (wanted item
  and offer as display slots, "Stock", "Paid For"). Now a customer sees the owner's screen with the owner's slots locked. Wanted: the player or
  the synced `data` in `ScreenEvent`, or a `MenuSlotPlace::BlockEntity { pos, slot }`.

## equivalent_rust_2 (2026-12-25, `mod_api::Hooks`)

- **A mod cannot see what a crafter crafts from.** `PrepareBlockCraftEvent` has no grid, and `block_entity_item_slot` answers `Unavailable` for any block entity that is not a mod's (`game/modding/native_block_entity_refs.rs:427-441`). So Klein stars merged in a crafter lose their points. Wanted: the grid in the event.
- **A block's loot table does not know `entity_properties`** (`horizon-items/src/items.rs`, `condition`): the drop is silently left out. Worked around for the nova blocks: a plain table plus `can_drop_from_explosion`.
- **A hopper cannot be refused a take from a mod container.** `can_place_item` judges what goes in only, and nothing asks before a hopper or pipe takes a stack out of a block entity's slot; so a collector's fuel being upgraded or a relay's klein star can be taken by a hopper, unless `outputs` limits it. Wanted: a `can_take_item` block-entity hook (slot, key, without a `Host`), the counterpart of `can_place_item`.

## inrustrialcraft_2 foam side solidity (2026-12-25)

- **A block's sides cannot be set not sturdy on a cube.** Construction foam is a full cube (`BlockFoam#isBlockNormalCube` true) whose `a_` (`isBlockSolidOnSide`) returns false, so a torch cannot hang on it. The port's per-state `sturdy_full` comes only from the vanilla template's behaviour table (`horizon-items/src/blocks.rs:715`), and no block JSON key overrides it, so with `template: minecraft:glass` a torch hangs on the foam. Wanted: a block property (e.g. `"sturdy_faces": []`) that clears `sturdy_full` bits for listed directions.

## inrustrialcraft_2 quantum suit (2026-12-25)

- **`EntityRef::on_ground` is always false for a client's own player** (`game/modding/native_entity_motion.rs`, `entity_on_ground`): it resolves with `native_entity_target`, where `entity_velocity` uses the read target and answers the client's copy. Worked around: `host.local_is_on_ground()` in `motion.rs`.

## horizon-ctl (test tool, 2026-12-25)

- **`horizon-ctl interact-entity ID` never answers.** The right click arrives (a sheep is sheared), then the command times out after 60 s, with vanilla shears and no mod item too. `crates/horizon-ctl/src/main.rs:372` does look-at, inventory, click, `wait 2`, inventory, screen; each works when sent alone. The harness sends `look-at-entity` and `mouse right click` instead.

## applied_energistics (2026-12-26)

- Known difference, no engine gap: a storage bus facing another network's ME interface sees the interface's own slots only, not that network's storage (the original reads the whole other grid).

## rustyrails (2026-12-26)

- **No hook sets a cart's top speed on a rail** (NeoForge's `IBaseRailBlockExtension.getRailMaxSpeed`): `cart_max_speed` in `game/entities/minecarts.rs` is 0.4 a tick for all. Reinforced (0.499) and high-speed track move the cart the rest of the way after its tick, which a client sees as a correction. Wanted: `BlockPart::rail_max_speed(level, event)` beside `rail_direction`, asked on both sides.
- **The minecart family keeps its own drawing** (`register_entity_renderers` covers thrown types, mobs, item frames and general entities): RustyRails's carts show a block over the hull instead of their own model.
- **A block's own tank has one fixed size, and a mod cannot stand in front of it.** The capacity is the block's, and a capability handler registered for a block with tanks cannot reach the default one behind it (reported by the worker from the code, not tried in game). So the main block of a small boiler takes up to 144000 mB water and 1152000 mB steam from a pipe on that block itself (every other boiler block answers with the structure's real size), and a steam engine without redstone takes steam and vents it where the original refuses it. Wanted: a tank capacity per position, or the default handler handed to the mod's one.
- **A mod screen always shows the player's inventory** (reported from the code): the switch motor, animal, villager and train detector screens have none in the original. Wanted: a `Screen` without the player's slots.
- rustyrails (2026-12-26): a block's fluid tank can be limited by fluid id only, not by the block's state. `TileEngineSteam#fill` (line 134) refuses steam while the engine has no redstone; ours takes it. Needs an accept hook for tanks.
- **`host.query` lists no minecarts**: `bind_resident_entity_attachments` (`horizon-client/src/game/modding/mod_api_host.rs`) binds mobs, paintings, dragon parts and general entities, never `Target::Cart`, so an attachment on a cart can be set and read but its query stays empty. And `entity_tick_pre` is not called for a ridden cart (`game/entities/minecarts.rs`). RustyRails keeps its own list (`glue/carts.rs`, `MET`).
- **Fixed upstream, not in our game build: a backed mod menu whose slot count is not a multiple of nine loses hotbar slots.** `native_menu_rules` (`game/modding/native_menu_refs.rs`) of nightly-2026-12-25-0342a42 takes a mod menu for `Kind::Chest(size / 9)`: the undercutter's 8 slots are 0 rows, 36 slots in all, so window slots 36-43 (hotbar 2-9) answer no click. Tried in game 2026-12-26: hotbar 1 and the main rows work, hotbar 2-9 do not. By the same code the relayer (3 slots) loses hotbar 7-9 and the steam locomotive (6) hotbar 4-9 (not tried). Fixed by 0f515bb333 (#28460, 2026-12-25 21:42 UTC): build on a nightly newer than 0342a42, then rerun "undercutter_cart: replaces". No change in the mod.

## thermal_rustpansion (2026-12-28)

- **A mod cannot ignite a creeper**: an entity's data can be read (`nbt()`) but not written, and `creeper_ignite` is a hook, not a call (reported from the code). The original's igniter sets off creepers beside its target. Wanted: `EntityRef::ignite` or a data merge.
- **No key for an item's modes**: CoFH's multi-mode key steps a tool's mode. Ours is a sneak + right-click in the air (capacitors, transfuser), so no engine change is needed unless the original's key is wanted.

## blood_magic (2026-12-28)

- **A fluid tank's amount**: `View::tank` needs a tank's amount and fluid. The public fluid tank handle reads through `resource(&self, host: &mut dyn ServerHost, index)` (block/fluid_capability.rs), and `View::tank` has only `&self`, so it cannot call them. The read-only `fluid_tank_count`, `fluid_tank` and `fluid_tank_capacity` (host/fluids_energy.rs) exist but are reached only through the crate-internal `backend_of`. Until a read-only public tank read exists, tanks read as absent.
- **A protection check for block changes**: `View::may_change` checks a player's `may_build` and `may_interact`; a mob's change is held only to the block's hardness. The engine has no spawn-protection or claim query: a search of `horizon-mod-vocab/src/host/` for protect, spawn, claim and game-rule names found only game rules (`level_game_rule`) and spawn limits, not spawn protection. Until the engine exposes one, a block next to spawn counts as changeable for a player.

## icbm: tags on declared entities (2026-12-28)

- **A mod-declared general entity keeps no tags** (seen in game): `EntityRef::add_tag` and `/tag add` do nothing on it (`raw_mut` in `commands/data.rs` has no `Target::General` arm), so `tag=` never matches it, and `/data get entity` does not find it. Until then icbm knows its missile body by its type. Wanted: tags on general entities, and `add_tag` returning false when it stores nothing.

## blood_magic: lava crystal as furnace fuel (2026-12-28)

- **A furnace burn time from a hook**: the lava crystal burns 200 ticks only while its owner holds 25 LP (`LavaCrystal.hasEnoughEssence`); otherwise it burns 0 and gives the holder Nausea. Horizon has no fuel hook: `ItemsHost.item_burn_time` only reads the static `cooking_fuel` component. Until an item can answer burn time per stack, the crystal burns 200 always, or not at all where its data sets no cooking fuel. Wanted: a per-stack burn-time hook (`furnace_fuel_burn_time`) that returns 0 for an underfunded crystal.

## thermal_rustpansion: charge plate and a dropped item's age (2026-12-29)

- **A dropped item's age can be read but not set**: the charge plate (`BlockPlate`, charge type) resets the age of an RF item lying on it so it does not despawn while it charges. `item_entity_age` has a getter only. Until an item entity's age can be written from a hook, an item left on a charge plate despawns after the usual five minutes. Wanted: a setter beside the getter.

- **No "solid material" for a block** (thermal_rustpansion translocate plate): 1.7.10 asks `Material.isSolid()`; the port asks for a collision shape, so a sign or a pressure plate (solid in 1.7.10, no collision) lets the entity through. Wanted: a block's solid flag readable from a hook.
- **`living_incoming_damage` not seen for a fall death** (one headless debug run, a pig, no line from the hook; not looked into further, no port depends on it). To confirm before anyone relies on it for fall damage.

## forestry: bee effects and hives (2026-12-29)

- **Place a feature from a server host**: mycophilic bees grow a huge mushroom. Wanted: `LevelRef::place_feature(self, host: &mut dyn ServerHost, feature: &str, pos: [i32; 3]) -> bool`. Until then the mushroom stays small.
- **An avoid-player goal on a vanilla mob**: repulsion bees keep mobs away. Wanted: `EntityRef::add_avoid_player_goal(self, host, priority: i32, distance: f32, far: f64, near: f64) -> bool`. Until then the effect does nothing.
- **Schedule a block tick from a server host**: fertile bees speed plants up. `schedule_block_tick` is only on `LevelTicksHost`. Until then the plant is random-ticked at once.
- **A biome's climate**: temperature and rainfall of a biome (bee and tree tolerance, also asked inside a feature for hive world-gen). Until then forestry keeps a table of the vanilla biomes; a mod's biome counts as normal/normal.
- **A server host in `affect_neighbors_after_removal`**: forestry needs to act on the world when one of its blocks goes (a farm block leaving its multiblock, a gearbox keeping its energy). The hook gives no `ServerHost`. Until then the multiblock notices on its next tick.
- **Every recipe matching a crafting grid**: forestry's worktable lets the player cycle between the outputs when several recipes match its grid. The recipe lookup returns only the first match. Until then the worktable shows one output and has no cycle buttons.
- **A commit callback for storage a mod keeps itself**: forestry's trade station keeps its stock outside a block inventory, so a pipe or hopper moving items in or out has no moment to write it back. Until then the trade station uses a workaround.
- **A block tint that reads block entity data**: forestry's candle keeps its dye colour in its block entity. A block tint source sees only block state. Until then the colour is a state with 8 steps per channel.
- **Data on a `ScreenEvent`**: forestry's naturalist chests flip pages on the server. The event carries no value. Until then the page is kept client-side and carries over between chests.
- **A player riding a mod's own entity**: balkons_weaponmod's cannon is ridden to aim and fire. A player cannot mount an entity a mod defines. Until then its tickets use a hidden seat.
- **Damage reaching a mod's own entity**: balkons_weaponmod's cannon and training dummy take hits (the dummy swings, the cannon breaks). A mod's entity is not told of damage dealt to it. Until then the attack hook on the attacker's side stands in.
- **Vanilla projectiles and lightning pass a mod's general entity by**: `projectile_targets` lists no general entity, so arrows, tridents and thrown items fly through balkons_weaponmod's cannon and dummy and `projectile_impact` never names one; the bolt's walk skips them too, so `entity_struck_by_lightning` is not asked. Until then `lightning_strike` stands in for the bolt; projectiles have no stand-in.
- **`/summon` data of a mod's general entity is dropped**: keys of the mod's own (balkons_weaponmod's `{Powered:1b}` cannon) are neither kept nor told to the mod. Wanted: the compound given to the type's part when the entity joins.
- **`hurt_enemy` when the target is a player**: balkons_weaponmod's weapon knockback and the fire rod's fire must also work on players. The hook is not called for a player target. `living_damage_post` may serve; untried.
- **`container_click` for the world owner's own clicks**: advanced_machines' Rotary Macerator must see a plain click on its supplement slot (slot 8) to reset the count. `container_click` is asked for hub guests only (lan_actions/hub_click.rs), and `menu_slot_take` for the owner only on declared result slots. Until then the hooks compare slot 8 between two ticks and act one tick late.
- **A block face that is not sturdy**: ccsensors' sensor and controller are full cubes in shape, but the original lets nothing hang on them. A block definition has no field for which faces support torches, levers or rails. Until then torches can probably be placed on the controller; untried.
- **A villager trade that gives an item with components**: forestry's apiarist and arborist sell bees and saplings that carry their genome. Trade data cannot name components on the item sold. Until then the trades are added in Rust instead of data.
- **Reading containers and entities in a level that is not the one ticking**: ccsensors' controller reads sensors on its channel in other dimensions. A hook can only read block containers and entities of the level being ticked. Until then a sensor in another dimension than its controller finds no vanilla containers and no entities, and its WorldProbe leaves out `AnimalCount` and `MobCount`.
- **A stack limit per slot on a mod's container**: ccsensors' sensor slots hold one card each. `ModContainer` has no per-slot limit, so a pipe or `/item` can put a stack in. Until then the hooks throw the excess out beside the block on the next tick.
- **The biome's name for a feature placed in a live world**: forestry's hives grow by the biome's temperature and humidity. `FeatureContext::noise_biome_is` answers `None` outside world generation (`/place feature`), and `biome()` gives a `BiomeKey` that a feature cannot turn into an id without a `Host`. Until then hives placed by command take every biome as mild; the ones the world makes read the right biome. Forestry's scenario "each hive grows only on its own ground and biome (1)" stays red for it.
- **A mod's own screen that pauses single player**: ccsensors' SensorNet screen pauses the game in the original. `mod_screen_open` has no way to ask for a pause. Until then the world keeps running behind the screen.
- **A mod block's `Items` list out of slot order loads as nothing**: `/setblock` of an advanced_machines machine with `Items` whose `Slot` numbers do not rise (0, 1, 4, 2, 3, 8) reports success and leaves every slot empty; the same stacks in rising order load. The original game takes them in any order. Seen in play on nightly-2026-12-29-fbf1ec3, the place in the engine not found. Until then the scenarios list their slots in rising order.
- **Read a single entity's attachment on the client**: a render state modifier that wants one entity's synced attachment has to search the whole list of attachments for it, each entity each frame. Until then balkons_weaponmod's projectiles (at most 256 in flight) search the list.
- **A projectile's owner**: the blood_magic whirlwind sigil sends shots back at their shooter and spares the holder's own. Wanted: `EntityRef::projectile_owner(self, host: &dyn ServerHost) -> Option<EntityRef>`. Until then a turned projectile flies straight away from the holder and the holder's own shots are turned too.
- **A shadow under an entity a mod draws**: balkons_weaponmod's projectiles have a shadow of radius 0.2 in the original. `EntityRenderer` has no shadow radius (only display entities have one). Until then they are drawn without a shadow.
