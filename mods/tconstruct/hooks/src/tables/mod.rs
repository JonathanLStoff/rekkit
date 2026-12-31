pub mod crafting_station;
pub mod furnace_slab;
pub mod name_field;
pub mod part_builder;
pub mod pattern_chest;
pub mod stencil_table;
pub mod tool_panel;
pub mod tool_station;

use ex::crafting::{self, BLANK_PATTERN};
use ex::modifiers;
use ex::parts::PARTS;
use ex::tools::TOOLS;
use mod_api::*;
use rekkit_hooks::{Entity, Game, machine};
use std::sync::OnceLock;

const NS: &str = "tconstruct:";
pub const NAME_KEY: &str = "tool_name";
const AMMO: [&str; 5] = [
    "tconstruct:arrow",
    "tconstruct:bolt",
    "tconstruct:javelin",
    "tconstruct:throwing_knife",
    "tconstruct:shuriken",
];
const PATTERNS: [&str; 33] = [
    "tconstruct:ingot_pattern",
    "tconstruct:rod_pattern",
    "tconstruct:pickaxe_head_pattern",
    "tconstruct:shovel_head_pattern",
    "tconstruct:axe_head_pattern",
    "tconstruct:sword_blade_pattern",
    "tconstruct:large_guard_pattern",
    "tconstruct:medium_guard_pattern",
    "tconstruct:crossbar_pattern",
    "tconstruct:binding_pattern",
    "tconstruct:frying_pan_head_pattern",
    "tconstruct:battlesign_head_pattern",
    "tconstruct:knife_blade_pattern",
    "tconstruct:chisel_head_pattern",
    "tconstruct:large_rod_pattern",
    "tconstruct:tough_binding_pattern",
    "tconstruct:large_plate_pattern",
    "tconstruct:broad_axe_head_pattern",
    "tconstruct:scythe_blade_pattern",
    "tconstruct:excavator_head_pattern",
    "tconstruct:large_blade_pattern",
    "tconstruct:hammer_head_pattern",
    "tconstruct:full_guard_pattern",
    "tconstruct:bowstring_pattern",
    "tconstruct:fletching_pattern",
    "tconstruct:arrowhead_pattern",
    "tconstruct:bow_limb_pattern",
    "tconstruct:arrow_shaft_pattern",
    "tconstruct:bolt_head_pattern",
    "tconstruct:crossbow_limb_pattern",
    "tconstruct:crossbow_body_pattern",
    "tconstruct:shuriken_blade_pattern",
    "tconstruct:javelin_head_pattern",
];
const REACH: f64 = 8.0;
const QUICK_ROUNDS: usize = 64;

static KEYS: OnceLock<Vec<(ItemKey, String)>> = OnceLock::new();

pub struct Plan {
    pub result: ItemStack,
    pub inputs: Vec<(usize, Option<ItemStack>)>,
}

pub struct Named {
    pub id: String,
    pub tags: Vec<String>,
}

pub struct Ctx<'a> {
    pub nbt: &'a Compound,
    pub named: &'a [Option<Named>],
}

#[derive(Clone, Copy)]
pub struct Table {
    pub block: &'static str,
    pub slots: usize,
    pub results: &'static [usize],
    pub inputs: &'static [usize],
    pub size: [f32; 2],
    pub inventory: [f32; 2],
    pub layout: fn() -> Vec<Option<[f32; 2]>>,
    pub accepts: fn(usize, &str, &[String]) -> bool,
    pub plan: fn(&[Option<ItemStack>], usize, &Ctx<'_>) -> Option<Plan>,
}

pub fn all() -> [Table; 5] {
    [
        stencil_table::TABLE,
        part_builder::TABLE,
        tool_station::STATION,
        tool_station::FORGE,
        pattern_chest::TABLE,
    ]
}

pub fn register(r: &mut dyn Registrar) {
    let mut ids = vec![BLANK_PATTERN.to_owned(), part_builder::SHARD.to_owned()];
    for part in PARTS {
        ids.push(format!("{NS}{}", part.id));
    }
    ids.extend(PATTERNS.iter().map(|id| id.to_string()));
    for tool in TOOLS {
        ids.push(format!("{NS}{}", tool.id));
    }
    ids.extend(modifiers::ids().map(str::to_owned));
    ids.extend(AMMO.map(str::to_owned));
    let _ = KEYS.set(ids.into_iter().map(|id| (r.item_key(&id), id)).collect());
    for table in all() {
        install(r, table);
    }
    name_field::register(r);
    crafting_station::register(r);
    furnace_slab::register(r);
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    name_field::press(host, at, button) || stencil_table::press(host, at, button)
}

pub fn flush(host: &mut dyn ClientHost) {
    name_field::flush(host);
    stencil_table::flush(host);
}

fn install(r: &mut dyn Registrar, table: Table) {
    let entity = r
        .block_entity_type(table.block)
        .blocks(&[table.block])
        .build();
    let _ = r.block_entity_part(&entity, Machine(table));
    let block = r.block_key(table.block);
    r.block_container(
        &block,
        ModContainer {
            slots: table.slots,
            menu: Some(table.block.into()),
            inputs: table.inputs.to_vec(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| table.inputs.to_vec()),
        },
    );
    r.menu_part(table.block, Rules(table));
}

pub fn id_of(item: ItemKey) -> Option<&'static str> {
    KEYS.get()?
        .iter()
        .find(|(key, _)| *key == item)
        .map(|(_, id)| id.as_str())
}

pub fn key_of(id: &str) -> Option<ItemKey> {
    KEYS.get()?
        .iter()
        .find(|(_, known)| known == id)
        .map(|(key, _)| *key)
}

pub fn stack_of(id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(key_of(id)?, count)
}

fn tags_of(host: &dyn Host, item: ItemKey) -> Vec<String> {
    let tags = host.tags();
    tags.item_tags(item)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|tag| tags.name(tag))
        .map(|name| name.to_string())
        .collect()
}

pub fn describe(host: &mut dyn ServerHost, items: &[Option<ItemStack>]) -> Vec<Option<Named>> {
    let ids: Vec<Option<String>> = match Game::new(&mut *host) {
        Some(game) => items
            .iter()
            .map(|slot| slot.as_ref().map(|stack| game.item_id(stack.item())))
            .collect(),
        None => vec![None; items.len()],
    };
    items
        .iter()
        .zip(ids)
        .map(|(slot, id)| {
            let stack = slot.as_ref()?;
            Some(Named {
                id: id?,
                tags: tags_of(&*host, stack.item()),
            })
        })
        .collect()
}

fn admits(table: &Table, slot: usize, item: ItemKey, host: &dyn Host) -> bool {
    let id = id_of(item).unwrap_or("");
    (table.accepts)(slot, id, &tags_of(host, item))
}

fn preview(table: &Table, items: &mut [Option<ItemStack>], ctx: &Ctx<'_>) {
    for &slot in table.results {
        let next = (table.plan)(items, slot, ctx).map(|plan| plan.result);
        if let Some(item) = items.get_mut(slot) {
            *item = next;
        }
    }
}

struct Machine(Table);

#[mod_api::horizon_part]
impl BlockPart for Machine {}

#[mod_api::horizon_part]
impl BlockEntityPart for Machine {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let named = describe(host, &entity.items);
        let nbt = entity.nbt.clone();
        let ctx = Ctx {
            nbt: &nbt,
            named: &named,
        };
        preview(&self.0, &mut entity.items, &ctx);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        let slot = event.slot;
        if event.slot >= event.container_slots || !self.0.results.contains(&slot) {
            return Flow::Continue;
        }
        let Some(uuid) = host.players().acting_player().map(|p| p.uuid()) else {
            return Flow::Continue;
        };
        let level = host
            .player(uuid)
            .and_then(|player| player.entity().level(&*host));
        let Some(level) = level else {
            return Flow::Continue;
        };
        let nbt = event.entity.nbt.clone();
        let mut items = event.entity.items.clone();
        for _ in 0..QUICK_ROUNDS {
            let named = describe(host, &items);
            let ctx = Ctx {
                nbt: &nbt,
                named: &named,
            };
            let Some(plan) = (self.0.plan)(&items, slot, &ctx) else {
                break;
            };
            let stackable = host.max_stack_size(plan.result.item()).unwrap_or(1) > 1;
            let given = {
                let mut game = Game::at(&mut *host, level).with_player(uuid, None);
                let stack = game.stack(&plan.result);
                game.give_whole(&stack)
            };
            if !given {
                break;
            }
            for (at, stack) in plan.inputs {
                if let Some(item) = items.get_mut(at) {
                    *item = stack;
                }
            }
            let named = describe(host, &items);
            let ctx = Ctx {
                nbt: &nbt,
                named: &named,
            };
            preview(&self.0, &mut items, &ctx);
            if !stackable {
                break;
            }
        }
        *event.stack = items.get(slot).cloned().flatten();
        let mut game = Game::at(&mut *host, level).with_player(uuid, None);
        for (at, item) in items.iter().enumerate() {
            game.set_item_slot(event.pos, at as u32, item.clone());
        }
        event.entity.items = items;
        Flow::Cancel
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if self.0.block == stencil_table::BLOCK {
            stencil_table::choose(&mut event.entity.nbt, event.context.id);
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let id = id_of(event.stack.item()).unwrap_or("");
        Some((self.0.accepts)(event.slot as usize, id, &[]))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: self.0.size[0],
            height: self.0.size[1],
            slots: (self.0.layout)(),
            inventory_x: self.0.inventory[0],
            inventory_y: self.0.inventory[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        name_field::draw(host, event);
        stencil_table::draw(host, event);
        tool_panel::draw(host, event);
    }
}

struct Rules(Table);

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot >= self.0.slots {
            return;
        }
        event.may_place &= admits(&self.0, event.slot, event.stack.item(), host);
    }
}

pub fn taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    crafting_station::taken(host, event);
    let Some(table) = all().into_iter().find(|table| table.block == event.menu) else {
        return;
    };
    let Some(pos) = event.pos else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    if !table.results.contains(&slot) {
        return;
    }
    let level = host
        .player(event.player)
        .and_then(|player| player.entity().level(&*host));
    let Some(level) = level else {
        return;
    };
    let mut items = Game::at(&mut *host, level).item_slots(pos);
    if items.len() < table.slots {
        return;
    }
    let nbt = Game::at(&mut *host, level)
        .native_with_mod_block_entity(pos, |entity| entity.nbt.clone())
        .unwrap_or_default();
    let named = describe(host, &items);
    let ctx = Ctx {
        nbt: &nbt,
        named: &named,
    };
    let Some(plan) = (table.plan)(&items, slot, &ctx) else {
        log::error!("{}: a result was taken that nothing makes", table.block);
        return;
    };
    for (at, stack) in plan.inputs {
        if let Some(item) = items.get_mut(at) {
            *item = stack;
        }
    }
    preview(&table, &mut items, &ctx);
    let named_now = machine::get::<String>(&nbt, NAME_KEY).is_some_and(|name| !name.is_empty());
    let mut game = Game::at(host, level).with_player(event.player, None);
    for (index, stack) in items.into_iter().enumerate() {
        game.set_item_slot(pos, index as u32, stack);
    }
    if named_now {
        game.native_with_mod_block_entity(pos, |entity| {
            machine::put(&mut entity.nbt, NAME_KEY, &String::new())
        });
    }
}

pub fn rename(host: &mut dyn ServerHost, uuid: u128, pos: [i32; 3], name: &str) -> bool {
    let clean: String = name.trim().chars().filter(|c| !c.is_control()).collect();
    if clean.is_empty() || clean.chars().count() > crafting::NAME_LIMIT {
        return false;
    }
    let Some(block) = Game::new(&mut *host).map(|game| game.native_block(pos)) else {
        return false;
    };
    if block != tool_station::STATION_BLOCK && block != tool_station::FORGE_BLOCK {
        return false;
    }
    if !near_open_menu(host, uuid, pos, &block) {
        return false;
    }
    Game::new(&mut *host)
        .and_then(|mut game| {
            game.native_with_mod_block_entity(pos, |entity| {
                machine::put(&mut entity.nbt, NAME_KEY, &clean)
            })
        })
        .is_some()
}

fn near_open_menu(host: &mut dyn ServerHost, uuid: u128, pos: [i32; 3], block: &str) -> bool {
    let Some(player) = host.player(uuid) else {
        return false;
    };
    let Some(at) = player.entity().position(&*host) else {
        return false;
    };
    let open = player
        .container_menu(&*host)
        .and_then(|menu| menu.kind(&*host))
        .flatten();
    let far: f64 = (0..3)
        .map(|i| (at[i] - f64::from(pos[i]) - 0.5).powi(2))
        .sum();
    open.as_deref() == Some(block) && far <= REACH * REACH
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    crafting_station::broken(host, pos);
    furnace_slab::broken(host, pos);
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let block = game.native_block(pos);
    let Some(table) = all().into_iter().find(|table| table.block == block) else {
        return;
    };
    for (index, slot) in game.item_slots(pos).into_iter().enumerate() {
        if table.results.contains(&index) {
            continue;
        }
        let Some(item) = slot else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(pos, index as u32, None);
        game.pop_resource(pos, stack);
    }
}
