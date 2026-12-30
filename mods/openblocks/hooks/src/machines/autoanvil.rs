//! The auto anvil in the world: it drinks XP liquid and works a tool with a modifier as an anvil
//! does.

use mod_api::*;
use ox::base::config::settings;
use ox::machines::anvil::{Bond, Enchanting, Levels, Piece, Wear, anvil_result};
use ox::machines::autoanvil::{
    AUTO_MODIFIER, AUTO_OUTPUT, AUTO_TOOL, AUTO_XP, DRINKS, MODIFIER, OUTPUT, REST, SLOTS, TOOL,
    capacity, count, left,
};
use ox::machines::autoanvil_gui::{SETS, TABS};
use ox::machines::autoanvil_render::axis;
use ox::machines::sides::{SideConfig, flag};
use ox::xp::liquid_xp::level_to_liquid;
use ox::xp::tank_fluid::FluidTank;
use rekkit_hooks::game::Game;

use super::sides::{
    Sided, Way, change, drink, flags, put_out_of, send_tank, set, stack_limit, take_one, tank,
    write_flags, write_set, write_tank,
};
use crate::paint::paint_brush::number;
use crate::world::acts::no_screen_when_sneaking;

pub const ANVIL: &str = "openblocks:autoanvil";
pub const AXIS: &str = "axis";
const BOOK: &str = "minecraft:enchanted_book";
const COUNTER: &str = "cooldown";
const TOOL_SIDES: &str = SETS[0];
const MODIFIER_SIDES: &str = SETS[1];
const XP_SIDES: &str = SETS[2];
const OUTPUT_SIDES: &str = SETS[3];
/// Who works the anvil for the other mods that ask.
const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_616e_7669_6c21;

const ENCHANTMENTS: &str = "minecraft:enchantments";
const STORED: &str = "minecraft:stored_enchantments";
const PRIOR: &str = "minecraft:repair_cost";

static OTHERS: Sided = Sided {
    slots: &[
        (TOOL, TOOL_SIDES, Way::In),
        (MODIFIER, MODIFIER_SIDES, Way::In),
        (OUTPUT, OUTPUT_SIDES, Way::Out),
    ],
    tank: (XP_SIDES, Way::In),
    size: capacity,
};

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("autoanvil")
        .blocks(&["autoanvil"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Anvil) {
        log::error!("{ANVIL}: {error:?}");
        return;
    }
    OTHERS.register_fitting(r, &entity, goes_into);
    let block = r.block_key(ANVIL);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(ANVIL.into()),
            inputs: vec![TOOL, MODIFIER],
            outputs: vec![OUTPUT],
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(ANVIL, Rules);
    super::autoanvil_screen::register(r, ctx);
}

/// What an anvil has besides its slots and its counter.
#[derive(Clone, PartialEq)]
pub struct State {
    pub tank: FluidTank,
    /// As in `SETS`.
    pub sets: [SideConfig; 4],
    pub flags: u8,
}

pub fn read(data: &Compound) -> State {
    State {
        tank: tank(data, capacity(ratio())),
        sets: SETS.map(|name| set(data, name)),
        flags: flags(data),
    }
}

fn write(data: &mut Compound, state: &State) {
    write_tank(data, &state.tank);
    for (name, set) in SETS.into_iter().zip(&state.sets) {
        write_set(data, name, set);
    }
    write_flags(data, state.flags);
}

fn ratio() -> i32 {
    settings().features.xp_to_liquid_ratio
}

/// Whether the slot may hold it (`isItemValidForSlot`).
fn goes_into(host: &dyn Host, slot: usize, stack: &ItemStack) -> bool {
    match slot {
        TOOL => wear(host, stack).is_some() || is(host, stack, BOOK),
        MODIFIER => true,
        _ => false,
    }
}

struct Rules;

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= goes_into(host, event.slot, event.stack);
        }
    }
}

struct Anvil;

#[mod_api::horizon_part]
impl BlockPart for Anvil {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let axis = axis(event.context.yaw);
        Some(event.state.with(&level.block_states(), AXIS, axis).ok())
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Anvil {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &read(&Compound::default()));
        data.insert(COUNTER.into(), Tag::Int(REST));
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let state = read(&event.entity.nbt);
        let mut sent = Compound::default();
        write(&mut sent, &state);
        send_tank(&mut sent, &state.tank);
        Some(sent)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let before = read(&event.entity.nbt);
        let mut state = before.clone();
        let old_counter = number(&event.entity.nbt, COUNTER).unwrap_or(REST);
        let mut counter = old_counter;
        let [tool, modifier, output] = &mut event.entity.items[..] else {
            return;
        };
        let [tool_sides, modifier_sides, xp_sides, output_sides] = &before.sets;
        if flag(state.flags, AUTO_XP) {
            drink(&mut game, pos, xp_sides, &mut state.tank, DRINKS);
        }
        let mut changed = false;
        if flag(state.flags, AUTO_OUTPUT) {
            changed |= put_out_of(&mut game, pos, output_sides, output, 1);
        }
        if flag(state.flags, AUTO_TOOL) && tool.is_none() {
            let fits = |host: &dyn Host, one: &ItemStack| goes_into(host, TOOL, one);
            *tool = take_one(&mut game, pos, tool_sides, fits);
            changed |= tool.is_some();
        }
        if flag(state.flags, AUTO_MODIFIER) {
            changed |= one_more(&mut game, pos, modifier_sides, modifier);
        }

        // Without something to work on the counter rests, so that an idle anvil writes nothing.
        if tool.is_some() && modifier.is_some() {
            let tries;
            (counter, tries) = count(counter, output.is_none());
            if tries && work(&mut game, pos, [tool, modifier, output], &mut state.tank) {
                let middle = pos.map(|c| f64::from(c) + 0.5);
                game.play_sound("minecraft:block.anvil.use", middle, 0.3, 1.0);
            }
        }
        if counter != old_counter {
            event.entity.nbt.insert(COUNTER.into(), Tag::Int(counter));
            changed = true;
        }
        if state != before {
            write(&mut event.entity.nbt, &state);
            game.sync(pos);
            changed = true;
        }
        if changed {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if change(&mut event.entity.nbt, &SETS, &TABS, event.context.id) {
            host.block_entity_sync(event.context.pos);
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        super::autoanvil_draw::draw(host, event);
    }
}

/// Takes one modifier more from a neighbour, if the slot has room for it.
fn one_more(
    game: &mut Game,
    pos: [i32; 3],
    sides: &SideConfig,
    slot: &mut Option<ItemStack>,
) -> bool {
    let fits = |host: &dyn Host, one: &ItemStack| {
        slot.as_ref()
            .is_none_or(|held| held.is_stackable_with(one) && held.count() < stack_limit(host, one))
    };
    let Some(one) = take_one(game, pos, sides, fits) else {
        return false;
    };
    let count = slot.as_ref().map_or(0, ItemStack::count) + 1;
    *slot = ItemResource::of(&one).to_stack(count);
    true
}

/// What the anvil makes, and what that takes.
struct Work {
    output: ItemStack,
    levels: u32,
    /// Of the modifiers; 0 is all of them.
    used: u32,
}

/// Does the work if there is any and the tank holds all it costs; else nothing changes.
fn work(
    game: &mut Game,
    pos: [i32; 3],
    [tool, modifier, output]: [&mut Option<ItemStack>; 3],
    tank: &mut FluidTank,
) -> bool {
    // Nothing costs less than a level.
    if tank.amount_mb() < level_to_liquid(1, ratio()) {
        return false;
    }
    let (Some(own), Some(other)) = (tool.as_ref(), modifier.as_ref()) else {
        return false;
    };
    let Some(work) = offered(game, pos, own, other) else {
        return false;
    };
    let cost = level_to_liquid(work.levels, ratio());
    if tank.amount_mb() < cost {
        return false;
    }
    let rest = ItemResource::of(other).to_stack(left(other.count(), work.used));
    tank.drain(cost, true);
    *tool = None;
    *modifier = rest;
    *output = Some(work.output);
    true
}

/// The anvil's own work, as the other mods leave it (`AnvilUpdateEvent`).
fn offered(game: &mut Game, pos: [i32; 3], tool: &ItemStack, modifier: &ItemStack) -> Option<Work> {
    let own = made(&*game.host, tool, modifier);
    let level = game.level;
    let Some(player) = game.host.fake_player(level, STAND_IN, "[OpenBlocks]") else {
        return own;
    };
    let (levels, used) = own
        .as_ref()
        .map_or((0, 0), |own| (own.levels as i32, own.used as i32));
    let asked = AnvilUpdateInputs::new(
        tool.clone(),
        Some(modifier.clone()),
        None,
        own.map(|own| own.output),
        levels,
        used,
    );
    let answer = player.anvil_update(HostSide::Server(game.host), pos, &asked);
    player.remove_fake(game.host);
    let answer = answer?;
    let levels = u32::try_from(answer.xp_cost)
        .ok()
        .filter(|cost| *cost > 0)?;
    Some(Work {
        output: answer.output?,
        levels,
        used: u32::try_from(answer.material_cost).unwrap_or(0),
    })
}

fn made(host: &dyn ServerHost, tool: &ItemStack, modifier: &ItemStack) -> Option<Work> {
    // An item that cannot be enchanted at all is no anvil's work.
    if has(tool, &format!("!{ENCHANTMENTS}")) {
        return None;
    }
    let bond = Bond {
        mends: ItemResource::of(tool).repairable(host, &ItemResource::of(modifier)),
        same_item: tool.same_item(modifier),
        is_book: has(modifier, STORED)
            || is(host, modifier, BOOK) && !has(modifier, &format!("!{STORED}")),
    };
    let world = World {
        host,
        known: host.enchantments(),
        tool,
    };
    let made = anvil_result(
        &piece(host, tool),
        Some((&piece(host, modifier), bond)),
        &world,
    )?;
    let mut output = tool.clone();
    if let Some(damage) = made.damage {
        output.set_damage(damage);
    }
    let mut patch = Compound::default();
    patch.insert(PRIOR.into(), Tag::Int(made.prior as i32));
    if !made.enchantments.is_empty() {
        let mut levels = Compound::default();
        for (id, level) in &made.enchantments {
            levels.insert(id.as_str().into(), Tag::Int(*level as i32));
        }
        let name = if is(host, tool, BOOK) {
            STORED
        } else {
            ENCHANTMENTS
        };
        patch.insert(name.into(), Tag::Compound(levels));
    }
    if let Err(error) = output.apply_components(&patch) {
        log::error!("{ANVIL}: {error:?}");
        return None;
    }
    Some(Work {
        output,
        levels: made.levels,
        used: made.used,
    })
}

struct World<'a> {
    host: &'a dyn ServerHost,
    known: Vec<EnchantmentInfo>,
    tool: &'a ItemStack,
}

impl Enchanting for World<'_> {
    fn facts(&self, id: &str) -> Option<(u32, u32)> {
        let one = self.known.iter().find(|one| one.id == id)?;
        Some((one.max_level, one.anvil_cost))
    }

    fn fits(&self, id: &str) -> bool {
        is(self.host, self.tool, BOOK) || self.host.enchantment_supports(id, self.tool.item())
    }

    fn compatible(&self, a: &str, b: &str) -> bool {
        self.host.enchantments_compatible(a, b)
    }
}

fn piece(host: &dyn Host, stack: &ItemStack) -> Piece {
    let enchantments: Levels = if is(host, stack, BOOK) {
        stack.stored_enchantments()
    } else {
        stack.enchantments()
    };
    let prior = stack
        .components()
        .and_then(|patch| number(patch.as_nbt(), PRIOR));
    Piece {
        count: stack.count(),
        wear: wear(host, stack),
        prior: prior.and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
        enchantments,
    }
}

/// None for what does not wear (`isDamageableItem`).
fn wear(host: &dyn Host, stack: &ItemStack) -> Option<Wear> {
    let never = [
        "minecraft:unbreakable",
        "!minecraft:damage",
        "!minecraft:max_damage",
    ];
    if never.iter().any(|name| has(stack, name)) {
        return None;
    }
    let own = stack
        .components()
        .and_then(|patch| number(patch.as_nbt(), "minecraft:max_damage"));
    let most = match own {
        Some(own) => u32::try_from(own).ok(),
        None => host.max_damage(stack.item()),
    };
    let most = most.filter(|most| *most > 0)?;
    Some(Wear {
        damage: stack.damage().min(most),
        most,
    })
}

/// Whether the stack's own data names a component, or its removal with a `!` before it.
fn has(stack: &ItemStack, name: &str) -> bool {
    let patch = stack.components();
    patch.is_some_and(|patch| patch.as_nbt().contains_key(&name.into()))
}

fn is(host: &dyn Host, stack: &ItemStack, id: &str) -> bool {
    stack.item().id(host) == id
}
