//! Industrial TNT, the nuke, dynamite and its remote (`BlockIC2Explosive`, `BlockDynamite`,
//! `ItemRemote`). What is lit is the game's own primed TNT, looking like our block; when its fuse
//! ends, the mod's explosion takes the place of the game's.

use super::{blast, items, kit, wrench};
use ic2::Direction;
use mod_api::*;
use rekkit_hooks::{Game, bridge, game};
use std::collections::HashMap;
use std::sync::Mutex;

const TNT: &str = "minecraft:tnt";
const ITNT: &str = "inrustrialcraft_2:industrial_tnt";
const NUKE: &str = "inrustrialcraft_2:nuke";
const STICK: &str = "inrustrialcraft_2:placed_dynamite";
const LINKED: &str = "inrustrialcraft_2:remote_dynamite";
const STICKY: &str = "inrustrialcraft_2:sticky";
/// What the remote remembers, as "x y z;x y z".
const COORDS: &str = "coords";
/// `EntityDynamite`: its fuse in the air, and once a block of it is lit.
const THROWN: i16 = 100;
const LIT: i16 = 5;

/// Explosives beside which something changed; only a tick may light them.
static CHECK: Mutex<Vec<(LevelDimension, [i32; 3])>> = Mutex::new(Vec::new());

struct Kind {
    id: &'static str,
    fuse: i16,
    charge: blast::Charge,
}

const KINDS: [Kind; 2] = [
    Kind {
        id: ITNT,
        fuse: 60,
        charge: blast::Charge {
            power: 5.5,
            drops: 0.9,
            damage: "minecraft:explosion",
        },
    },
    Kind {
        id: NUKE,
        fuse: 300,
        charge: blast::Charge {
            power: 35.0,
            drops: 0.05,
            damage: blast::NUKE,
        },
    },
];

fn kind(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.id == id)
}

pub fn register(r: &mut dyn Registrar) {
    for id in [ITNT, NUKE, STICK, LINKED] {
        let block = r.block_key(id);
        r.block_part(block, Explosive(id));
    }
    for (name, sticky) in [("dynamite", false), ("sticky_dynamite", true)] {
        let item = r.item_key(&format!("inrustrialcraft_2:{name}"));
        r.item_part(item, Dynamite { sticky });
    }
    let remote = r.item_key("inrustrialcraft_2:dynamite_o_mote");
    r.item_part(remote, Remote);
}

/// A lit one at `at`, which bears `tag`: the block it was, or the word for sticky dynamite.
fn summon(game: &mut Game, tag: &str, at: [f64; 3], motion: [f64; 3], fuse: i16, held: bool) {
    let list = |values: [f64; 3]| Tag::List(values.map(|v| Tag::Double(v.to_bits())).into());
    let mut state = Compound::default();
    let looks = kind(tag).map_or(STICK, |kind| kind.id);
    state.insert("Name".into(), Tag::String(looks.into()));
    let mut nbt = Compound::default();
    nbt.insert("block_state".into(), Tag::Compound(state));
    nbt.insert("fuse".into(), Tag::Short(fuse));
    nbt.insert("Motion".into(), list(motion));
    nbt.insert("NoGravity".into(), Tag::Byte(i8::from(held)));
    // Dynamite goes off as `PointExplosion`, which the game's own small blast does as well.
    nbt.insert("explosion_power".into(), Tag::Float(1.0_f32.to_bits()));
    nbt.insert("Tags".into(), Tag::List(vec![Tag::String(tag.into())]));
    let dimension = game.host.dimension();
    game.host.summon(dimension, TNT, at, nbt);
}

/// Lights the explosive at `pos` (`removeBlockByPlayer` with nobody).
fn light(game: &mut Game, pos: [i32; 3], fuse: Option<i16>) {
    let id = game.native_block(pos);
    let own = match kind(&id) {
        Some(kind) => kind.fuse,
        None if id == STICK || id == LINKED => LIT,
        None => return,
    };
    game.set_block(pos, "minecraft:air");
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let turn = f64::from(kit::roll(game, 628)) / 100.0;
    let hop = [-turn.sin() * 0.02, 0.2, -turn.cos() * 0.02];
    summon(game, &id, at, hop, fuse.unwrap_or(own), false);
    game.play_sound("minecraft:entity.tnt.primed", at, 1.0, 1.0);
}

/// What another blast sets off burns short.
pub fn caught(game: &mut Game, pos: [i32; 3], id: &str) -> bool {
    let fuse = match kind(id) {
        Some(kind) => {
            let whole = kind.fuse as u32;
            (kit::roll(game, whole / 4) + whole / 8) as i16
        }
        None if id == STICK || id == LINKED => LIT,
        None => return false,
    };
    light(game, pos, Some(fuse));
    true
}

struct Explosive(&'static str);

fn check(dimension: LevelDimension, pos: BlockPos) {
    if let Ok(mut check) = CHECK.lock() {
        check.push((dimension, [pos.x, pos.y, pos.z]));
    }
}

pub fn solid(game: &Game, pos: [i32; 3]) -> bool {
    let states = game.host.block_states();
    let state = game.level.block_state(&*game.host, pos);
    state.and_then(|state| states.is_solid_render(state)) == Some(true)
}

/// The block a stick of dynamite hangs on.
fn holder(game: &Game, pos: [i32; 3]) -> Option<[i32; 3]> {
    let facing = game.native_block_property(pos, "facing")?;
    let mut all = Direction::ALL.into_iter();
    let side = all.find(|&side| super::label(side) == facing)?;
    let [x, y, z] = game::face(side).normal();
    Some([pos[0] - x, pos[1] - y, pos[2] - z])
}

/// Lights what has power, and what lost the block it hung on.
pub fn tick(host: &mut dyn ServerHost) {
    let waiting = CHECK.lock().map(|mut check| std::mem::take(&mut *check));
    for (dimension, pos) in waiting.unwrap_or_default() {
        let Some(level) = host.level(dimension.key().id()) else {
            continue;
        };
        let mut game = Game::at(host, level);
        let fallen = holder(&game, pos).is_some_and(|at| !solid(&game, at));
        let powered = game.native_neighbor_signal(pos) > 0;
        // `BlockDynamite.a`: a stick that gets power primes with `c()`, fuse 40; one that lost its
        // hold primes with `k()`, fuse 5 (`light`'s own).
        let stick = matches!(game.native_block(pos).as_str(), STICK | LINKED);
        if powered || fallen {
            light(&mut game, pos, (stick && powered).then_some(40));
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Explosive {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        check(event.dimension, event.pos);
    }

    /// Not the rule of the flower a stick is made like: `tick` lights what lost its hold.
    fn can_survive(&self, _: &dyn LevelHost, _: &mut CanSurviveEvent) -> Option<bool> {
        Some(true)
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        check(event.dimension, event.pos);
        Flow::Continue
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        if let Some(mut game) = Game::new(host) {
            caught(&mut game, [event.pos.x, event.pos.y, event.pos.z], self.0);
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        // `BlockITNT` alone takes a lighter: a dynamite stick wants redstone or the remote.
        let takes_flint = matches!(self.0, ITNT | NUKE);
        if game.item_id(held.item()) != "minecraft:flint_and_steel" || !takes_flint {
            return None;
        }
        let mut game = game.with_player(event.click.player, Some(held));
        light(&mut game, event.click.pos, None);
        game.damage_held(1);
        Some(InteractionResult::Success)
    }
}

/// The blast of a lit one whose fuse ends in this tick. The game's own explosion does not say which
/// entity it comes from, and the entity is gone when it is told, so the mod's goes off here instead.
fn burst(host: &mut dyn ServerHost, entity: EntityRef, kind: &Kind) {
    let Some(center) = entity.position(&*host) else {
        return;
    };
    entity.discard(host);
    // `EntityIC2Explosive`'s place is its middle, half its height up.
    let center = [center[0], center[1] + 0.5, center[2]];
    let allowed = host.game_rule("minecraft:tnt_explodes");
    if matches!(allowed, Ok(GameRuleValue::Bool(false))) {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if kind.id == NUKE {
        game.play_sound("inrustrialcraft_2:tools.nuke_explosion", center, 4.0, 1.0);
    }
    blast::explode(&mut game, center, &kind.charge);
}

/// A lit one's tick: the mod's own blast when the fuse ends. `EntityStickyDynamite` stays where it
/// hits, and burns four times as fast there.
pub fn fly(host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) {
    if event.kind != TNT {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let tags = entity.tags(&*host).unwrap_or_default();
    let own = tags.iter().find_map(|tag| kind(tag));
    if own.is_none() && !tags.iter().any(|tag| tag == STICKY) {
        return;
    }
    let fuse = entity
        .nbt(host)
        .and_then(|nbt| match nbt.get(&"fuse".into()) {
            Some(Tag::Short(fuse)) => Some(*fuse),
            _ => None,
        });
    if let Some(own) = own {
        if fuse.is_some_and(|fuse| fuse <= 1) {
            burst(host, entity, own);
            event.cancelled = true;
        }
        return;
    }
    let (Some(at), Some(motion)) = (entity.position(&*host), entity.velocity(&*host)) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let ahead: [i32; 3] = std::array::from_fn(|i| (at[i] + motion[i]).floor() as i32);
    if solid(&game, ahead) {
        entity.discard(game.host);
        let left = fuse.unwrap_or(THROWN) / 4;
        summon(&mut game, STICK, at, [0.0; 3], left.max(1), true);
        event.cancelled = true;
    }
}

/// `EntityNuke`: a wrench takes the lit nuke away, for one use.
pub fn defuse(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != TNT {
        return None;
    }
    let held = event.stack?;
    let entity = host.entity(event.entity as u32)?;
    let tags = entity.tags(&*host)?;
    if !tags.iter().any(|tag| tag == NUKE) {
        return None;
    }
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(held));
    let id = game.item_id(held.item());
    if !wrench::is_wrench(&id) || !wrench::wear(&mut game, &id, 1) {
        return None;
    }
    entity.discard(game.host);
    Some(InteractionResult::Success)
}

struct Dynamite {
    sticky: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Dynamite {
    /// Plain dynamite goes on the face it is used on.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut sides = Direction::ALL.into_iter();
        let side = sides.find(|&side| game::face(side).normal() == event.face)?;
        let at = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        let free = game.native_block(at) == "minecraft:air" && side != Direction::Down;
        if self.sticky || !free || !solid(&game, event.pos) {
            return None;
        }
        game.set_block(at, STICK);
        game.native_set_block_property(at, "facing", super::label(side));
        game.consume_held();
        game.answer()
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        let [yaw, pitch] = game.look()?.map(|angle| f64::from(angle).to_radians());
        let entity = game.host.player(event.player)?.entity();
        let eye = entity.eye_position(&*game.host)?;
        let motion = [
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        game.consume_held();
        game.play_sound("minecraft:entity.arrow.shoot", eye, 0.5, 0.5);
        let tag = if self.sticky { STICKY } else { STICK };
        summon(&mut game, tag, eye, motion, THROWN, false);
        Some(InteractionResult::Success)
    }
}

/// `ItemRemote`.
struct Remote;

fn places(item: &ItemStack) -> Vec<[i32; 3]> {
    let data = bridge::custom_data(item);
    let text = data.get(COORDS).map_or("", String::as_str);
    let place = |part: &str| {
        let mut numbers = part.split(' ').map(|n| n.parse().ok());
        Some([numbers.next()??, numbers.next()??, numbers.next()??])
    };
    text.split(';').filter_map(place).collect()
}

fn remember(game: &mut Game, places: &[[i32; 3]]) {
    let text: Vec<_> = places
        .iter()
        .map(|[x, y, z]| format!("{x} {y} {z}"))
        .collect();
    let entry = HashMap::from([(COORDS.to_string(), text.join(";"))]);
    items::change_held(game, |item| bridge::set_custom_data(item, &entry, None));
}

#[mod_api::horizon_part]
impl ItemPart for Remote {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let pos = event.pos;
        let mut linked = places(event.stack);
        let id = game.native_block(pos);
        let to = if id == STICK {
            linked.push(pos);
            LINKED
        } else if id == LINKED {
            let Some(at) = linked.iter().position(|&place| place == pos) else {
                game.native_chat(
                    "This dynamite stick is not linked to this remote, cannot unlink.",
                );
                return game.answer();
            };
            linked.remove(at);
            STICK
        } else {
            return None;
        };
        let facing = game.native_block_property(pos, "facing");
        game.set_block(pos, to);
        if let Some(facing) = facing {
            game.native_set_block_property(pos, "facing", &facing);
        }
        remember(&mut game, &linked);
        game.answer()
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        for pos in places(event.stack) {
            if game.native_block(pos) == LINKED {
                light(&mut game, pos, None);
            }
        }
        remember(&mut game, &[]);
        if let Some(entity) = game.host.player(event.player).map(|player| player.entity())
            && let Some(at) = entity.position(&*game.host)
        {
            game.play_sound("inrustrialcraft_2:tools.dynamiteomote", at, 1.0, 1.0);
        }
        Some(InteractionResult::Success)
    }
}
