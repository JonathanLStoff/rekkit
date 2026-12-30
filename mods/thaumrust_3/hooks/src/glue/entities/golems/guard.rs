//! The iron guardian's fight: whom it attacks, how it strikes back, its blows, and the Visor's credit.
//!
//! The tick chooses the target and deals the blows; the goal only walks and looks, as it cannot write the
//! world. What the two tell each other is in [`FIGHTS`]. [`target`] is for a second way to attack.
//!
//! As in the original, the guardian turns on whoever hurt it but only fights one its switches allow: hit by
//! its owner, it stands and watches while the owner is near.

use super::body;
use super::render::{self, Motion};
use crate::glue::entities::credit::count_as_a_players;
use mod_api::*;
use rekkit_core::grid::BlockPos;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::golems::state::{Accessory, GolemKind, GolemState, TargetSwitch, Targets};

/// Every how many ticks it looks for a target.
const CHOOSE: u32 = 3;
/// How far above and below its box it looks.
const LOOK_UP: f64 = 4.0;
/// It forgets who hurt it beyond this, squared.
const GRUDGE_SQ: f64 = 256.0;
const BLOW_TICKS: u32 = 20;

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(&body::entity_id(GolemKind::IronGuardian), Guard);
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if body::kind_of(event.kind) == Some(GolemKind::IronGuardian) {
        fights().remove(&event.entity);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fight {
    age: u32,
    /// Whom it has its eye on.
    target: Option<u32>,
    /// The target hurt it, so it is kept until dead or far away.
    grudge: bool,
    /// The target, if it may be attacked.
    aim: Option<u32>,
    /// Whom its goal is after, which stays the same while others come nearer.
    foe: Option<u32>,
    /// Ticks until the next blow.
    wait: u32,
}

static FIGHTS: Mutex<BTreeMap<u32, Fight>> = Mutex::new(BTreeMap::new());

fn fights() -> MutexGuard<'static, BTreeMap<u32, Fight>> {
    FIGHTS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn fight(id: u32) -> Fight {
    fights().get(&id).copied().unwrap_or_default()
}

/// Whom the guardian may attack now, as a goal may ask.
pub fn target(guardian: EntityRef) -> Option<u32> {
    fight(guardian.id()).aim
}

// Who is a target.

/// What a living entity is to the guardian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Creature {
    Owner,
    Player,
    Creeper,
    Hostile,
    Animal,
    /// Tamed animals, golems, villagers, bats.
    Spared,
}

fn is_valid(creature: Creature, targets: Targets) -> bool {
    match creature {
        Creature::Owner | Creature::Spared => false,
        Creature::Player => targets.has(TargetSwitch::Players),
        Creature::Creeper => targets.has(TargetSwitch::Creepers),
        Creature::Hostile => targets.has(TargetSwitch::Hostiles),
        Creature::Animal => targets.has(TargetSwitch::Animals),
    }
}

fn creature(kind: &str, category: Option<MobCategory>, tamed: bool) -> Creature {
    if body::kind_of(kind).is_some() {
        return Creature::Spared;
    }
    match kind {
        "minecraft:creeper" => return Creature::Creeper,
        "minecraft:wandering_trader" => return Creature::Spared,
        _ => {}
    }
    match category {
        Some(MobCategory::Monster) => Creature::Hostile,
        Some(
            MobCategory::Creature
            | MobCategory::WaterCreature
            | MobCategory::WaterAmbient
            | MobCategory::UndergroundWaterCreature
            | MobCategory::Axolotls,
        ) if !tamed => Creature::Animal,
        _ => Creature::Spared,
    }
}

fn what_is(host: &dyn Host, golem: &GolemState, entity: EntityRef) -> Option<Creature> {
    let living = host.living(entity)?;
    if living.player(host).is_some() {
        let own = entity.name(host).is_some_and(|name| name == golem.owner);
        return Some(if own {
            Creature::Owner
        } else {
            Creature::Player
        });
    }
    let kind = entity.kind(host)?;
    let tamed = living.is_tamed(host) == Some(true);
    Some(creature(&kind.id(host), kind.category(host), tamed))
}

/// Within its range of home, by whole blocks.
fn near_home(at: [f64; 3], home: BlockPos, range: f32) -> bool {
    let away = [
        at[0].floor() - f64::from(home.0),
        at[1].floor() - f64::from(home.1),
        at[2].floor() - f64::from(home.2),
    ];
    away.iter().map(|d| d * d).sum::<f64>() < f64::from(range).powi(2)
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

// Choosing.

/// One who hurt it lately and is in its range; a creative player and one it cannot see too.
fn who_hurt_it(host: &dyn Host, golem: &GolemState, own: LivingRef) -> Option<EntityRef> {
    let by = own.last_attacker(host)?;
    let at = by.position(host)?;
    let fits = by.id() != own.entity().id()
        && host.living(by).is_some()
        && by.is_alive(host) == Some(true)
        && near_home(at, golem.home, golem.range());
    fits.then_some(by)
}

/// The nearest it may attack and can see.
fn nearest(host: &dyn Host, golem: &GolemState, own: LivingRef, at: [f64; 3]) -> Option<EntityRef> {
    let me = own.entity();
    let range = golem.range();
    let [mut min, mut max] = me.bounding_box(host)?;
    for (axis, by) in [f64::from(range), LOOK_UP, f64::from(range)]
        .into_iter()
        .enumerate()
    {
        min[axis] -= by;
        max[axis] += by;
    }
    let mut around: Vec<(f64, EntityRef)> = me
        .level(host)?
        .entities_in(host, min, max)?
        .into_iter()
        .filter(|entity| entity.id() != me.id() && entity.is_alive(host) == Some(true))
        .filter_map(|entity| {
            let there = entity.position(host)?;
            let fits = near_home(there, golem.home, range)
                && is_valid(what_is(host, golem, entity)?, golem.targets())
                && !cannot_be_hurt(host, entity);
            fits.then(|| (distance_sq(at, there), entity))
        })
        .collect();
    around.sort_by(|a, b| a.0.total_cmp(&b.0));
    around
        .into_iter()
        .map(|(_, entity)| entity)
        .find(|entity| own.has_line_of_sight(host, *entity) == Some(true))
}

/// A player in creative or spectator mode.
fn cannot_be_hurt(host: &dyn Host, entity: EntityRef) -> bool {
    host.living(entity)
        .and_then(|living| living.player(host))
        .is_some_and(|player| {
            player.is_spectator(host) == Some(true)
                || player
                    .abilities(host)
                    .is_some_and(|abilities| abilities.invulnerable)
        })
}

fn choose(
    host: &dyn Host,
    golem: &GolemState,
    own: LivingRef,
    at: [f64; 3],
    now: &mut Fight,
) -> Option<EntityRef> {
    let kept = now.target.filter(|_| now.grudge).and_then(|id| {
        let entity = host.entity(id)?;
        let near = distance_sq(at, entity.position(host)?) <= GRUDGE_SQ;
        (near && entity.is_alive(host) == Some(true)).then_some(entity)
    });
    if kept.is_some() {
        return kept;
    }
    let attacker = who_hurt_it(host, golem, own);
    now.grudge = attacker.is_some();
    attacker.or_else(|| nearest(host, golem, own, at))
}

// The blow.

/// How near the target must be, from feet to feet: twice its longer side and a quarter.
fn reach(width: f64, height: f64) -> f64 {
    width.max(height) * 2.0 + 0.25
}

/// The damage of a blow; the effects are given by their level, from 0.
fn blow_damage(melee: u32, strength: Option<u32>, weakness: Option<u32>) -> f32 {
    let of = |per: i64, level: Option<u32>| level.map_or(0, |level| per << level.min(30));
    let damage = i64::from(melee) + of(3, strength) - of(2, weakness);
    damage.max(0) as f32
}

fn effect_level(host: &dyn Host, living: LivingRef, id: &str) -> Option<u32> {
    let effect = living.effect(host, host.effect_key(id)?)?;
    u32::try_from(effect.amplifier).ok()
}

fn in_reach(host: &dyn Host, at: [f64; 3], foe: EntityRef) -> Option<bool> {
    let [min, max] = foe.bounding_box(host)?;
    let there = foe.position(host)?;
    let reach = reach(max[0] - min[0], max[1] - min[1]);
    Some(distance_sq(at, [there[0], min[1], there[2]]) <= reach * reach)
}

fn strike(host: &mut dyn ServerHost, golem: &GolemState, own: LivingRef, foe: EntityRef) {
    let me = own.entity();
    let damage = blow_damage(
        golem.melee_damage(),
        effect_level(host, own, "minecraft:strength"),
        effect_level(host, own, "minecraft:weakness"),
    );
    render::start(host, me, Motion::Act);
    if golem.accessories.has(Accessory::Visor) {
        let owner = owner(host, golem, foe);
        count_as_a_players(host, foe, owner);
    }
    if foe
        .hurt(host, "minecraft:mob_attack", damage, Some(me), Some(me))
        .is_none()
    {
        log::warn!("an iron guardian's target was gone before the blow");
    }
}

/// The golem's owner, if online in the foe's level.
fn owner(host: &dyn ServerHost, golem: &GolemState, foe: EntityRef) -> Option<PlayerRef> {
    let players = foe.level(host)?.online_players(host)?;
    players.into_iter().find(|player| {
        let name = player.entity().name(host);
        name.is_some_and(|name| name == golem.owner)
    })
}

// Each tick.

struct Guard;

#[mod_api::horizon_part]
impl EntityPart for Guard {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(3, Attack::default());
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(golem), Some(own), Some(at)) = (
        body::state(host, entity),
        host.living(entity),
        entity.position(host),
    ) else {
        return;
    };
    let paused = host.mob(entity).and_then(|mob| mob.ai_paused(host));
    if entity.is_alive(host) != Some(true) || paused == Some(true) {
        return;
    }
    let mut now = fight(entity.id());
    if now.age.is_multiple_of(CHOOSE) {
        let target = choose(host, &golem, own, at, &mut now);
        now.target = target.map(|target| target.id());
        now.aim = target
            .filter(|target| {
                what_is(host, &golem, *target).is_some_and(|c| is_valid(c, golem.targets()))
            })
            .map(|target| target.id());
    }
    now.age = now.age.wrapping_add(1);

    // The foe is fought until dead or out of range, or until there is no target left.
    let foe = now.foe.filter(|_| now.target.is_some()).and_then(|id| {
        let foe = host.entity(id)?;
        let there = foe.position(host)?;
        let goes_on =
            foe.is_alive(host) == Some(true) && near_home(there, golem.home, golem.range());
        goes_on.then_some(foe)
    });
    now.foe = foe.map(|foe| foe.id());
    let mut strikes = None;
    if let Some(foe) = foe {
        now.wait = now.wait.saturating_sub(1);
        if now.wait == 0 && in_reach(host, at, foe) == Some(true) {
            now.wait = BLOW_TICKS;
            strikes = Some(foe);
        }
    }
    // Noted first: the blow may end in hooks that ask, or in the guardian's own death.
    fights().insert(entity.id(), now);
    if let Some(foe) = strikes {
        strike(host, &golem, own, foe);
    }
}

// The walk.

/// Goes after the target the tick chose.
#[derive(Default)]
struct Attack {
    /// Ticks until it asks for the way again.
    ask: i32,
}

fn set_foe(guardian: EntityRef, foe: Option<u32>) {
    if let Some(fight) = fights().get_mut(&guardian.id()) {
        fight.foe = foe;
    }
}

impl Goal for Attack {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let there = target(cx.mob().entity())
            .and_then(|id| cx.host().entity(id))
            .and_then(|target| target.position(cx.host()));
        there.is_some_and(|there| cx.move_to(there, 1.0))
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        fight(cx.mob().entity().id()).foe.is_some()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        let me = cx.mob().entity();
        set_foe(me, target(me));
        self.ask = 0;
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let me = cx.mob().entity();
        let Some(foe) = fight(me.id()).foe.and_then(|id| cx.host().entity(id)) else {
            return;
        };
        if let Some(eyes) = foe.eye_position(cx.host()) {
            cx.look_at(eyes);
        }
        let own = cx.host().living(me);
        let sees = own.and_then(|own| own.has_line_of_sight(cx.host(), foe)) == Some(true);
        if !sees {
            return;
        }
        self.ask -= 1;
        if self.ask <= 0 {
            self.ask = 4 + cx.random().next_int_bound(7).unwrap_or(0);
            if let Some(there) = foe.position(cx.host()) {
                cx.move_to(there, 1.0);
            }
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        set_foe(cx.mob().entity(), None);
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_attack"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: [Creature; 6] = [
        Creature::Owner,
        Creature::Player,
        Creature::Creeper,
        Creature::Hostile,
        Creature::Animal,
        Creature::Spared,
    ];

    fn attacked(bits: u8) -> Vec<Creature> {
        let targets = Targets::from_bits(bits);
        EVERY
            .into_iter()
            .filter(|creature| is_valid(*creature, targets))
            .collect()
    }

    #[test]
    fn each_switch_allows_its_own_kind_and_none_the_owner() {
        assert_eq!(attacked(0), []);
        assert_eq!(attacked(1), [Creature::Hostile]);
        assert_eq!(attacked(2), [Creature::Animal]);
        assert_eq!(attacked(4), [Creature::Player]);
        assert_eq!(attacked(8), [Creature::Creeper]);
        assert_eq!(
            attacked(15),
            [
                Creature::Player,
                Creature::Creeper,
                Creature::Hostile,
                Creature::Animal
            ]
        );
    }

    #[test]
    fn creatures_are_told_apart() {
        let monster = Some(MobCategory::Monster);
        let animal = Some(MobCategory::Creature);
        let tell = |kind, category| creature(kind, category, false);
        assert_eq!(tell("minecraft:husk", monster), Creature::Hostile);
        assert_eq!(tell("minecraft:creeper", monster), Creature::Creeper);
        assert_eq!(tell("minecraft:cow", animal), Creature::Animal);
        let squid = Some(MobCategory::WaterCreature);
        assert_eq!(tell("minecraft:squid", squid), Creature::Animal);
        assert_eq!(
            creature("minecraft:wolf", animal, true),
            Creature::Spared,
            "a tamed one"
        );
        let misc = Some(MobCategory::Misc);
        for spared in ["minecraft:iron_golem", "minecraft:villager"] {
            assert_eq!(tell(spared, misc), Creature::Spared);
        }
        let bat = Some(MobCategory::Ambient);
        assert_eq!(tell("minecraft:bat", bat), Creature::Spared);
        // Our golems are zombies to the engine.
        for kind in GolemKind::ALL {
            let golem = creature(&body::entity_id(kind), monster, false);
            assert_eq!(golem, Creature::Spared);
        }
    }

    #[test]
    fn effects_change_the_blow_as_the_original_counts_them() {
        assert_eq!(blow_damage(4, None, None), 4.0);
        assert_eq!(blow_damage(6, Some(0), None), 9.0);
        assert_eq!(blow_damage(4, Some(1), None), 10.0);
        assert_eq!(blow_damage(4, None, Some(0)), 2.0);
        assert_eq!(blow_damage(4, None, Some(3)), 0.0, "never below none");
    }

    #[test]
    fn it_reaches_twice_the_targets_longer_side() {
        assert!((reach(0.6, 1.8) - 3.85).abs() < 1e-9);
        assert!((reach(1.4, 0.9) - 3.05).abs() < 1e-9);
    }

    #[test]
    fn it_fights_only_within_its_range_of_home() {
        let home = BlockPos::new(0, 64, 0);
        assert!(near_home([15.9, 64.0, 0.5], home, 16.0));
        assert!(!near_home([16.0, 64.0, 0.5], home, 16.0));
        assert!(near_home([16.0, 64.0, 0.5], home, 24.0));
    }

    #[test]
    fn the_goal_has_a_name_the_body_keeps() {
        assert!(Attack::default().name().starts_with("golem_"));
    }
}
