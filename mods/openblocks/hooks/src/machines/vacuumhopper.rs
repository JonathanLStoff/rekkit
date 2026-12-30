//! The vacuum hopper in the world: it pulls items and experience in and hands them out through
//! its chosen sides.

use std::sync::atomic::{AtomicU32, Ordering};

use mod_api::*;
use ox::base::config::settings;
use ox::machines::sides::SideConfig;
use ox::machines::vacuumhopper::{ITEMS_OUT, SLOTS, XP_OUT, capacity, gives_at, share};
use ox::machines::vacuumhopper_gui::{SETS, TABS};
use ox::machines::vacuumhopper_pull::{Pull, field, pull, pulls_flying, touches};
use ox::world::projectile::SIZE as FLYING_SIZE;
use ox::xp::liquid_xp::{liquid_to_xp, xp_to_liquid};
use ox::xp::tank_fluid::FluidTank;
use rekkit_hooks::game::Game;

use super::sides::{
    Sided, Way, change, fill, pour, put_out_of, send_tank, set, space, stack_limit, tank,
    write_set, write_tank,
};
use crate::paint::paint_brush::number;
use crate::world::projectile;
use crate::xp::xp_orb_no_fly;

pub const HOPPER: &str = "openblocks:vacuumhopper";
const DISABLED: &str = "vacuumDisabled";
const ITEM_SIDES: &str = SETS[0];
const XP_SIDES: &str = SETS[1];
/// How far above its feet the original has an item's place, and an orb's.
const ITEM_MIDDLE: f64 = 0.125;
const ORB_MIDDLE: f64 = 0.25;

static OTHERS: Sided = Sided {
    slots: &[
        (0, ITEM_SIDES, Way::Out),
        (1, ITEM_SIDES, Way::Out),
        (2, ITEM_SIDES, Way::Out),
        (3, ITEM_SIDES, Way::Out),
        (4, ITEM_SIDES, Way::Out),
        (5, ITEM_SIDES, Way::Out),
        (6, ITEM_SIDES, Way::Out),
        (7, ITEM_SIDES, Way::Out),
        (8, ITEM_SIDES, Way::Out),
        (9, ITEM_SIDES, Way::Out),
    ],
    tank: (XP_SIDES, Way::Out),
    size: capacity,
};

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    let portal = r.particle_key("minecraft:portal");
    let entity = r
        .block_entity_type("vacuumhopper")
        .blocks(&["vacuumhopper"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Hopper { portal }) {
        log::error!("{HOPPER}: {error:?}");
        return;
    }
    OTHERS.register(r, &entity);
    let block = r.block_key(HOPPER);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(HOPPER.into()),
            inputs: all.clone(),
            outputs: all.clone(),
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    super::vacuumhopper_screen::register(r, ctx);
}

/// What a hopper has besides its slots.
#[derive(Clone, PartialEq)]
pub struct State {
    pub tank: FluidTank,
    /// As in `SETS`: for items, for XP.
    pub sets: [SideConfig; 2],
    pub disabled: bool,
}

pub fn read(data: &Compound) -> State {
    State {
        tank: tank(data, capacity(ratio())),
        sets: SETS.map(|name| set(data, name)),
        disabled: number(data, DISABLED).unwrap_or(0) != 0,
    }
}

fn write(data: &mut Compound, state: &State) {
    write_tank(data, &state.tank);
    for (name, set) in SETS.into_iter().zip(&state.sets) {
        write_set(data, name, set);
    }
    data.insert(DISABLED.into(), Tag::Byte(state.disabled.into()));
}

fn ratio() -> i32 {
    settings().features.xp_to_liquid_ratio
}

struct Hopper {
    portal: ParticleKey,
}

#[mod_api::horizon_part]
impl BlockPart for Hopper {
    /// Sneaking with an empty hand switches it off and on; any other click opens the screen.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        if player.entity().is_shift_key_down(&*host) != Some(true) {
            return None;
        }
        if event.click.stack.is_some() {
            return Some(InteractionResult::Pass);
        }
        let level = player.level(&*host)?;
        let mut game = Game::at(host, level);
        let pos = event.click.pos;
        game.native_with_mod_block_entity(pos, |entity| {
            let mut state = read(&entity.nbt);
            state.disabled = !state.disabled;
            write(&mut entity.nbt, &state);
        })?;
        game.sync(pos);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Hopper {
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
        let items = &mut event.entity.items[..];
        let mut moved = draw_in(&mut game, pos, &mut state, items);
        if !state.disabled && gives_at(game.game_time()) {
            let [item_sides, xp_sides] = &before.sets;
            pour(&mut game, pos, xp_sides, &mut state.tank, XP_OUT);
            if let Some(first) = items.iter_mut().find(|slot| slot.is_some()) {
                moved |= put_out_of(&mut game, pos, item_sides, first, ITEMS_OUT);
            }
        }
        if state != before {
            write(&mut event.entity.nbt, &state);
            game.sync(pos);
            *event.reply = BlockEntityTickReply::Changed;
        } else if moved {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        if read(&event.entity.nbt).disabled {
            return;
        }
        let middle = event.pos.map(|c| f64::from(c) + 0.5);
        let speed = [chance() - 0.5, chance() - 1.0, chance() - 0.5];
        host.add_particle(&ParticleOptions::simple(self.portal), middle, speed);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if change(&mut event.entity.nbt, &SETS, &TABS, event.context.id) {
            host.block_entity_sync(event.context.pos);
        }
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        super::vacuumhopper_draw::draw(event);
    }
}

/// Takes the items and orbs that are there, and pulls the others nearer. A hopper that is off
/// still takes what touches it: the original asks for the flag in its tick only, not when
/// something runs into the block.
fn draw_in(
    game: &mut Game,
    pos: [i32; 3],
    state: &mut State,
    items: &mut [Option<ItemStack>],
) -> bool {
    let [low, high] = if state.disabled {
        [pos.map(f64::from), pos.map(|c| f64::from(c) + 1.0)]
    } else {
        field(pos)
    };
    let off = state.disabled;
    let mut changed = false;
    let draws = |game: &mut Game, entity: EntityRef, up: f64| {
        let Some([x, y, z]) = entity.position(&*game.host) else {
            return false;
        };
        match pull(pos, [x, y + up, z]) {
            _ if off => true,
            Pull::Take => true,
            Pull::Push(speed) => {
                entity.push(game.host, speed);
                false
            }
            Pull::Nothing => false,
        }
    };

    let found = game.level.entities_in(&*game.host, low, high);
    for entity in found.unwrap_or_default() {
        let lying = game.host.item_entity(entity);
        // The cannon's flying items, too.
        let stack = match lying {
            Some(item) => item.stack(&*game.host),
            None => projectile::held(game.host, entity),
        };
        let Some(stack) = stack else {
            continue;
        };
        let places = places(&*game.host, items, &stack);
        let comes = if lying.is_some() {
            !places.is_empty() && draws(game, entity, ITEM_MIDDLE)
        } else {
            // One that finds no room is pulled all the same.
            let comes = caught(game, pos, entity)
                || falls(game, entity) && draws(game, entity, ITEM_MIDDLE);
            comes && !places.is_empty()
        };
        if !comes {
            continue;
        }
        let taken: u32 = places.iter().map(|(_, count)| count).sum();
        let resource = ItemResource::of(&stack);
        // Out of the world first: another hopper's tick must not find it again.
        let gone = match stack.count() - taken {
            0 => entity.discard(game.host),
            left => resource.to_stack(left).is_some_and(|rest| match lying {
                Some(item) => item.set_stack(game.host, rest) == Ok(true),
                None => projectile::leave(game.host, entity, &rest),
            }),
        };
        if gone {
            for (slot, count) in places {
                items[slot] = match items[slot].take() {
                    Some(held) => resource.to_stack(held.count() + count),
                    None => resource.to_stack(count),
                };
            }
            changed = true;
        }
    }

    let dimension = game.level.dimension_id().to_string();
    for orb in game.host.experience_orbs(&dimension, low, high) {
        let room = liquid_to_xp(space(&state.tank), ratio());
        let Some(entity) = game.host.entity(orb.id).filter(|_| room > 0) else {
            continue;
        };
        if !draws(game, entity, ORB_MIDDLE) {
            continue;
        }
        let at = entity.position(&*game.host).unwrap_or_default();
        let value = u32::try_from(orb.value).unwrap_or(0);
        let share = share(value, orb.count, room);
        let gone = match share.left {
            None => entity.discard(game.host),
            Some((value, count)) => {
                let value = i32::try_from(value).ok();
                let host = &mut *game.host;
                host.set_experience_orb(&dimension, orb.id, value, Some(count), None)
            }
        };
        if gone {
            fill(&mut state.tank, xp_to_liquid(share.points, ratio()));
            let level = game.level;
            let [x, y, z] = at;
            if share.spilt > 0 && !level.award_experience(game.host, x, y, z, share.spilt) {
                log::warn!("{HOPPER}: {} points found no place", share.spilt);
            }
        }
    }
    for (entity, value) in xp_orb_no_fly::inside(game, low, high) {
        let room = liquid_to_xp(space(&state.tank), ratio());
        if room == 0 || !draws(game, entity, ORB_MIDDLE) {
            continue;
        }
        let at = entity.position(&*game.host).unwrap_or_default();
        let share = share(u32::try_from(value).unwrap_or(0), 1, room);
        if entity.discard(game.host) {
            fill(&mut state.tank, xp_to_liquid(share.points, ratio()));
            let left = share.left.and_then(|(value, _)| i16::try_from(value).ok());
            if let Some(left) = left {
                xp_orb_no_fly::spawn(game.host, game.level, at, left);
            }
        }
    }
    changed
}

/// Whether a flying item runs into the hopper; then it is taken however fast it is.
fn caught(game: &Game, pos: [i32; 3], entity: EntityRef) -> bool {
    let feet = entity.position(&*game.host);
    feet.is_some_and(|feet| touches(pos, feet, FLYING_SIZE))
}

fn falls(game: &Game, entity: EntityRef) -> bool {
    let speed = entity.velocity(&*game.host);
    speed.is_some_and(|[_, up, _]| pulls_flying(up))
}

/// The slots `stack` goes into, each one after the other, and how many into each.
fn places(host: &dyn Host, items: &[Option<ItemStack>], stack: &ItemStack) -> Vec<(usize, u32)> {
    let (limit, resource) = (stack_limit(host, stack), ItemResource::of(stack));
    let mut left = stack.count();
    let mut places = Vec::new();
    for (slot, held) in items.iter().enumerate() {
        let room = match held {
            Some(held) if ItemResource::of(held) != resource => 0,
            Some(held) => limit.saturating_sub(held.count()),
            None => limit,
        };
        let count = room.min(left);
        if count > 0 {
            places.push((slot, count));
            left -= count;
        }
    }
    places
}

/// Any number from 0 up to 1, another one each time.
pub fn chance() -> f64 {
    static LAST: AtomicU32 = AtomicU32::new(1);
    let next = |last: u32| Some(last.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    let last = LAST.try_update(Ordering::Relaxed, Ordering::Relaxed, next);
    let (Ok(drawn) | Err(drawn)) = last;
    f64::from(drawn >> 16) / 65_536.0
}
