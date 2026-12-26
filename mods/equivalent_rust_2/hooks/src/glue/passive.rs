//! The passive items on the engine: the stones feed and heal, the mind stone moves experience, the
//! watch slows the entities near its carrier and the band pulls the items near it. The talisman of
//! repair is not charged, so its pass is `talisman_tick`, called once a tick per player.

use ee2::condenser;
use ee2::passive::{self as rule, Dust};
use mod_api::*;
use rekkit_hooks::Game;

use super::charged::{self, Held, Tool};
use super::kit;

const TALISMAN: &str = "equivalent_rust_2:talisman_of_repair";
/// The main inventory's slots, as `charged` reads them.
const SLOTS: usize = 36;
/// The armour slots the talisman also mends.
const ARMOUR: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

/// The stones that heal: the body stone feeds, the soul stone heals, the life stone does both.
#[derive(Clone, Copy)]
pub enum Stone {
    Body,
    Soul,
    Life,
}

impl Stone {
    fn feeds(self) -> bool {
        matches!(self, Stone::Body | Stone::Life)
    }

    fn heals(self) -> bool {
        matches!(self, Stone::Soul | Stone::Life)
    }

    /// Right click and release: the heal sound, then two points of each part.
    pub fn right_click(self, game: &mut Game, held: &mut Held) {
        heal_sound(game);
        do_heal(game, held, self, 2.0);
    }
}

impl Tool for Stone {
    fn release(&self, game: &mut Game, held: &mut Held) {
        self.right_click(game, held);
    }

    fn active(&self, game: &mut Game, held: &mut Held) {
        if !rule::due(game.game_time()) {
            return;
        }
        if self.feeds() && food_low(game) {
            do_heal(game, held, *self, 1.0);
        }
        if self.heals() && health_low(game) {
            do_heal(game, held, *self, 1.0);
        }
    }
}

/// doHeal: the food part (if fed and the fuel burns), then the health part; each burns its fuel.
fn do_heal(game: &mut Game, held: &mut Held, stone: Stone, by: f32) {
    if stone.feeds() && food_low(game) && burn(game, held) {
        feed(game);
    }
    if stone.heals() && health_low(game) && burn(game, held) {
        heal(game, by);
        if matches!(stone, Stone::Life) {
            heal_sound(game);
        }
    }
}

/// Takes the fuel for one point, refilling it from the player's reagents when it is short.
fn burn(game: &mut Game, held: &mut Held) -> bool {
    while held.state.fuel_remaining < rule::FUEL_PER_HEAL {
        if !charged::consume_reagent(game, &mut held.state.fuel_remaining) {
            return false;
        }
    }
    held.state.fuel_remaining -= rule::FUEL_PER_HEAL;
    true
}

fn feed(game: &mut Game) {
    let Some(p) = player(game) else { return };
    let Some(food) = p.food(&*game.host) else {
        return;
    };
    let (level, saturation) = rule::fed(food.level, food.saturation);
    p.set_food_level(game.host, level);
    p.set_saturation(game.host, saturation);
}

fn heal(game: &mut Game, by: f32) {
    let Some(p) = player(game) else { return };
    let Some(living) = game.host.living(p.entity()) else {
        return;
    };
    let Some(health) = living.health(&*game.host) else {
        return;
    };
    living.set_health(game.host, rule::healed(health, by));
}

fn heal_sound(game: &mut Game) {
    let roll = f32::from(u16::try_from(kit::roll(game, 1000)).unwrap_or(0)) / 1000.0;
    let pitch = 1.0 / (roll * 0.4 + 0.8);
    if let Some(at) = game.feet() {
        kit::sound(game, at, "heal", 0.8, pitch);
    }
}

fn food_low(game: &Game) -> bool {
    let food = player(game).and_then(|p| p.food(&*game.host));
    food.is_some_and(|food| rule::feeds(food.level))
}

fn health_low(game: &Game) -> bool {
    health(game).is_some_and(rule::heals)
}

fn health(game: &Game) -> Option<f32> {
    game.host
        .living(player(game)?.entity())?
        .health(&*game.host)
}

fn player(game: &Game) -> Option<PlayerRef> {
    game.host.player(game.player()?)
}

/// The player's total experience points: the points of the levels below, and the progress into
/// this one. The total the engine keeps is not moved by a level change, so it is not read.
fn total_of(xp: PlayerExperience) -> i32 {
    let need = i16::try_from(rule::points_to_next(xp.level)).unwrap_or(i16::MAX);
    rule::total_at(xp.level) + (xp.progress * f32::from(need)).round() as i32
}

/// Writes the player's total: the level, then the points into it.
fn set_total(game: &mut Game, p: PlayerRef, total: i32) {
    let (level, points) = rule::split(total);
    p.set_experience_levels(game.host, level);
    p.set_experience_points(game.host, points);
}

/// The mind stone: its stored points are kept in the stack's fuel field, which it has no use for.
pub struct Mind;

impl Mind {
    /// Right click: the stored points go to the player up to the next level.
    pub fn right_click(&self, game: &mut Game, held: &mut Held) {
        let Some(p) = player(game) else { return };
        let Some(xp) = p.experience(&*game.host) else {
            return;
        };
        let (stored, total) = rule::give_level(held.state.fuel_remaining, total_of(xp));
        held.state.fuel_remaining = stored;
        set_total(game, p, total);
    }
}

impl Tool for Mind {
    fn active(&self, game: &mut Game, held: &mut Held) {
        let Some(p) = player(game) else { return };
        let Some(xp) = p.experience(&*game.host) else {
            return;
        };
        let Some((stored, total)) = rule::take_point(held.state.fuel_remaining, total_of(xp))
        else {
            return;
        };
        held.state.fuel_remaining = stored;
        set_total(game, p, total);
    }
}

/// The watch of flowing time: slows the entities near its carrier, sideways only. Its time change
/// is not here (the cycle is not read).
pub struct Watch;

impl Tool for Watch {
    fn passive(&self, game: &mut Game, held: &mut Held) {
        let divisor = rule::watch_factor(held.state.charge);
        let Some((_, _, found)) = around(game) else {
            return;
        };
        for entity in found {
            if game.host.item_entity(entity).is_some() {
                continue;
            }
            let Some(v) = entity.velocity(&*game.host) else {
                continue;
            };
            entity.set_velocity(game.host, [v[0] / divisor, v[1], v[2] / divisor]);
        }
    }
}

/// The black hole band: pulls the item entities near its carrier, loot balls included.
pub struct Band;

impl Tool for Band {
    fn active(&self, game: &mut Game, _held: &mut Held) {
        let Some((_, to, found)) = around(game) else {
            return;
        };
        for entity in found {
            if game.host.item_entity(entity).is_none() {
                continue;
            }
            let Some(bounds) = entity.bounding_box(&*game.host) else {
                continue;
            };
            let pull = condenser::pull(centre(bounds), to);
            if pull == [0.0; 3] {
                continue;
            }
            let Some(v) = entity.velocity(&*game.host) else {
                continue;
            };
            entity.set_velocity(game.host, std::array::from_fn(|i| v[i] + pull[i]));
        }
    }
}

/// The entities in the box around the player, the player left out, with the player's centre.
fn around(game: &Game) -> Option<(EntityRef, [f64; 3], Vec<EntityRef>)> {
    let me = player(game)?.entity();
    let to = centre(me.bounding_box(&*game.host)?);
    let min = to.map(|c| c - rule::RADIUS);
    let max = to.map(|c| c + rule::RADIUS);
    let found = game.level.entities_in(&*game.host, min, max)?;
    Some((me, to, found.into_iter().filter(|e| *e != me).collect()))
}

fn centre(bounds: [[f64; 3]; 2]) -> [f64; 3] {
    std::array::from_fn(|i| (bounds[0][i] + bounds[1][i]) / 2.0)
}

/// The talisman's pass, once a tick per player: while one is in the main inventory, each listed
/// damaged item in the inventory and the armour takes one repair, paid in one covalence dust.
pub fn talisman_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(base) = Game::new(host) else {
        return;
    };
    let mut game = base.with_player(player.uuid(), None);
    let carried =
        (0..SLOTS).any(|slot| game.slot(slot).is_some_and(|stack| stack.item == TALISMAN));
    if !carried {
        return;
    }
    for slot in 0..SLOTS {
        mend_slot(&mut game, slot);
    }
    mend_armour(&mut game, player);
}

fn mend_slot(game: &mut Game, slot: usize) {
    let Some(mut stack) = game.slot(slot) else {
        return;
    };
    let Some((value, dust)) = rule::repair_of(&stack.item) else {
        return;
    };
    let Some(damage) = rule::mend(stack.damage, value) else {
        return;
    };
    if !take_dust(game, dust) {
        return;
    }
    stack.damage = damage;
    game.set_slot(slot, Some(&stack));
}

fn mend_armour(game: &mut Game, player: PlayerRef) {
    let Some(living) = game.host.living(player.entity()) else {
        return;
    };
    for slot in ARMOUR {
        let Some(item) = living.equipment(&*game.host, slot) else {
            continue;
        };
        let mut stack = game.stack(&item);
        let Some((value, dust)) = rule::repair_of(&stack.item) else {
            continue;
        };
        let Some(damage) = rule::mend(stack.damage, value) else {
            continue;
        };
        if !take_dust(game, dust) {
            continue;
        }
        stack.damage = damage;
        if let Some(engine) = game.engine(&stack) {
            let _ = living.set_equipment(game.host, slot, Some(engine));
        }
    }
}

/// Takes one covalence dust out of the main inventory; false, with nothing taken, when there is none.
fn take_dust(game: &mut Game, dust: Dust) -> bool {
    for slot in 0..SLOTS {
        let Some(mut stack) = game.slot(slot) else {
            continue;
        };
        if stack.item != dust.id() {
            continue;
        }
        stack.count = stack.count.saturating_sub(1);
        let left = (stack.count > 0).then_some(&stack);
        game.set_slot(slot, left);
        return true;
    }
    false
}

/// The stones' right click in the air: the heal or the experience, on the main hand only.
pub fn register(r: &mut dyn Registrar) {
    for (id, right) in [
        ("equivalent_rust_2:body_stone", Right::Heal(Stone::Body)),
        ("equivalent_rust_2:soul_stone", Right::Heal(Stone::Soul)),
        ("equivalent_rust_2:life_stone", Right::Heal(Stone::Life)),
        ("equivalent_rust_2:mind_stone", Right::Mind),
    ] {
        let item = r.item_key(id);
        r.item_part(item, right);
    }
}

#[derive(Clone, Copy)]
enum Right {
    Heal(Stone),
    Mind,
}

#[mod_api::horizon_part]
impl ItemPart for Right {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut held = charged::state_of(&game, event.stack)?;
        match *self {
            Right::Heal(stone) => stone.right_click(&mut game, &mut held),
            Right::Mind => Mind.right_click(&mut game, &mut held),
        }
        let mut next = event.stack.clone();
        charged::save(&game, &mut next, &held);
        let copy = game.stack(&next);
        game.set_held(&copy);
        Some(InteractionResult::Success)
    }
}
