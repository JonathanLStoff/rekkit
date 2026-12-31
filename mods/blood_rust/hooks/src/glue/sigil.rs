use std::collections::HashMap;

use blood_rust::config::Config;
use blood_rust::sigil::{Toggle, describe, fluid};
use blood_rust::spell::impact::simple_shot::Shot as SimpleShot;
use blood_rust::spell::paradigm::Caster;
use blood_rust::spell::simple::Throw;
use blood_rust::world::Owner;
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge, game, game::seen};

use super::{config, network, projectile, sigils_two};

const WATER: &str = "minecraft:water";
const LAVA: &str = "minecraft:lava";
const AIR: &str = "minecraft:air";
const ALTAR: &str = "blood_rust:blood_altar";
const MASTER_STONE: &str = "blood_rust:master_ritual_stone";
const SOCKET: &str = "blood_rust:filled_socket";
const NETHER: &str = "minecraft:the_nether";

const FIZZ: &str = "minecraft:block.fire.extinguish";
const BLOOD_LIGHT: &str = "blood_rust:blood_light";
const BOOST: &str = "blood_rust:boost";

const BUCKET_MB: u32 = 1000;

const LAUNCH_SPEED: f64 = 1.7;

const LIGHT_SPEED: f64 = 1.2;
const BOOST_SPEED: f64 = 0.35;

#[derive(Clone, Copy)]
enum Kind {
    Water,
    Lava,
    Void,
    Air,
    BloodLamp,
    Divination,
    Sight,
}

const KINDS: [Kind; 7] = [
    Kind::Water,
    Kind::Lava,
    Kind::Void,
    Kind::Air,
    Kind::BloodLamp,
    Kind::Divination,
    Kind::Sight,
];

impl Kind {
    fn goes_first(self) -> bool {
        matches!(self, Kind::Water | Kind::Lava | Kind::Void)
    }

    fn id(self) -> &'static str {
        match self {
            Kind::Water => "blood_rust:water_sigil",
            Kind::Lava => "blood_rust:lava_sigil",
            Kind::Void => "blood_rust:void_sigil",
            Kind::Air => "blood_rust:air_sigil",
            Kind::BloodLamp => "blood_rust:sigil_of_the_blood_lamp",
            Kind::Divination => "blood_rust:divination_sigil",
            Kind::Sight => "blood_rust:sigil_of_sight",
        }
    }

    fn cost(self, config: &Config) -> i32 {
        match self {
            Kind::Water => config.sigil_water_cost,
            Kind::Lava => config.sigil_lava_cost,
            Kind::Void => config.sigil_void_cost,
            Kind::Air => config.sigil_air_cost,
            Kind::BloodLamp => config.sigil_blood_light_cost,
            Kind::Divination | Kind::Sight => 0,
        }
    }
}

struct Sigil(Kind);

struct Click<'a> {
    stack: &'a ItemStack,
    pos: [i32; 3],
    face: [i32; 3],
    player: u128,
}

impl Sigil {
    fn click(&self, host: &mut dyn ServerHost, event: &Click<'_>) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != self.0.id() {
            return None;
        }
        let cfg = config::get();

        if matches!(self.0, Kind::Divination) {
            let mut lines: Vec<String> = super::reagent::amounts(&mut game, event.pos)
                .into_iter()
                .map(|(reagent, amount)| format!("Reagent: {},Amount: {amount}", reagent.id()))
                .collect();
            if game.native_block(event.pos) == MASTER_STONE
                && let Some(stone) = game
                    .native_with_mod_block_entity(event.pos, |other| {
                        super::ritual::load_stone(&other.nbt)
                    })
                    .flatten()
            {
                lines.extend(
                    stone
                        .reagents
                        .iter()
                        .map(|r| format!("Reagent: {},Amount: {}", &*r.id, r.amount)),
                );
            }
            if !lines.is_empty() && bind(&mut game, event.stack, event.player).is_some() {
                for line in lines {
                    game.native_chat(&line);
                }
                return game.answer();
            }
        }

        if matches!(self.0, Kind::Divination | Kind::Sight) {
            if game.native_block(event.pos) != ALTAR || game.is_sneaking() {
                return None;
            }
            altar_chat(&mut game, event.pos, matches!(self.0, Kind::Sight));
            return game.answer();
        }

        if self.0.goes_first() && game.is_sneaking() {
            return None;
        }
        let bound = bind(&mut game, event.stack, event.player);

        match self.0 {
            Kind::BloodLamp => {
                let Some((owner, _)) = bound else {
                    return game.answer();
                };
                if !network::charge(&mut game, owner, self.0.cost(&cfg)) {
                    return game.answer();
                }
                let at = offset(event.pos, event.face);
                if game.native_block(at) == AIR {
                    game.set_block(at, BLOOD_LIGHT);
                }
                game.answer()
            }

            Kind::Void => {
                let (owner, _) = bound?;
                if !may_change(&game, event.player, event.pos) {
                    return None;
                }
                let side = side_of(event.face)?;
                let face = game::face(side);

                if has_tank(&mut game, event.pos, Some(face)) {
                    game.drain_fluid(event.pos, face, BUCKET_MB, false)?;
                    if !network::charge(&mut game, owner, self.0.cost(&cfg)) {
                        return None;
                    }
                    game.drain_fluid(event.pos, face, BUCKET_MB, true);
                    return game.answer();
                }
                let at = offset(event.pos, event.face);
                if !may_change(&game, event.player, at)
                    || fluid_at(&game, at).is_none()
                    || !network::charge(&mut game, owner, self.0.cost(&cfg))
                {
                    return None;
                }
                game.set_block(at, AIR)
                    .then_some(InteractionResult::Success)
            }

            Kind::Water | Kind::Lava => {
                let (owner, _) = bound?;
                if !may_change(&game, event.player, event.pos) {
                    return None;
                }
                let side = side_of(event.face)?;
                let fluid = if matches!(self.0, Kind::Water) {
                    WATER
                } else {
                    LAVA
                };
                let face = Some(game::face(side));

                if has_tank(&mut game, event.pos, face) {
                    if game.fill_fluid(event.pos, face, fluid, BUCKET_MB, false) > 0
                        && network::charge(&mut game, owner, self.0.cost(&cfg))
                    {
                        game.fill_fluid(event.pos, face, fluid, BUCKET_MB, true);
                    }
                    return None;
                }

                if game.native_block(event.pos) == SOCKET {
                    return None;
                }
                let at = offset(event.pos, event.face);
                if !may_change(&game, event.player, at)
                    || !can_place(&game, at, fluid, false)
                    || !network::charge(&mut game, owner, self.0.cost(&cfg))
                {
                    return None;
                }

                if fluid == WATER && is_ultrawarm(&game) {
                    game.play_sound(FIZZ, at.map(|v| f64::from(v) + 0.5), 0.5, 2.6);
                    return game.answer();
                }
                place_fluid(&mut game, at, fluid).then_some(InteractionResult::Success)
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Sigil {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));

        if self.0.goes_first() || game.answered() || game.item_id(event.stack.item()) != self.0.id()
        {
            return None;
        }
        let (owner, stack) = bind(&mut game, event.stack, event.player)?;
        if game.is_sneaking() && !matches!(self.0, Kind::Divination) {
            return None;
        }
        match self.0 {
            Kind::Air => launch(&mut game, event.player, owner, stack),
            Kind::Divination => {
                let lp = network::update(|net| net.lp(owner)).unwrap_or(0);
                game.native_chat(&format!("Current Essence: {lp}LP"));
                Some(InteractionResult::Success)
            }
            Kind::BloodLamp => {
                blood_lamp(&mut game, event.player, owner);
                Some(InteractionResult::Success)
            }
            _ => None,
        }
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        if !self.0.goes_first() {
            return None;
        }
        self.click(
            host,
            &Click {
                stack: event.stack,
                pos: event.click.pos,
                face: event.click.hit.face,
                player: event.click.player,
            },
        )
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if self.0.goes_first() {
            return None;
        }
        self.click(
            host,
            &Click {
                stack: event.stack,
                pos: event.pos,
                face: event.face,
                player: event.player,
            },
        )
    }
}

pub(super) fn bind(
    game: &mut Game<'_>,
    stack: &ItemStack,
    player: u128,
) -> Option<(Owner, ItemStack)> {
    let real = game.host.player(player)?;
    let name = real.name(&*game.host).unwrap_or_default();
    let item = game.item_id(stack.item());
    let mut bound = stack.clone();
    let fresh = network::owner_of(&bound).is_none();
    if !network::bind(&mut bound, &item, Owner(player), &name, true) {
        return None;
    }
    if fresh {
        let held = game.stack(&bound);
        game.set_held(&held);
    }
    let owner = network::owner_of(&bound)?.owner;
    Some((owner, bound))
}

fn set_entries(stack: &mut ItemStack, entries: &[(&str, &str)]) {
    let map: HashMap<String, String> = entries
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    bridge::set_custom_data(stack, &map, None);
}

pub(super) fn may_change(game: &Game<'_>, player: u128, pos: [i32; 3]) -> bool {
    let host: &dyn ServerHost = &*game.host;
    host.player(player)
        .is_some_and(|p| p.may_build(host) == Some(true) && p.may_interact(host, pos) == Some(true))
}

fn boost_level(game: &Game<'_>, player: u128) -> Option<i32> {
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    let living = game.host.living(entity)?;
    let key = game.host.effect_key(BOOST)?;
    let effects = living.effects(&*game.host)?;
    effects
        .iter()
        .find(|effect| effect.id == key)
        .map(|effect| effect.amplifier)
}

pub(super) fn grant(game: &mut Game<'_>, player: u128, id: &str, ticks: i32, amplifier: i32) {
    let Some(key) = game.host.effect_key(id) else {
        return;
    };
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let effect = ActiveEffect::new(key, ticks, amplifier, false, true, true);
    living.add_effect(&mut *game.host, &effect);
}

fn launch(
    game: &mut Game<'_>,
    player: u128,
    owner: Owner,
    stack: ItemStack,
) -> Option<InteractionResult> {
    let [_, look] = game.sight()?;
    let speed = LAUNCH_SPEED
        + boost_level(game, player).map_or(0.0, |level| f64::from(level + 1) * BOOST_SPEED);
    let motion = look.map(|axis| axis * speed);
    game.host
        .player(player)?
        .set_velocity(&mut *game.host, motion);
    if let Some(feet) = game.feet() {
        game.play_sound(FIZZ, feet.map(|v| v + 0.5), 0.5, 2.6);
    }
    if let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) {
        entity.set_fall_distance(&mut *game.host, 0.0);
    }
    if game.is_creative() {
        return Some(InteractionResult::Success);
    }
    let cost = Kind::Air.cost(&config::get());
    let paid = network::charge(game, owner, cost);
    let mut stack = stack;
    set_entries(
        &mut stack,
        &[("unusable", if paid { "false" } else { "true" })],
    );
    let held = game.stack(&stack);
    game.set_held(&held);
    Some(InteractionResult::Success)
}

fn blood_lamp(game: &mut Game<'_>, player: u128, owner: Owner) {
    let cost = Kind::BloodLamp.cost(&config::get()) * 5;
    if !network::charge(game, owner, cost) {
        return;
    }
    let (Some(at), Some([_, look])) = (game.feet(), game.sight()) else {
        return;
    };
    let Some(who) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let caster = Caster {
        body: who.id(),
        at,
        look,
    };
    projectile::throw(
        &mut *game.host,
        game.level,
        Throw::ahead(SimpleShot::BloodLight),
        &caster,
        LIGHT_SPEED,
        1.0,
    );
}

fn altar_chat(game: &mut Game<'_>, pos: [i32; 3], more: bool) {
    let Some(data) = game.native_with_mod_block_entity(pos, |other| other.nbt.clone()) else {
        return;
    };
    let life = int(&data, "LifeEssence").unwrap_or(0);
    if !more {
        game.native_chat(&format!("Altar's Current Essence: {life} LP"));
        let tier = int(&data, "Tier").unwrap_or(1);
        let capacity = int(&data, "Capacity").unwrap_or(0);
        game.native_chat(&format!("Altar's Current Tier: {tier}"));
        game.native_chat(&format!("Capacity: {capacity} LP"));
        return;
    }
    if let Some(stack) = game.item_slot(pos, 0) {
        let count = game.stack(&stack).count as i32;
        let progress = int(&data, "Progress").unwrap_or(0);
        let required = int(&data, "LiquidRequired").unwrap_or(0);
        let consumption = int(&data, "Consumption").unwrap_or(0);
        game.native_chat(&format!(
            "Altar's Progress: {progress}LP/{}LP",
            required * count
        ));
        game.native_chat(&format!("Consumption Rate: {consumption}LP/t"));
    }
    game.native_chat(&format!("Altar's Current Essence: {life} LP"));
    let input = int(&data, "InputLP").unwrap_or(0);
    let output = int(&data, "OutputLP").unwrap_or(0);
    game.native_chat(&format!(" Input Tank: {input} LP"));
    game.native_chat(&format!(" Output Tank: {output} LP"));
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn has_tank(game: &mut Game<'_>, pos: [i32; 3], face: Option<Direction>) -> bool {
    game.level
        .capability(&mut *game.host, &FLUIDS, pos, face)
        .is_some()
}

fn is_ultrawarm(game: &Game<'_>) -> bool {
    game.level.dimension_id() == NETHER
}

fn offset(pos: [i32; 3], face: [i32; 3]) -> [i32; 3] {
    [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]]
}

fn side_of(face: [i32; 3]) -> Option<Side> {
    match face {
        [0, -1, 0] => Some(Side::Down),
        [0, 1, 0] => Some(Side::Up),
        [0, 0, -1] => Some(Side::North),
        [0, 0, 1] => Some(Side::South),
        [-1, 0, 0] => Some(Side::West),
        [1, 0, 0] => Some(Side::East),
        _ => None,
    }
}

pub(super) fn fluid_at(game: &Game<'_>, pos: [i32; 3]) -> Option<(String, bool)> {
    let name = game.native_block(pos);
    game.host.fluid_key(&name)?;
    let state = game.level.fluid_state(&*game.host, pos)?;
    (!state.is_empty()).then(|| (name, state.is_source()))
}

fn gives_way(game: &Game<'_>, state: BlockState, any_shape: bool) -> bool {
    let states = game.host.block_states();
    if states.replaceable(state) == Some(true) {
        return true;
    }
    let open = if any_shape {
        states.is_solid_render(state) == Some(false)
    } else {
        matches!(
            states.collision(state),
            Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes))
                if boxes.is_empty()
        )
    };
    open && states.has_block_entity(state) == Some(false)
        && states
            .destroy_speed(state)
            .is_some_and(|speed| speed >= 0.0)
}

fn place_fluid(game: &mut Game<'_>, at: [i32; 3], fluid: &str) -> bool {
    let kept = game
        .level
        .block_state(&*game.host, at)
        .is_some_and(|state| game.host.block_states().replaceable(state) == Some(false));
    if kept {
        let level = game.level;
        if !matches!(
            level.destroy_block(&mut *game.host, at, true, None, false),
            Ok(Some(_))
        ) {
            return false;
        }
    }
    game.set_block(at, fluid)
}

fn can_place(game: &Game<'_>, at: [i32; 3], fluid: &str, any_shape: bool) -> bool {
    let host: &dyn ServerHost = &*game.host;
    let Some(state) = game.level.block_state(host, at) else {
        return false;
    };
    if !gives_way(game, state, any_shape) {
        return false;
    }
    !fluid_at(game, at).is_some_and(|(name, source)| source && name == fluid)
}

const FLUID_SIGIL: &str = "blood_rust:fluid_sigil";
const FLUID: &str = "bmFluid";
const AMOUNT: &str = "bmAmount";
const STATE: &str = "actionState";

const SIGIL_REACH: f64 = 5.0;

struct FluidSigil;

#[mod_api::horizon_part]
impl ItemPart for FluidSigil {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || game.item_id(event.stack.item()) != FLUID_SIGIL {
            return None;
        }
        let data = bridge::custom_data(event.stack);
        let number = |key: &str| data.get(key).and_then(|v| v.parse::<u32>().ok());
        let state = number(STATE).unwrap_or(0) as usize % fluid::STATES.len();
        if game.is_sneaking() {
            let next = fluid::next_state(state);
            let mut stack = event.stack.clone();
            set_entries(&mut stack, &[(STATE, &next.to_string())]);
            let held = game.stack(&stack);
            game.set_held(&held);
            game.native_chat(fluid::STATES[next]);
            return Some(InteractionResult::Success);
        }
        let amount = number(AMOUNT).unwrap_or(0);
        let kept = data.get(FLUID).filter(|_| amount > 0).cloned();
        let (name, left) = pour(&mut game, event.player, state, kept, amount)?;
        let mut stack = event.stack.clone();
        set_entries(&mut stack, &[(FLUID, &name), (AMOUNT, &left.to_string())]);
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }
}

fn pour(
    game: &mut Game<'_>,
    player: u128,
    state: usize,
    kept: Option<String>,
    amount: u32,
) -> Option<(String, u32)> {
    let [eye, look] = game.sight()?;
    let to = std::array::from_fn(|a| eye[a] + look[a] * SIGIL_REACH);
    let fluids = if matches!(state, 0 | 1 | 5) {
        ClipFluid::SourceOnly
    } else {
        ClipFluid::None
    };
    let hit = game
        .level
        .clip(&*game.host, eye, to, ClipBlock::Outline, fluids)
        .filter(|hit| !hit.miss)?;
    let pos = hit.block;
    let (face, side) = match hit.face {
        BlockFace::Down => ([0, -1, 0], Side::Down),
        BlockFace::Up => ([0, 1, 0], Side::Up),
        BlockFace::North => ([0, 0, -1], Side::North),
        BlockFace::South => ([0, 0, 1], Side::South),
        BlockFace::West => ([-1, 0, 0], Side::West),
        BlockFace::East => ([1, 0, 0], Side::East),
        _ => return None,
    };
    let space = fluid::CAPACITY.saturating_sub(amount);
    let fits = |name: &str| kept.as_deref().is_none_or(|k| k == name);
    match state {
        0 | 1 => {
            let (name, source) = fluid_at(game, pos)?;
            let after = fluid::soak(amount, state == 1)?;
            if !source || !fits(&name) || !may_change(game, player, pos) {
                return None;
            }
            if !game.is_creative() && !game.set_block(pos, AIR) {
                return None;
            }
            Some((name, after))
        }
        2 => {
            let name = kept?;
            let at = offset(pos, face);

            if amount < BUCKET_MB
                || !may_change(game, player, pos)
                || !may_change(game, player, at)
                || !can_place(game, at, &name, true)
                || fluid_at(game, at).is_some_and(|(_, source)| source)
            {
                return None;
            }
            let creative = game.is_creative();
            if name == WATER && is_ultrawarm(game) {
                if let Some(feet) = game.feet() {
                    game.play_sound(FIZZ, feet, 0.5, 2.6);
                }
            } else if !place_fluid(game, at, &name) {
                return None;
            }
            (!creative).then(|| (name, amount - BUCKET_MB))
        }
        3 => {
            let name = kept?;
            let taken = game.fill_fluid(pos, game::face(side), &name, amount, true);
            (taken > 0).then(|| (name, amount - taken))
        }
        4 => {
            let direction = game::face(side);
            let (name, _) = game.drain_fluid(pos, direction, fluid::CAPACITY, false)?;
            if !fits(&name) || space == 0 {
                return None;
            }
            let (name, came) = game.drain_fluid(pos, direction, fluid::CAPACITY, true)?;
            Some((name, amount + came.min(space)))
        }

        _ => {
            if !may_change(game, player, pos) {
                return None;
            }
            let cells = fluid::beast_cells(pos, |cell| fluid_at(game, cell).is_some());
            let (mut held, mut total) = (kept, amount);
            for cell in cells {
                let Some(after) = fluid::soak(total, true) else {
                    break;
                };
                let Some((name, true)) = fluid_at(game, cell) else {
                    continue;
                };
                if held.as_ref().is_some_and(|held| *held != name)
                    || !may_change(game, player, cell)
                    || !game.set_block(cell, AIR)
                {
                    continue;
                }
                held = Some(name);
                total = after;
            }
            held.filter(|_| total > amount).map(|name| (name, total))
        }
    }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let item = seen(host, event.stack).item;
    let Some(about) = describe(&item) else {
        return;
    };
    let mut line = |text: String| event.lines.push((Text::literal(text), network::GREY));
    for text in about {
        line((*text).to_owned());
    }
    let data = bridge::custom_data(event.stack);
    if item == FLUID_SIGIL {
        if !data.is_empty() {
            let number = |key: &str| data.get(key).and_then(|v| v.parse::<usize>().ok());
            let state = number(STATE).unwrap_or(0) % fluid::STATES.len();
            line(
                fluid::STATES[state]
                    .trim_start_matches("Now in ")
                    .to_owned(),
            );
            let held = number(AMOUNT).filter(|mb| *mb > 0).zip(data.get(FLUID));
            line(held.map_or("Empty".to_owned(), |(mb, name)| {
                let name = name.rsplit(':').next().unwrap_or_default();
                format!("{mb}mB of {name}")
            }));
        }
        return;
    }
    let Some(binding) = network::owner_of(event.stack) else {
        return;
    };
    if item == sigils_two::INHIBITOR || Toggle::ALL.iter().any(|toggle| toggle.id() == item) {
        let on = sigils_two::active(&data);
        line(if on { "Activated" } else { "Deactivated" }.to_owned());
    }
    line(format!("{}{}", network::CURRENT_OWNER, binding.name));
}

pub(super) fn part_of(id: &str) -> Option<Box<dyn ItemPart>> {
    if id == FLUID_SIGIL {
        return Some(Box::new(FluidSigil) as Box<dyn ItemPart>);
    }
    KINDS
        .into_iter()
        .find(|kind| kind.id() == id)
        .map(|kind| Box::new(Sigil(kind)) as Box<dyn ItemPart>)
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(FLUID_SIGIL);
    r.item_part(key, FluidSigil);
    for kind in KINDS {
        let key = r.item_key(kind.id());
        r.item_part(key, Sigil(kind));
    }
}
