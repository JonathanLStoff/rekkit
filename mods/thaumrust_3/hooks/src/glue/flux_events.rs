//! Flux events in the world (`AuraManager#spawnMinorFluxEvent` and its two bigger sisters): lightning, effects,
//! growth, weather and the creatures that come.
//!
//! `aura::tick` takes one event off its queue, [`run`] does what it says and lets the node pay if it worked. An
//! event that cannot run is gone all the same, so that it never holds up those behind it.

use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aspects::aspect::Aspect;
use tc::aura::flux::{self, Action, EFFECT_CREATURES, FluxMob};
use tc::aura::node::AuraNode;

use super::aura::{self, DueEvent};
use super::entities::mobs::{firebat, is_dry, wisp, zombies};

const SUFFUSED: Message = Message {
    color: "dark_green",
    text: "The air around you suddenly becomes suffused with strange energies.",
};
const RAIN: Message = Message {
    color: "blue",
    text: "It begins to rain as flux disrupts the weather",
};
const THUNDER: Message = Message {
    color: "blue",
    text: "The sky tears with thunder as flux disrupts the weather.",
};
const FOUL: Message = Message {
    color: "dark_purple",
    text: "A nearby node spews forth something foul.",
};
/// How far off a giant's coming is told.
const FOUL_RANGE: f64 = 64.0;

/// How long a Firebat of an event is strong. The zombie's own time is in `zombies::spawn_angry`.
const STRENGTH_TICKS: u32 = 32_000;

/// Width and height, as in the original.
const WISP_SIZE: [f64; 2] = [0.9, 0.9];
const FIREBAT_SIZE: [f64; 2] = [0.5, 0.9];
const WITCH_SIZE: [f64; 2] = [0.6, 1.8];

/// A line in the chat, in italics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Message {
    color: &'static str,
    text: &'static str,
}

impl Message {
    fn text(self) -> Text {
        let mut style = TextStyle::default();
        style.color = Some(self.color.into());
        style.italic = Some(true);
        Text::literal(self.text).with_style(style)
    }
}

/// What the events ask of the level around a node.
trait World {
    type Creature: Copy;

    fn loaded(&self, block: [i32; 3]) -> bool;
    /// The living creatures, players too, that touch a box.
    fn creatures(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Self::Creature>;
    fn position(&self, creature: Self::Creature) -> Option<[f64; 3]>;
    fn sees_sky(&self, block: [i32; 3]) -> bool;
    fn strike(&mut self, at: [f64; 3]) -> bool;
    fn affect(&mut self, creature: Self::Creature, effect: &str, ticks: u32);
    /// Tells a creature something, if it is a player.
    fn tell(&mut self, creature: Self::Creature, message: Message);
    fn tell_all(&mut self, message: Message);
    /// The y of the surface block of a column: the ground, or the plant on it.
    fn surface(&self, x: i32, z: i32) -> Option<i32>;
    fn bone_meal(&mut self, block: [i32; 3]) -> bool;
    fn raining(&self) -> bool;
    fn start_rain(&mut self, ticks: i32, thunder: bool) -> bool;
    fn tell_near(&mut self, at: [f64; 3], range: f64, message: Message);
    /// The y above the highest block of a column, leaves and water too.
    fn top(&self, x: i32, z: i32) -> Option<i32>;
    fn air(&self, block: [i32; 3]) -> bool;
    fn peaceful(&self) -> bool;
    /// Whether a creature of this width and height fits with its feet here: no block, no liquid.
    fn fits(&self, at: [f64; 3], size: [f64; 2]) -> bool;
    /// The light of the sky, and the light there is at this hour.
    fn light(&self, block: [i32; 3]) -> Option<[i32; 2]>;
    fn spawn_wisp(&mut self, aspect: Aspect, at: [f64; 3]) -> bool;
    fn spawn_firebat(&mut self, at: [f64; 3]) -> Option<Self::Creature>;
    fn spawn_witch(&mut self, at: [f64; 3]) -> bool;
    /// These two look for themselves whether they fit; the angry one also finds the ground and is strong.
    fn spawn_angry(&mut self, at: [f64; 3]) -> bool;
    fn spawn_giant(&mut self, at: [f64; 3]) -> bool;
}

struct InGame<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
}

impl World for InGame<'_> {
    type Creature = EntityRef;

    fn loaded(&self, block: [i32; 3]) -> bool {
        self.level.is_loaded(&*self.host, block)
    }

    fn creatures(&self, min: [f64; 3], max: [f64; 3]) -> Vec<EntityRef> {
        let mut found = self
            .level
            .entities_in(&*self.host, min, max)
            .unwrap_or_default();
        // The engine counts armour stands as living; to the original they were none.
        found.retain(|&entity| {
            self.host.living(entity).is_some() && !self.is(entity, "minecraft:armor_stand")
        });
        found
    }

    fn position(&self, creature: EntityRef) -> Option<[f64; 3]> {
        creature.position(&*self.host)
    }

    fn sees_sky(&self, block: [i32; 3]) -> bool {
        self.level.can_see_sky(&*self.host, block) == Some(true)
    }

    fn strike(&mut self, at: [f64; 3]) -> bool {
        self.level.strike_lightning(self.host, at, false)
    }

    fn affect(&mut self, creature: EntityRef, effect: &str, ticks: u32) {
        if let (Some(living), Some(key)) =
            (self.host.living(creature), self.host.effect_key(effect))
        {
            let effect = ActiveEffect::new(key, ticks as i32, 0, false, true, true);
            living.add_effect(self.host, &effect);
        }
    }

    fn tell(&mut self, creature: EntityRef, message: Message) {
        if self.is(creature, "minecraft:player") {
            self.tell_players(message, |player| player.entity() == creature);
        }
    }

    fn tell_all(&mut self, message: Message) {
        self.tell_players(message, |_| true);
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        let dimension = self.host.dimension();
        let heights =
            self.host
                .surface_heights(dimension, &[(x, z)], Heightmap::MotionBlockingNoLeaves);
        let mut y = heights.ok()?.first().copied()?? - 1;
        // Up through what stands on the ground without being ground, as a crop on its field.
        while !self.is_air([x, y + 1, z])? {
            y += 1;
        }
        Some(y)
    }

    fn bone_meal(&mut self, block: [i32; 3]) -> bool {
        self.level.bone_meal(self.host, block)
    }

    fn raining(&self) -> bool {
        self.level.is_raining(&*self.host) != Some(false)
    }

    fn start_rain(&mut self, ticks: i32, thunder: bool) -> bool {
        self.level.set_weather(self.host, 0, ticks, true, thunder)
    }

    fn tell_near(&mut self, at: [f64; 3], range: f64, message: Message) {
        let mut near = self.level.online_players(&*self.host).unwrap_or_default();
        near.retain(|player| {
            let position = player.entity().position(&*self.host);
            position.is_some_and(|p| {
                let squares = (0..3).map(|i| (p[i] - at[i]).powi(2));
                squares.sum::<f64>() < range * range
            })
        });
        self.tell_players(message, |player| near.contains(&player));
    }

    fn top(&self, x: i32, z: i32) -> Option<i32> {
        let dimension = self.host.dimension();
        let heights = self
            .host
            .surface_heights(dimension, &[(x, z)], Heightmap::MotionBlocking);
        heights.ok()?.first().copied()?
    }

    fn air(&self, block: [i32; 3]) -> bool {
        self.is_air(block) == Some(true)
    }

    fn peaceful(&self) -> bool {
        self.level.difficulty(&*self.host) == Some("peaceful")
    }

    fn fits(&self, at: [f64; 3], [width, height]: [f64; 2]) -> bool {
        let half = width / 2.0;
        let min = [at[0] - half, at[1], at[2] - half];
        let max = [at[0] + half, at[1] + height, at[2] + half];
        let room = [min[0], min[1], min[2], max[0], max[1], max[2]];
        self.level.has_collisions(&*self.host, room) == Some(false)
            && is_dry(&*self.host, self.level, room)
    }

    fn light(&self, block: [i32; 3]) -> Option<[i32; 2]> {
        let of = |layer| self.level.brightness(&*self.host, layer, block);
        let (sky, lamp) = (of(LightLayer::Sky)?, of(LightLayer::Block)?);
        let darken = self.level.get_sky_darken(&*self.host).unwrap_or(0);
        Some([sky, lamp.max(sky - darken)])
    }

    fn spawn_wisp(&mut self, aspect: Aspect, at: [f64; 3]) -> bool {
        wisp::spawn_wisp(self.host, self.level, aspect, at).is_some()
    }

    fn spawn_firebat(&mut self, at: [f64; 3]) -> Option<EntityRef> {
        firebat::spawn_firebat(self.host, self.level, at, false, 0, None)
    }

    fn spawn_witch(&mut self, at: [f64; 3]) -> bool {
        let (kind, reason) = ("minecraft:witch", SpawnReason::Event);
        self.level.spawn_mob(self.host, kind, at, reason).is_some()
    }

    fn spawn_angry(&mut self, at: [f64; 3]) -> bool {
        zombies::spawn_angry(self.host, self.level, at)
    }

    fn spawn_giant(&mut self, at: [f64; 3]) -> bool {
        zombies::spawn_giant(self.host, self.level, at)
    }
}

impl InGame<'_> {
    fn is(&self, entity: EntityRef, kind: &str) -> bool {
        let found = entity.kind(&*self.host);
        found.is_some_and(|found| found.id(&*self.host) == kind)
    }

    /// None where there is no block to read, as above the top of the level.
    fn is_air(&self, block: [i32; 3]) -> Option<bool> {
        let id = self.level.block(&*self.host, block)?.id(&*self.host);
        let airs = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
        Some(airs.contains(&id.as_str()))
    }

    fn tell_players(&mut self, message: Message, to: impl Fn(PlayerRef) -> bool) {
        let players = self.level.online_players(&*self.host).unwrap_or_default();
        for player in players.into_iter().filter(|&player| to(player)) {
            if let Err(error) = player.tell(self.host, message.text()) {
                log::error!("a flux event's message was not sent: {error:?}");
            }
        }
    }
}

/// Runs the event whose turn it is, in the level the host is in. True if it worked, and then its node has paid.
pub fn run(host: &mut dyn ServerHost, due: DueEvent) -> bool {
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let Some(node) = aura::node(host, due.key) else {
        return false;
    };
    let seed = level.with_random(host, |random| random.next_int_bound(i32::MAX).ok());
    let mut rng = XorShift64::new(seed.flatten().map_or(1, |seed| seed as u64 + 1));
    let Some(action) = due.event.action(&mut rng) else {
        return false;
    };
    act(&mut InGame { host, level }, &node, action, &mut rng) && aura::pay(host, due)
}

/// Does what an event says; false if it did not work.
fn act(world: &mut impl World, node: &AuraNode, action: Action, rng: &mut XorShift64) -> bool {
    match action {
        Action::OnlyRemove => true,
        Action::Lightning => lightning(world, node),
        Action::Effect(effect) => affect(world, node, effect, rng),
        Action::Growth => grow(world, node, rng),
        Action::Rain => rain(world, node, RAIN, rng),
        Action::Thunderstorm => rain(world, node, THUNDER, rng),
        Action::Wisp(aspect) => {
            world.loaded(block(node.pos))
                && !world.peaceful()
                && world.fits(node.pos, WISP_SIZE)
                && world.spawn_wisp(aspect, node.pos)
        }
        Action::Mob(mob) => spawn(world, node, mob, rng),
    }
}

fn block(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// The creatures an event at a node can reach.
fn near<W: World>(world: &W, node: &AuraNode) -> Vec<W::Creature> {
    let reach = 1.0 + f64::from(node.base) / 4.0;
    world.creatures(node.pos.map(|c| c - reach), node.pos.map(|c| c + reach))
}

/// `spawnLightning`
fn lightning(world: &mut impl World, node: &AuraNode) -> bool {
    for creature in near(world, node) {
        if let Some(at) = world.position(creature)
            && world.loaded(block(at))
            && world.sees_sky(block(at))
        {
            return world.strike(at);
        }
    }
    false
}

/// `poisonCreature`
fn affect(world: &mut impl World, node: &AuraNode, effect: &str, rng: &mut XorShift64) -> bool {
    let mut creatures = near(world, node);
    let mut did = false;
    for _ in 0..EFFECT_CREATURES {
        if creatures.is_empty() {
            break;
        }
        let pick = rng.below(creatures.len() as u64) as usize;
        let creature = creatures[pick];
        if world
            .position(creature)
            .is_some_and(|at| world.loaded(block(at)))
        {
            world.affect(creature, effect, flux::effect_ticks(rng));
            world.tell(creature, SUFFUSED);
            did = true;
            creatures.remove(pick);
        }
    }
    did
}

/// `promoteGrowth`
fn grow(world: &mut impl World, node: &AuraNode, rng: &mut XorShift64) -> bool {
    // At least 1, which is no offset: the original failed at a base under 8.
    let spread = flux::growth_spread(node.base).max(1);
    let [x, y, z] = block(node.pos);
    let (x, z) = (x + flux::offset(rng, spread), z + flux::offset(rng, spread));
    if !world.loaded([x, y, z]) {
        return false;
    }
    let surface = world.surface(x, z);
    surface.is_some_and(|y| world.bone_meal([x, y, z]))
}

/// The weather of the moderate and the major event: rain of vanilla's own length. The major event only speaks of
/// thunder: it set the thunder's timer to 1, with which the game turned the thunder off again a tick later.
fn rain(world: &mut impl World, node: &AuraNode, message: Message, rng: &mut XorShift64) -> bool {
    if world.raining() || !world.loaded(block(node.pos)) {
        return false;
    }
    let started = world.start_rain(12_000 + rng.below(12_000) as i32, false);
    if started {
        world.tell_all(message);
    }
    started
}

/// `spawnGiant`, `spawnFire`, `spawnDeath`, `spawnEvil`
fn spawn(world: &mut impl World, node: &AuraNode, mob: FluxMob, rng: &mut XorShift64) -> bool {
    // At least 1, which is no offset: the original failed at a base under 12, and its queue with it.
    let spread = flux::mob_spread(node.base).max(1);
    let mut at = node.pos.map(|c| c + f64::from(flux::offset(rng, spread)));
    // First of all, as the ground of a chunk that is not there cannot be asked for.
    if !world.loaded(block(at)) {
        return false;
    }
    match mob {
        FluxMob::AngryZombie => world.spawn_angry(at),
        FluxMob::GiantAngryZombie => {
            let [x, _, z] = block(at);
            let Some(top) = world.top(x, z) else {
                return false;
            };
            at[1] = f64::from(top + 5);
            let came = world.spawn_giant(at);
            if came {
                world.tell_near(at, FOUL_RANGE, FOUL);
            }
            came
        }
        FluxMob::Firebat => {
            // The bat's own draw comes before the one of all monsters.
            if !may_come(world, at, FIREBAT_SIZE, &[7, 8], rng) {
                return false;
            }
            let Some(bat) = world.spawn_firebat(at) else {
                return false;
            };
            world.affect(bat, "minecraft:strength", STRENGTH_TICKS);
            true
        }
        FluxMob::Witch => {
            while at[1] > 10.0 && world.air(block([at[0], at[1] - 2.0, at[2]])) {
                at[1] -= 1.0;
            }
            at[1] += 0.5;
            may_come(world, at, WITCH_SIZE, &[8], rng) && world.spawn_witch(at)
        }
    }
}

/// The original's rule for a monster (`getCanSpawnHere`): not in peaceful, where it fits, and in the dark. The
/// light has to be at most a draw below each of `draws`.
fn may_come(
    world: &impl World,
    at: [f64; 3],
    size: [f64; 2],
    draws: &[u64],
    rng: &mut XorShift64,
) -> bool {
    let Some([sky, light]) = world.light(block(at)) else {
        return false;
    };
    !world.peaceful()
        && sky <= rng.below(32) as i32
        && draws.iter().all(|&draw| light <= rng.below(draw) as i32)
        && world.fits(at, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::aura::flux::{EventSize, FluxEvent};
    use tc::aura::node::{AuraNodes, NodeType};

    const POISON: Action = Action::Effect("minecraft:poison");

    /// A flat level with its surface at y 63. Creatures are indexes into `at`.
    #[derive(Default)]
    struct Flat {
        at: Vec<[f64; 3]>,
        /// A roof over the west half.
        roofed: bool,
        unloaded: bool,
        raining: bool,
        struck: Vec<[f64; 3]>,
        affected: Vec<(usize, String, u32)>,
        told: Vec<(usize, Message)>,
        told_all: Vec<Message>,
        grown: Vec<[i32; 3]>,
        weather: Vec<(i32, bool)>,
        told_near: Vec<([f64; 3], f64, Message)>,
        peaceful: bool,
        /// No creature fits anywhere.
        full: bool,
        light: [i32; 2],
        spawned: Vec<(Action, [f64; 3])>,
    }

    impl Flat {
        fn come(&mut self, what: Action, at: [f64; 3]) -> bool {
            self.spawned.push((what, at));
            true
        }
    }

    impl World for Flat {
        type Creature = usize;

        fn loaded(&self, _: [i32; 3]) -> bool {
            !self.unloaded
        }
        fn creatures(&self, min: [f64; 3], max: [f64; 3]) -> Vec<usize> {
            let inside = |at: [f64; 3]| (0..3).all(|i| min[i] < at[i] && at[i] < max[i]);
            (0..self.at.len()).filter(|&i| inside(self.at[i])).collect()
        }
        fn position(&self, creature: usize) -> Option<[f64; 3]> {
            Some(self.at[creature])
        }
        fn sees_sky(&self, block: [i32; 3]) -> bool {
            !self.roofed || block[0] >= 0
        }
        fn strike(&mut self, at: [f64; 3]) -> bool {
            self.struck.push(at);
            true
        }
        fn affect(&mut self, creature: usize, effect: &str, ticks: u32) {
            self.affected.push((creature, effect.into(), ticks));
        }
        fn tell(&mut self, creature: usize, message: Message) {
            self.told.push((creature, message));
        }
        fn tell_all(&mut self, message: Message) {
            self.told_all.push(message);
        }
        fn surface(&self, _: i32, _: i32) -> Option<i32> {
            Some(63)
        }
        fn bone_meal(&mut self, block: [i32; 3]) -> bool {
            self.grown.push(block);
            true
        }
        fn raining(&self) -> bool {
            self.raining
        }
        fn start_rain(&mut self, ticks: i32, thunder: bool) -> bool {
            self.weather.push((ticks, thunder));
            self.raining = true;
            true
        }
        fn tell_near(&mut self, at: [f64; 3], range: f64, message: Message) {
            self.told_near.push((at, range, message));
        }
        fn top(&self, _: i32, _: i32) -> Option<i32> {
            assert!(!self.unloaded);
            Some(64)
        }
        fn air(&self, block: [i32; 3]) -> bool {
            block[1] > 63
        }
        fn peaceful(&self) -> bool {
            self.peaceful
        }
        fn fits(&self, _: [f64; 3], _: [f64; 2]) -> bool {
            !self.full
        }
        fn light(&self, _: [i32; 3]) -> Option<[i32; 2]> {
            Some(self.light)
        }
        fn spawn_wisp(&mut self, aspect: Aspect, at: [f64; 3]) -> bool {
            self.come(Action::Wisp(aspect), at)
        }
        fn spawn_firebat(&mut self, at: [f64; 3]) -> Option<usize> {
            self.come(Action::Mob(FluxMob::Firebat), at);
            self.at.push(at);
            Some(self.at.len() - 1)
        }
        fn spawn_witch(&mut self, at: [f64; 3]) -> bool {
            self.come(Action::Mob(FluxMob::Witch), at)
        }
        fn spawn_angry(&mut self, at: [f64; 3]) -> bool {
            self.come(Action::Mob(FluxMob::AngryZombie), at)
        }
        fn spawn_giant(&mut self, at: [f64; 3]) -> bool {
            !self.full && self.come(Action::Mob(FluxMob::GiantAngryZombie), at)
        }
    }

    fn rng() -> XorShift64 {
        XorShift64::new(0x5EED_1234)
    }

    fn node(base: i32) -> AuraNode {
        let mut nodes = AuraNodes::new();
        let key = nodes.register(base, NodeType::Normal, [0.5, 64.5, 0.5]);
        nodes.get(key).unwrap().clone()
    }

    fn with_creatures(at: &[[f64; 3]]) -> Flat {
        Flat {
            at: at.to_vec(),
            ..Flat::default()
        }
    }

    /// Runs a minor event of this aspect, one that is not the one in three that makes a wisp.
    fn minor(world: &mut Flat, node: &AuraNode, aspect: Aspect, rng: &mut XorShift64) -> bool {
        let size = EventSize::Minor;
        loop {
            match (FluxEvent { aspect, size }).action(rng) {
                Some(Action::Wisp(_)) => {}
                Some(action) => return act(world, node, action, rng),
                None => return false,
            }
        }
    }

    #[test]
    fn at_a_base_of_5_an_effect_and_growth_run_and_so_does_the_event_after_each() {
        let (low, mut rng) = (node(5), rng());
        let mut world = with_creatures(&[[0.5, 64.0, 0.5]]);
        for aspect in [Aspect::Poison, Aspect::Crop, Aspect::Plant, Aspect::Cold] {
            assert!(minor(&mut world, &low, aspect, &mut rng), "{aspect:?}");
        }
        let affected = world.affected.iter();
        let effects: Vec<_> = affected.map(|(_, id, _)| id.as_str()).collect();
        assert_eq!(effects, ["minecraft:poison", "minecraft:slowness"]);
        assert_eq!(world.grown, [[0, 63, 0]; 2]);
    }

    #[test]
    fn an_effect_reaches_three_creatures_once_each_and_tells_them() {
        let mut world = with_creatures(&[[0.5, 64.0, 0.5]; 5]);
        assert!(act(&mut world, &node(12), POISON, &mut rng()));
        let mut reached: Vec<_> = world.affected.iter().map(|&(who, ..)| who).collect();
        let told: Vec<_> = reached.iter().map(|&who| (who, SUFFUSED)).collect();
        assert_eq!(world.told, told);
        reached.sort_unstable();
        reached.dedup();
        assert_eq!(reached.len(), 3);
        assert!(world.affected.iter().all(|(.., t)| (100..300).contains(t)));
    }

    #[test]
    fn events_reach_a_quarter_of_the_base_and_one_block() {
        // With a base of 12, 4 blocks from 0.5.
        let mut world = with_creatures(&[[4.6, 64.0, 0.5]]);
        assert!(!act(&mut world, &node(12), POISON, &mut rng()));
        assert!(!act(&mut world, &node(12), Action::Lightning, &mut rng()));
        world.at[0][0] = 4.4;
        assert!(act(&mut world, &node(12), POISON, &mut rng()));
        assert!(act(&mut world, &node(12), Action::Lightning, &mut rng()));
    }

    #[test]
    fn lightning_strikes_one_creature_and_only_under_the_sky() {
        let mut world = with_creatures(&[[-1.5, 64.0, 0.5], [1.5, 64.0, 0.5], [2.5, 64.0, 0.5]]);
        world.roofed = true;
        assert!(act(&mut world, &node(12), Action::Lightning, &mut rng()));
        assert_eq!(world.struck, [[1.5, 64.0, 0.5]]);
        world.at.truncate(1);
        assert!(!act(&mut world, &node(12), Action::Lightning, &mut rng()));
        assert_eq!(world.struck.len(), 1);
    }

    #[test]
    fn growth_stays_within_an_eighth_of_the_base() {
        let (mut world, mut rng) = (Flat::default(), rng());
        for _ in 0..500 {
            assert!(act(&mut world, &node(32), Action::Growth, &mut rng));
        }
        for axis in [0, 2] {
            let along = || world.grown.iter().map(|block| block[axis]);
            assert_eq!((along().min(), along().max()), (Some(-3), Some(3)));
        }
    }

    #[test]
    fn weather_starts_once_and_everyone_is_told() {
        for (action, message) in [(Action::Rain, RAIN), (Action::Thunderstorm, THUNDER)] {
            let mut world = Flat::default();
            assert!(act(&mut world, &node(12), action, &mut rng()));
            assert!(!act(&mut world, &node(12), action, &mut rng()));
            assert_eq!(world.told_all, [message]);
            assert_eq!(world.weather.len(), 1);
        }
    }

    #[test]
    fn both_weathers_are_rain_of_12000_to_23999_ticks_without_thunder() {
        let mut rng = rng();
        for action in [Action::Rain, Action::Thunderstorm] {
            let mut lengths = Vec::new();
            for _ in 0..2_000 {
                let mut world = Flat::default();
                assert!(act(&mut world, &node(12), action, &mut rng));
                let [(ticks, thunder)] = world.weather[..] else {
                    panic!("{:?}", world.weather);
                };
                assert!(!thunder);
                assert!((12_000..24_000).contains(&ticks), "{ticks}");
                lengths.push(ticks);
            }
            assert!(lengths.iter().any(|ticks| *ticks < 12_200));
            assert!(lengths.iter().any(|ticks| *ticks > 23_800));
        }
    }

    #[test]
    fn nothing_works_in_an_unloaded_chunk_except_pure_flux() {
        let mut world = with_creatures(&[[0.5, 64.0, 0.5]]);
        world.unloaded = true;
        for action in [
            POISON,
            Action::Lightning,
            Action::Growth,
            Action::Rain,
            Action::Thunderstorm,
        ] {
            let worked = act(&mut world, &node(12), action, &mut rng());
            assert!(!worked, "{action:?}");
        }
        assert!(act(&mut world, &node(12), Action::OnlyRemove, &mut rng()));
    }

    const MOBS: [FluxMob; 4] = [
        FluxMob::AngryZombie,
        FluxMob::GiantAngryZombie,
        FluxMob::Firebat,
        FluxMob::Witch,
    ];

    #[test]
    fn at_a_low_base_every_mob_comes_right_at_the_node_and_the_event_after_it_runs() {
        for base in [0, 4, 5, 11] {
            for mob in MOBS {
                let (mut world, mut rng) = (Flat::default(), rng());
                assert!(act(&mut world, &node(base), Action::Mob(mob), &mut rng));
                let (what, at) = world.spawned[0];
                assert_eq!(what, Action::Mob(mob));
                assert_eq!((at[0], at[2]), (0.5, 0.5), "{mob:?} at {base}");
                assert!(act(&mut world, &node(base), Action::Growth, &mut rng));
            }
        }
    }

    #[test]
    fn mobs_come_within_a_twelfth_of_the_base() {
        for mob in MOBS {
            let (mut world, mut rng) = (Flat::default(), rng());
            for _ in 0..500 {
                assert!(act(&mut world, &node(48), Action::Mob(mob), &mut rng));
            }
            for axis in [0, 2] {
                let off = || world.spawned.iter().map(|(_, at)| (at[axis] - 0.5) as i32);
                assert_eq!((off().min(), off().max()), (Some(-3), Some(3)), "{mob:?}");
            }
        }
    }

    #[test]
    fn only_the_firebat_is_made_strong_here_and_only_the_giant_is_told_of() {
        for mob in MOBS {
            let mut world = Flat::default();
            assert!(act(&mut world, &node(12), Action::Mob(mob), &mut rng()));
            let strong = [(0, "minecraft:strength".to_string(), 32_000)];
            let giant = [([0.5, 69.0, 0.5], 64.0, FOUL)];
            let is = |other| usize::from(mob == other);
            assert_eq!(world.affected, strong[..is(FluxMob::Firebat)]);
            assert_eq!(world.told_near, giant[..is(FluxMob::GiantAngryZombie)]);
        }
        // One that does not come is not told of either.
        let giant = Action::Mob(FluxMob::GiantAngryZombie);
        let mut world = Flat {
            full: true,
            ..Flat::default()
        };
        assert!(!act(&mut world, &node(12), giant, &mut rng()));
        assert!(world.told_near.is_empty());
    }

    #[test]
    fn a_witch_comes_down_to_the_ground() {
        let mut high = node(12);
        high.pos[1] = 90.5;
        let mut world = Flat::default();
        let witch = Action::Mob(FluxMob::Witch);
        assert!(act(&mut world, &high, witch, &mut rng()));
        // The block two under 65.5 is the first that is no air.
        assert_eq!(world.spawned, [(witch, [0.5, 66.0, 0.5])]);
    }

    #[test]
    fn a_wisp_comes_at_the_node_in_any_light() {
        let wisp = Action::Wisp(Aspect::Cold);
        let mut world = Flat {
            light: [15, 15],
            ..Flat::default()
        };
        assert!(act(&mut world, &node(48), wisp, &mut rng()));
        assert_eq!(world.spawned, [(wisp, [0.5, 64.5, 0.5])]);
    }

    #[test]
    fn nothing_comes_in_peaceful_where_it_does_not_fit_or_unloaded() {
        let checked_here = [
            Action::Wisp(Aspect::Cold),
            Action::Mob(FluxMob::Firebat),
            Action::Mob(FluxMob::Witch),
        ];
        let world = |peaceful, full, unloaded| Flat {
            peaceful,
            full,
            unloaded,
            ..Flat::default()
        };
        for mut world in [world(true, false, false), world(false, true, false)] {
            for action in checked_here {
                assert!(!act(&mut world, &node(12), action, &mut rng()));
            }
            assert!(world.spawned.is_empty());
        }
        let mut world = world(false, false, true);
        for action in MOBS.map(Action::Mob).into_iter().chain(checked_here) {
            assert!(!act(&mut world, &node(12), action, &mut rng()));
        }
        assert!(world.spawned.is_empty());
    }

    #[test]
    fn a_firebat_and_a_witch_want_the_dark() {
        // How often one comes in this light of the sky and at this hour.
        let share = |mob, light| {
            let mut world = Flat {
                light,
                ..Flat::default()
            };
            let mut rng = rng();
            for _ in 0..8000 {
                act(&mut world, &node(12), Action::Mob(mob), &mut rng);
            }
            world.spawned.len() as f64 / 8000.0
        };
        // Under the open sky 17 of 32 draws will do, and for a light of 4 half of 8 and 3 of the bat's 7.
        let witch = 17.0 / 32.0 / 2.0;
        for (mob, chance) in [
            (FluxMob::Witch, witch),
            (FluxMob::Firebat, witch * 3.0 / 7.0),
        ] {
            assert_eq!(share(mob, [0, 0]), 1.0);
            assert_eq!(share(mob, [0, 8]), 0.0);
            let share = share(mob, [15, 4]);
            assert!((share - chance).abs() < 0.03, "{mob:?}: {share}");
        }
    }

    #[test]
    fn the_messages_have_the_originals_look() {
        for (message, color) in [
            (SUFFUSED, "dark_green"),
            (RAIN, "blue"),
            (THUNDER, "blue"),
            (FOUL, "dark_purple"),
        ] {
            let text = message.text();
            assert_eq!(text.style.color.as_deref(), Some(color));
            assert_eq!(text.style.italic, Some(true));
        }
    }
}
