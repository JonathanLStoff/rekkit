use crate::eu_machine::roll;
use crate::{Game, Stack};
use mod_api::*;
use rekkit_core::eu::detonation::{Cell, Detonation, Impact, Point, Rubble, Surroundings};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::OnceLock;

const STACK_LIMIT: u32 = 64;

static BURST: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ordnance {
    pub strength: f32,
    pub salvage_rate: f32,
    pub damage_type: &'static str,
}

impl Ordnance {
    pub const OVERLOAD: Self = Self {
        strength: 2.5,
        salvage_rate: 0.75,
        damage_type: "minecraft:explosion",
    };
}

pub trait Responder {
    fn before_impact(&mut self, _game: &mut Game) {}

    fn claims(&mut self, _game: &mut Game, _cell: Cell, _block: &str) -> bool {
        false
    }
}

impl Responder for () {}

pub fn register_burst(registrar: &mut dyn Registrar) {
    BURST.get_or_init(|| registrar.particle_key("minecraft:explosion_emitter"));
}

pub fn overload(game: &mut Game, cell: Cell) {
    overload_as(game, cell, &Ordnance::OVERLOAD, &mut ());
}

pub fn overload_as(
    game: &mut Game,
    cell: Cell,
    ordnance: &Ordnance,
    responder: &mut impl Responder,
) {
    game.set_block(cell, "minecraft:air");
    detonate(game, center_of(cell), ordnance, responder);
}

pub fn center_of(cell: Cell) -> Point {
    cell.map(|axis| f64::from(axis) + 0.5)
}

pub fn detonate(
    game: &mut Game,
    epicenter: Point,
    ordnance: &Ordnance,
    responder: &mut impl Responder,
) {
    let detonation = Detonation {
        epicenter,
        strength: f64::from(ordnance.strength),
    };
    let (bystanders, positions) = bystanders(game, &detonation);
    let aftermath = detonation.resolve(&positions, &mut Blocks::of(game));
    responder.before_impact(game);
    announce(game, epicenter);
    for (entity, impact) in bystanders.into_iter().zip(aftermath.impacts) {
        strike(game, entity, impact, ordnance.damage_type);
    }
    clear_rubble(game, aftermath.crater, ordnance.salvage_rate, responder);
}

struct Blocks<'a, 'b> {
    game: &'a mut Game<'b>,
    resistances: HashMap<BlockState, Option<f32>>,
}

impl<'a, 'b> Blocks<'a, 'b> {
    fn of(game: &'a mut Game<'b>) -> Self {
        Self {
            game,
            resistances: HashMap::new(),
        }
    }
}

impl Surroundings for Blocks<'_, '_> {
    fn blast_resistance(&mut self, cell: Cell) -> Option<f32> {
        let host = &*self.game.host;
        let state = self.game.level.block_state(host, cell)?;
        *self.resistances.entry(state).or_insert_with(|| {
            let is_air = state.block().id(host).ends_with("air");
            let states = host.block_states();
            (!is_air)
                .then(|| states.explosion_resistance(state))
                .flatten()
        })
    }

    fn build_height(&self) -> Range<i32> {
        let (bottom, layers) = self.game.native_world_height();
        bottom..bottom + layers
    }

    fn chance(&mut self) -> f64 {
        const GRAIN: u32 = 1 << 24;
        f64::from(roll(self.game, GRAIN)) / f64::from(GRAIN)
    }
}

fn bystanders(game: &Game, detonation: &Detonation) -> (Vec<EntityRef>, Vec<Point>) {
    let radius = detonation.radius();
    let [low, high] = [-radius, radius].map(|by| detonation.epicenter.map(|axis| axis + by));
    game.level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default()
        .into_iter()
        .filter(|&entity| {
            game.host.living(entity).is_some() || game.host.item_entity(entity).is_some()
        })
        .filter_map(|entity| Some((entity, entity.position(&*game.host)?)))
        .unzip()
}

fn announce(game: &mut Game, epicenter: Point) {
    game.play_sound("minecraft:entity.generic.explode", epicenter, 4.0, 0.7);
    if let Some(&burst) = BURST.get() {
        let burst = ParticleOptions::simple(burst);
        game.level
            .send_particles(game.host, &burst, None, epicenter, [0.0; 3], 0.0, 1);
    }
}

fn strike(game: &mut Game, entity: EntityRef, impact: Impact, damage_type: &str) {
    if impact.damage <= 0 {
        return;
    }
    entity.hurt(game.host, damage_type, impact.damage as f32, None, None);
    if let Some(velocity) = entity.velocity(game.host) {
        let pushed = std::array::from_fn(|axis| velocity[axis] + impact.knockback[axis]);
        entity.set_velocity(game.host, pushed);
    }
}

fn clear_rubble(
    game: &mut Game,
    crater: Vec<Rubble>,
    salvage_rate: f32,
    responder: &mut impl Responder,
) {
    let mut salvage = Salvage::default();
    for Rubble { cell, salvageable } in crater {
        let block = game.native_block(cell);
        if responder.claims(game, cell, &block) {
            continue;
        }
        if salvageable {
            for mut stack in game.block_drops(cell) {
                stack.count = survivors(game, stack.count, salvage_rate);
                salvage.add(cell, stack);
            }
        }
        game.set_block(cell, "minecraft:air");
    }
    salvage.scatter(game);
}

fn survivors(game: &mut Game, count: u32, rate: f32) -> u32 {
    (0..count)
        .map(|_| u32::from((roll(game, 1000) as f32) < rate * 1000.0))
        .sum()
}

#[derive(Default)]
struct Salvage {
    piles: BTreeMap<(i32, i32), Vec<(Cell, Stack)>>,
}

impl Salvage {
    fn add(&mut self, cell: Cell, stack: Stack) {
        if stack.count == 0 {
            return;
        }
        let corner = (cell[0].div_euclid(2), cell[2].div_euclid(2));
        let piles = self.piles.entry(corner).or_default();
        let room = piles.iter_mut().find(|(_, pile)| {
            pile.item == stack.item
                && pile.damage == stack.damage
                && pile.extra == stack.extra
                && pile.count + stack.count <= STACK_LIMIT
        });
        match room {
            Some((_, pile)) => pile.count += stack.count,
            None => piles.push((cell, stack)),
        }
    }

    fn scatter(self, game: &mut Game) {
        for (cell, stack) in self.piles.into_values().flatten() {
            game.pop_resource(cell, stack);
        }
    }
}
