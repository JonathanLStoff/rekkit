//! The XP bottler in the world: it drinks XP liquid and fills glass bottles with it.

use mod_api::*;
use ox::base::config::settings;
use ox::base::facing::towards_player;
use ox::machines::sides::{SideConfig, flag};
use ox::machines::xpbottler::{
    AUTO_INPUT, AUTO_OUTPUT, AUTO_XP, DRINKS, INPUT, OUTPUT, SLOTS, WORK, capacity, work,
};
use ox::machines::xpbottler_gui::{SETS, TABS};
use ox::xp::tank_fluid::FluidTank;
use rekkit_hooks::game::Game;

use super::sides::{
    Sided, Way, change, drink, flags, put_out_of, send_tank, set, space, take_one, tank,
    write_flags, write_set, write_tank,
};
use crate::paint::paint_brush::number;
use crate::world::acts::no_screen_when_sneaking;

pub const BOTTLER: &str = "openblocks:xpbottler";
const GLASS: &str = "minecraft:glass_bottle";
const FULL: &str = "minecraft:experience_bottle";
const PROGRESS: &str = "progress";
const FACING: &str = "facing";
const GLASS_SIDES: &str = SETS[0];
const XP_SIDES: &str = SETS[1];
const FULL_SIDES: &str = SETS[2];

static OTHERS: Sided = Sided {
    slots: &[
        (INPUT, GLASS_SIDES, Way::In),
        (OUTPUT, FULL_SIDES, Way::Out),
    ],
    tank: (XP_SIDES, Way::In),
    size: capacity,
};

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    let glass = r.item_key(GLASS);
    let entity = r
        .block_entity_type("xpbottler")
        .blocks(&["xpbottler"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Bottler { glass }) {
        log::error!("{BOTTLER}: {error:?}");
        return;
    }
    OTHERS.register(r, &entity);
    let block = r.block_key(BOTTLER);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(BOTTLER.into()),
            inputs: vec![INPUT],
            outputs: vec![OUTPUT],
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(BOTTLER, Rules { glass });
    super::xpbottler_screen::register(r, ctx);
}

/// What a bottler has besides its slots.
#[derive(Clone, PartialEq)]
pub struct State {
    pub progress: i32,
    pub tank: FluidTank,
    /// As in `SETS`.
    pub sets: [SideConfig; 3],
    pub flags: u8,
}

pub fn read(data: &Compound) -> State {
    State {
        progress: number(data, PROGRESS).unwrap_or(0).clamp(0, WORK),
        tank: tank(data, capacity(settings().features.xp_to_liquid_ratio)),
        sets: SETS.map(|name| set(data, name)),
        flags: flags(data),
    }
}

fn write(data: &mut Compound, state: &State) {
    data.insert(PROGRESS.into(), Tag::Int(state.progress));
    write_tank(data, &state.tank);
    for (name, set) in SETS.into_iter().zip(&state.sets) {
        write_set(data, name, set);
    }
    write_flags(data, state.flags);
}

struct Rules {
    glass: ItemKey,
}

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= event.slot == INPUT && event.stack.item() == self.glass;
        }
    }
}

struct Bottler {
    glass: ItemKey,
}

#[mod_api::horizon_part]
impl BlockPart for Bottler {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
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
impl BlockEntityPart for Bottler {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &read(&Compound::default()));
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

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(event.slot as usize == INPUT && event.stack.item() == self.glass)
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
        let [input, output] = &mut event.entity.items[..] else {
            return;
        };
        let [glass_sides, xp_sides, full_sides] = &before.sets;
        if flag(state.flags, AUTO_XP) {
            drink(&mut game, pos, xp_sides, &mut state.tank, DRINKS);
        }
        let mut moved = false;
        if flag(state.flags, AUTO_OUTPUT) {
            moved |= put_out_of(&mut game, pos, full_sides, output, 1);
        }
        if flag(state.flags, AUTO_INPUT) && input.is_none() {
            let glass = self.glass;
            *input = take_one(&mut game, pos, glass_sides, |_, one| one.item() == glass);
            moved |= input.is_some();
        }

        let has_glass = input.as_ref().is_some_and(|held| held.item() == self.glass);
        let can_work = has_glass && space(&state.tank) == 0 && has_room(&game, output.as_ref());
        let (progress, done) = work(state.progress, can_work);
        state.progress = progress;
        if done && let Some(output_now) = one_more(&game, output.as_ref()) {
            *output = Some(output_now);
            *input = input.take().and_then(|glass| glass.shrink(1));
            state.tank.contents = None;
            let middle = pos.map(|c| f64::from(c) + 0.5);
            game.play_sound("openblocks:bottler.signal", middle, 0.5, 0.8);
        }
        if state != before {
            write(&mut event.entity.nbt, &state);
            game.sync(pos);
            *event.reply = BlockEntityTickReply::Changed;
        } else if moved {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if change(&mut event.entity.nbt, &SETS, &TABS, event.context.id) {
            host.block_entity_sync(event.context.pos);
        }
    }
}

fn has_room(game: &Game, output: Option<&ItemStack>) -> bool {
    output.is_none_or(|held| {
        game.item_id(held.item()) == FULL
            && held.count() < super::sides::stack_limit(&*game.host, held)
    })
}

/// The output slot with one full bottle more.
fn one_more(game: &Game, output: Option<&ItemStack>) -> Option<ItemStack> {
    match output {
        Some(held) => {
            let mut more = held.clone();
            more.grow(1).ok()?;
            Some(more)
        }
        None => game.key(FULL).map(ItemStack::of),
    }
}
