# Items: engine calls

`XEvent` = `event: &mut XEvent<'_>`. `HostSide` = the method runs on both sides: `let HostSide::Server(host) = host else { .. }`. A part hears only its own items; a global hook (`impl Hooks`) must check `thaumrust_3:` itself. `Flow::Cancel` skips the game's own behaviour (same as `event.cancelled = true`).

## Register
```rust
pub fn register(r: &mut dyn Registrar) {   // equivalent_rust_2/hooks/src/glue/stone.rs:25
    let item = r.item_key("thaumrust_3:x");
    r.item_part(item, Stone);              // or r.item_part_tag(tag: &str, part)
}
```
`#[mod_api::horizon_part] impl ItemPart for Stone`.

## Who is the player
Use events carry `player: u128`: `host.player(uuid) -> Option<PlayerRef>`. Where the event has none (held use, `inventory_tick`, `item_interact_mob`, `on_equip`): `host.acting_player() -> Option<PlayerRef>` ("the player whose action a hook hears"; `None` outside such a hook; `inventory_tick` has it, by the hook's own documentation). Our wrapper: `Game::new(host)?.with_player(event.player, Some(event.stack))`.

## Use
| when | call | event, trap |
|---|---|---|
| on a block | `use_on(host: HostSide, UseOnEvent) -> Option<InteractionResult>` | {stack, pos, face: [i32; 3], hand, hit, player, player_entity_id} |
| before the block's own use | `on_item_use_first(host: &mut dyn ServerHost, ..) -> Option<InteractionResult>` | {stack, click: &BlockClick}, server only |
| in air | `use_item(host: HostSide, UseItemEvent) -> Option<InteractionResult>` | {stack, hand, player, player_entity_id} |
| on a living entity | `item_interact_mob(host: HostSide, ..) -> Option<InteractionResult>` | {hand, entity: i32, kind, stack} |
| left click on entity | `on_left_click_entity(host: &mut dyn ServerHost, ..) -> Flow` | {player, stack, entity: i32, kind} |
| after a hit | `hurt_enemy(host: &mut dyn ServerHost, HurtEnemyEvent)` | {stack, entity: u32, kind} |
| swing | `on_entity_swing(host: HostSide, ..) -> Flow` | |
| dispenser | `dispense_item(host: &mut dyn ServerHost, ..) -> Option<Dispensed>` | {dimension, pos, facing, stack}; `Dispensed = (Option<ItemStack>, i32)`: the stack left, the level event. Example: `dispense_alumentum` in our entities/projectiles.rs |

Traps: answer on the client too, or its off-hand use still follows. After a click on a block the client may also send the use in air: `Game::answer()` in `use_on`, then `Game::answered()` in `use_item`.

## Hold and release
- `use_duration(host: &dyn Host, UseDurationEvent)`: set `event.duration` (ticks); above 0 makes it a held item. Stack only, no user. `use_animation_v2(host: &dyn Host, ..)`: the pose.
- `on_use_tick(host: HostSide, ..)`: {stack, entity: Option<i32>, remaining}, each held tick.
- `release_using(host: HostSide, ..)`: {stack, entity, time_left, used}.
- `on_stop_using(host: HostSide, ..)`: {stack, entity, hand, time_left}: every stop, also a slot switch. Trap: `entity` is `None` for a player.
- `event.stack` is `&ItemStack` everywhere: a change must be written back to the slot (below).
- A held stream: `Stream` in glue/items/attack_wands.rs (compiled, not played). `event.duration` is a plain i32; `*event.animation = UseAnimation::Bow`. For a player `entity` is `None` in `on_use_tick` too: `host.acting_player()`. `on_stop_using` comes once for every end. `LivingRef::release_using_item(S) -> bool` from `on_use_tick` runs it at once: hold no lock. After a slot switch the item is not in the hand: keep `PlayerRef::selected_slot(h) -> Option<usize>` from the first tick.
- `hurt_enemy` is told of mobs only; for a hit player use `on_left_click_entity` (before the blow; `host.entity(event.entity.cast_unsigned())`). No call tells whether an entity can be hit: `hittable` in the same file lists the things without life.
- `event.time_left` in `on_stop_using` is 0 only when the use ran its whole time (by the hook's documentation), above 0 when let go or another slot was chosen. The first `on_use_tick` has `remaining` = the duration, the last 1.
- Dig from afar (S): `level.clip(h, eye, end, ClipBlock::Collider, ClipFluid::None)`, check `!hit.miss`; `level.destroy_block(S, pos, true, Some(&tool), false)` drops whatever the tool is, `Ok(None)`: nothing broke. Example: `Excavation` in glue/items/world_wands.rs (compiled, not played).

## Write a stack back
- `Game::slot(i) -> Option<Stack>`, `set_slot(i, Option<&Stack>)`, `set_held(&Stack)`, `consume_held() -> bool`, `damage_held(amount: i32)`, `give(&Stack)` (rekkit_hooks/src/game.rs; need `with_player`).
- Any place: `ItemPlace::PlayerSlot { player: u128, slot: i32 }` (0..36, armour 100..=103 feet to head, off hand -106), also `PlayerHand`, `BlockEntity`, `ItemEntity`: `place.stack(host) -> Option<ItemStack>`; `place.edit(host, tx: &Transaction, |stack| ..) -> bool` inside `host.transaction(|host, tx| -> Result<_, _>)`.
- `PlayerRef::set_inventory_slot(host, slot: u32, Option<ItemStack>) -> Result<(), PlayerDataRefusal>`, `give_stack(host, stack) -> Result<(), PlayerDataRefusal>`.
- Worn or held: `LivingRef::equipment(host, EquipmentSlot) -> Option<ItemStack>`, `set_equipment(host, slot, Option<ItemStack>) -> Result<bool, StackWriteError>`. `EquipmentSlot`: MainHand, OffHand, Feet, Legs, Chest, Head.
- Cooldown: `PlayerRef::set_item_cooldown(host, group: &str, ticks: i32) -> bool`, `has_item_cooldown(host, group) -> Option<bool>`.

## Carried and worn
- `inventory_tick(host: &mut dyn ServerHost, ..)`: {stack, slot: i32, selected}, slots as in `ItemPlace`. Age of the carrier (`ticksExisted`): `player.entity().tick_count(h) -> Option<i32>`; place: `.position(h) -> Option<[f64; 3]>`.
- A stack that changes in the hand lowers and raises it: part method `should_cause_reequip_animation(host: &dyn ClientHost, ..)` {stack, old: Option, slot_changed, reequip}: set `reequip = false`.
- Id of a stack: `stack.item().id(h) -> String`. Creative: `player.is_creative(h) -> Option<bool>`.
- Vis: `glue::items::casting_wand`: `spend(S, player: PlayerRef, &ItemPlace, amount) -> bool` (discount, creative, sound, message), `has_charge(h, player, &ItemStack, amount)`, `cost(h, player, amount)`, `vis(&ItemStack)`, `set_vis(S, &ItemPlace, i32)`. Give the full price: they take the discount off.
- Worn effects: global `player_tick_post(host: HostSide, ..)` {player: PlayerRef} + `equipment`. Example: equivalent_rust_2/hooks/src/glue/armour.rs:120.
- Change of gear: `on_equip(host: &mut dyn ServerHost, ..)` {slot: &str, new}, every player. Trap: `living_equipment_change` is not told for the single-player/LAN host and needs `living_equipment_listened`.
- Fall: `living_fall(context: &dyn LoopContext, LivingFallEvent) -> Flow` {entity: u32, kind, distance, multiplier}: change them or cancel; no ServerHost. Jump: `living_jump_velocity`, speeds: `living_speed`, `living_flying_speed` (all `&dyn LoopContext`).
- Attributes: `LivingRef::add_attribute_modifier(host, attribute: &str, AttributeModifier, ModifierLifetime) -> bool`, `replace_attribute_modifier` (same), `remove_attribute_modifier(host, attribute: &str, id: &Identifier) -> bool`. Modifier {id, amount: f64, operation: AddValue, AddMultipliedBase, AddMultipliedTotal}; lifetime Transient, Permanent.
- `PlayerRef::set_velocity(host, [f64; 3]) -> bool`.
- Build with `AttributeModifier::new(Identifier, f64, AttributeOperation)`; `add_..` is false when that id is on already. An attribute of our own: `r.declare_attribute(path, default, min, max, sync, Sentiment, AttributeTooltip)`, then `r.modify_entity_attributes("minecraft:player", vec![(id, None)])`. `living_flying_speed` {kind, living: &dyn LivingEntityView, speed}: the view reads attributes and effects, not equipment, so carry gear effects in an attribute. Flying: `player.abilities(h)?.flying`. `entity.fall_distance(h)`, `set_fall_distance(S, f64)`. A client cannot set its player's velocity. Example: glue/items/worn.rs (compiled, not played).

## Item on the ground
`on_entity_item_update(host: &mut dyn ServerHost, ..) -> Flow` {stack, item: ItemEntityRef}; `item_toss(host: &mut dyn ServerHost, ..) -> Flow` {player, item}.
- (S) `host.item_entity(EntityRef) -> Option<ItemEntityRef>`: `.stack(h)`, `.pickup_delay(h) -> Option<i32>`, `.set_stack(S, stack)`; `entity.discard(S) -> bool`. New: `level.spawn_item_with_motion(S, x, y, z, stack, motion: [f64; 3], delay: u32) -> Result<Option<EntityRef>, StackWriteError>`; y is the item's bottom (the original's is its middle, 0.125 higher).
- An item in a block: part method `entity_inside(&self, level: &mut dyn LevelRandomHost, event)` {dimension: &str, entity: i32, kind: &str, state, pos: BlockPos}, both sides, no world writes: queue and act in the level tick. A block may have two parts. Example: glue/blocks/magic_mirror_transport.rs (compiled, not played).

## Wear, tooltip
- `LivingRef::hurt_and_break(host, slot: EquipmentSlot, amount: i32) -> Option<ItemStack>`; `ItemStack::hurt_and_break(&self, host, level: LevelRef, amount: i32, player: Option<PlayerRef>) -> Result<Option<ItemStack>, StackWriteError>`; repair: `stack.set_damage(u32)`, write back.
- Charged wands: `glue::items::attack_wands` (compiled, not played): `wear(S, player, EquipmentSlot, amount)` (held) and `wear_slot(S, player, slot: u32, amount) -> bool` (any main slot, false once gone), both with Frugal; `enchants(&ItemStack) -> Enchants { potency, treasure, .. }`; `pulls().add(uuid, wand, n)` / `.end(uuid, wand)` counts a pull (server; never hold the guard over a host call), then `ChargedWand::pull_wear(count, damage)`, `pull_ends`. Charging and no re-equip bob are done for all five.
- `ItemStack::hurt_and_break` seems to make no break sound or effects, unlike `LivingRef`'s (from its documentation, UNCONFIRMED); `wear_slot` plays the sound itself.
- `damage_item(host: &mut dyn ServerHost, ..) -> Flow` {stack, entity, amount, break_now}.
- `tooltip(host: &dyn ClientHost, ..)`: push `(Text, u32 colour)` to `event.lines`. `item_name(host: &dyn Host, ..)`, `item_bar(host: &dyn ClientHost, ..)`.

## custom_data (`rekkit_hooks::bridge`)
`custom_data(&ItemStack) -> HashMap<String, String>`, `set_custom_data(&mut ItemStack, &HashMap<String, String>, name: Option<&str>)`, `remove_custom_data(&mut ItemStack, entry: &str)`; then write the stack back.

Trap: `set_custom_data` writes a new entry as text, never as a number. Golem placers need `core` as an int: `glue::items::use_items::placer_data(core, &accessories) -> Option<Compound>`.

## Learned by tickets (compiled, not played)
- `on_item_use_first`: `click.dimension.key().id()` for `host.level(..)`, `click.hit.face`, `click.hand`; `None` and `Pass` let the block's own use follow, any other answer ends the click (`Fail`: without a swing). It also runs when sneaking. `SuccessServer` swings the hand.
- Has a block an inventory: `level.capability(S, &ITEMS, pos, Option<Direction>).is_some()`. A player's name: `player.entity().name(host) -> Option<String>`. Block tag: `host.block_in_tag(BlockKey, "minecraft:..") -> Option<bool>`.
- Item model by a stack's data: global hooks `register_select_item_model_property(_: &RegistrationContext, event)` (`event.properties.push(id)`) and `item_model_select_property(_: &dyn ClientHost, event)` {property, stack, value: &mut Option<String>}; in the JSON `"property": "thaumrust_3:x"`, each `when` a string. (`minecraft:component` matches only the whole component exactly.)
- A key from an id (h): `host.item_key(&Identifier) -> Option<ItemKey>` (`Identifier::parse("thaumrust_3:x").ok()?`, not a `&str`), then `ItemStack::new(key, 1) -> Option<ItemStack>`. `host.block_state_id("id[part=1,front=west]") -> Option<BlockState>`. `BlockKey::id(h)` is a `String`.
- An item that puts down a block with contents, by hand in `use_on`: `host.block_states().replaceable(state) -> Option<bool>` for the clicked place, else pos + face; then (S) `player.may_interact(h, pos)`, `player.may_build(h)` (both `Option<bool>`), `level.is_unobstructed(h, pos, state) -> Result<bool, _>`, `level.set_block`, the block entity, `host.block_states().sound(state)`. Example: glue/items/essentia_jar.rs (compiled, not played).
- An item named by an `entity_type` JSON's `item` (a thrown type) is thrown by the engine on right click unless a part's `use_item` answers `Some` other than `Pass`: `Consume` = used, no swing; `Fail` = nothing, then the off hand is tried. A dispenser does not throw it by itself. Example: `Alumentum`, `ShardPicture` in glue/items/use_items.rs. A player's level: `player.entity().level(host) -> Option<LevelRef>`.
- Give, or drop at a block when full: `Game::give_whole` counts room on stacks of the same id even when their `custom_data` differs; compare components yourself. `LevelRef::pop_resource(S, pos, stack)` answers a `Result`. Use one from the clicked hand: `use_items::use_one(S, player, click.hand)`, creative too. Name with an argument: `Text::translate(key, vec![Text])` in `item_name`. Example: glue/items/essentia.rs (compiled, not played).
- An item that links to a block and opens a screen in the air: `HandMirror` in glue/items/use_items.rs (compiled, not played). `on_item_use_first` links; `use_on` answers `Success` on the client for that block (also sneaking), or the use in air would follow; `use_item` opens. `set_glint_override(&mut self, h, Option<bool>)`: `None` takes it off again, `remove_custom_data` does not.

- Notes and discoveries: `glue::items::research_items` (compiled, not played): `read(&ResearchList, &ItemStack) -> Option<Note>` (None: blank), `written(h, &ResearchList, &Note, old: Option<&ItemStack>) -> Option<ItemStack>` (a Discovery once finished; sets `tcr` and the overlay's colour), `find_or_write(S, PlayerRef, key) -> Option<(slot, Note)>` (new ones cost one ink and one paper), `put(S, PlayerRef, slot, &Note) -> bool`. One item from the hand: `use_items::use_one(S, PlayerRef, Hand)`.
- `ItemPlace::stack` needs a `&mut` host. NBT text: `JavaString::to_string()` is a `Result`. `ItemStack::shrink(self, u32) -> Option<Self>`; `set_damage` never breaks the item. `item_name(&self, _: &dyn Host, event)`: `*event.name = Some(Text)`; its own colour is meant to win over the rarity's (UNCONFIRMED).
- On a mob: `item_interact_mob` comes only when `entity_interact` answered `None`, for a living mob; `event.kind: &str`, `event.entity_ref(&*host) -> Option<EntityRef>` (S). A block's data to decide a click on both sides: `host.block_entity(level, pos)?.data(host)`; the client has what `block_entity_update_tag` gives. Example: `Service` in glue/items/casting_wand.rs (compiled, not played).

## Mining
- `player_break_speed(host: HostSide, ..) -> Flow` {player: u32, pos, state: u32, original_speed, new_speed}: set `new_speed`, both sides. `player_harvest_check(host: HostSide, ..)`: set `can_harvest`.
- Trap: `player: u32` in both is an entity id: `host.living(host.entity(id)?)?.player(h)`. The chosen hotbar slot (both sides): `player.selected_slot(h)`, an `Option`; the item of a block: `host.block_item(BlockKey) -> Option<ItemKey>` (air for none). Example: glue/items/world_wands.rs (compiled, not played).
- More blocks: `PlayerRef::destroy_block(host, pos, into_inventory: bool) -> bool` from `break_block`. Trap: guard against your own hook running again (whether it does: UNCONFIRMED).
- `break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow` {pos, state, ..} names no player or tool: `host.acting_player()`, then `equipment(MainHand)`. Cancelled, the block stays and the tool does not wear: wear it yourself. Creative too. Example: glue/items/tools.rs.
- Take another block with its drops in hand: `LevelRef::destroy_block(host, pos, true, Some(tool), true)` (loot, `block_drops`, break effect). Sneaking, both sides: `player.is_secondary_use_active(host) -> Option<bool>`.
- The struck block without its wear: let it break as usual, remember player and `level.game_time(h)` in `break_block`, and answer `Flow::Cancel` in the part's `damage_item` (`event.entity: Option<LivingRef>`, `.id()`) that same tick. Example: `Earthmover` in glue/items/tools.rs (compiled, not played).
- Lay a block by hand: `host.block_state_string(state) -> Option<String>` (`id[key=value,..]`, parse it), `host.block_item(BlockKey) -> Option<ItemKey>`, `level.update_from_neighbour_shapes_typed(S, pos, state) -> Result<BlockState, _>` joins fences (air: it cannot stay); without `_typed` it takes no state. `components().as_nbt()` keys are `JavaString`: `contains_key(&"minecraft:container".into())`.
- How fast a player digs some state: `PlayerRef::destroy_progress(host, level, pos, BlockState) -> Option<f32>` (S); on a client only the tool: `LevelRef::block_break_speed(host, pos, Option<&ItemStack>) -> Option<f32>`. Glint: `ItemStack::set_glint_override(host, Some(true))`. Example: glue/blocks/warding.rs (compiled, not played).
- What a held tool makes of a block (till, strip, flatten): `LevelRef::block_transform(h, player, Hand, &ItemStack, pos, BlockHit::new(point, face, false)) -> Option<BlockTransformPreview>` {state, sound, loot: Option<table>, durability: u32, particle}. Server only, changes nothing: `set_block`, `roll_loot(S, table, origin, tool, entity) -> Result<Option<Vec<ItemStack>>, _>`, sound and wear are yours. Bone meal: `LevelRef::bone_meal(S, pos) -> bool`. Example: `Growth` in glue/items/tools.rs (compiled, not played).
- Cracks: `LevelRef::set_break_progress(host, breaker: i32, pos, progress: i32) -> bool`: 0 to 9, -1 takes them off. Give a breaker id that is not the player's own (the player does not get their own cracks; not played). Drops: `block_drops` (blocks.md).
- A held wand's look for every player near: a second `item_part` on the item tells the clients each held tick by a typed payload; the client draws in `submit_custom_geometry`. Ours: `glue/items/wand_draw.rs` (compiled, not played).
- A blow by the engine (S): `PlayerRef::attack(host, target: EntityRef) -> Result<bool, AttackRefused>`: crits, enchantments, wear, and `on_left_click_entity` again (guard with a flag). Traps: `Busy` inside a player's own blow (single player too: its owner is a guest of the integrated server), so try again in `level_tick_post`; each blow empties the charge: `attack_strength_ticker(h) -> Option<i32>`, `set_attack_strength_ticker(S, i32) -> bool`. The game's own sweep of every sword: global hook `sweep_attack(host: HostSide, event) -> Flow`, `event.sweeping = false` and Cancel. A pet's owner (S): `LivingRef::owner(h) -> Option<u128>`. Example: `Zephyr` in glue/items/tools.rs (compiled, not played).
- A held item that moves its player: the server cannot set their speed smoothly, so do the client's half (speed, particles) in `client_tick_post`: `host.living(local_player()?.entity())?.used_item_hand(h) -> Option<Hand>`; on a client it answers for the local player only. Not `EntityRef::push` for all: it breaks paintings (UNCONFIRMED), while a player takes only `push` or `PlayerRef::set_velocity`.

## Creative tab
JSON `data/thaumrust_3/horizon/creative_tab/<name>.json`: {title, icon, items: [id or {id, components}]}. In code: `edit_creative_mode_tab_contents(host: &dyn Host, ..)` {tab, edits: &mut Vec<CreativeTabEdit>} (Append, InsertBefore, InsertAfter, Remove). `CreativeTabEdit::Remove { stack }` matches item and components: `ItemStack::of(host.item_key(&id)?)` for a plain one. Example: glue/blocks/warded_stone.rs (compiled, not played).
- A new stack: `ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, count) -> Option<ItemStack>`. One of a stack: `clone()`, then `set_count(1) -> Result<(), StackError>`.
- `right_click_block` cancelled with `Success` on the client only: the block in hand is not shown as placed there. The click is still sent to the server; single player asks only once, as the server. Example: `clicked` in glue/blocks/magic_mirror.rs.
- Aspects of any stack: `glue::derived_aspects::on_server(h, &ItemStack, Bonus) -> AspectList` and `on_client(&dyn ClientHost, ..)`, empty for none; `Bonus::With` counts gear and enchantments (crucible, research table, hover display). Example: glue/derived_aspects.rs (compiled, not played).
- Prototype values (both sides): `host.item_default_component(ItemKey, "minecraft:max_damage") -> Option<Tag>`, `host.item_default_attribute_modifiers(ItemKey, EquipmentSlot) -> Option<Vec<ItemAttributeModifier>>` {attribute, modifier}. What stays of a used item: `host.item_crafting_remainder(&ItemStack) -> Option<ItemStack>`. `stack.components()` is only the stack's own patch.
- Crafting recipes: `host.recipes_of_type("minecraft:crafting")`, `ingredients[n].order` (item ids, tags spelled out), `results[0]`; special ones have no results. Trap: `Ingredient::rule` (components) has a type mods cannot name; read `recipe.json`.
- `datapack_sync` is asked for a joining player (before `player_logged_in`: UNCONFIRMED), and at a reload for each LAN or remote player, by the source not for the single player. Send there what a reload changes (`aspect_table::sync`).
- PvP (S): `PlayerRef::can_harm(host, other: PlayerRef) -> Option<bool>` (the `pvp` rule and teams); a hit entity's player: `host.living(entity)?.player(host)`. Fire: `EntityRef::fire_ticks(h) -> Option<i32>`, `set_remaining_fire_ticks(S, i32)`. What a block would drop, without breaking it: `LevelRef::block_drops(S, pos, tool, breaker: Option<EntityRef>) -> Result<Option<Vec<ItemStack>>, _>`; a client cannot roll loot, so send it the result. Aspects on a block's face (C): `worn_draw::found(pos, face, AspectList)`. Example: `Core` in glue/items/tools.rs (compiled, not played).
- The dimension of a level as text: `level.dimension().id(h) -> Option<..>` (`DimensionKey` has no `.key()`; `click.dimension` has). A click in the air on both sides, one swing: answer `Success`. Example: `Frost` in glue/items/attack_wands.rs (compiled, not played).
