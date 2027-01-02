use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;
use tc::golem::{Core, Golem, Job, Side, Stack};
use tc::trees::Pos;

use super::{essentia, fish, hunt, liquid, use_item};

pub(super) const UNDEAD: &str = "minecraft:undead";
const HURT: &str = "minecraft:mob_attack";
const LOGS: &str = "minecraft:logs";
const CROPS_TAG: &str = "minecraft:crops";
const CROPS: [(&str, i32); 5] = [
    ("minecraft:wheat", 7),
    ("minecraft:carrots", 7),
    ("minecraft:potatoes", 7),
    ("minecraft:beetroots", 3),
    ("minecraft:nether_wart", 3),
];

pub(super) fn near(a: Pos, b: Pos, reach: i64) -> bool {
    let d2: i64 = (0..3)
        .map(|i| {
            let d = i64::from(a[i]) - i64::from(b[i]);
            d * d
        })
        .sum();
    d2 <= reach
}

fn top_age(game: &Game<'_>, id: &str) -> Option<i32> {
    if let Some((_, age)) = CROPS.iter().find(|(name, _)| *name == id) {
        return Some(*age);
    }
    let key = game.host.block_key(id)?;
    (game.host.block_in_tag(key, CROPS_TAG) == Some(true)).then_some(7)
}

pub(super) fn ripe(game: &Game<'_>, pos: Pos, id: &str) -> bool {
    let Some(top) = top_age(game, id) else {
        return false;
    };
    game.native_block_property(pos, "age")
        .and_then(|a| a.parse::<i32>().ok())
        == Some(top)
}

pub(super) fn is_log(game: &Game<'_>, id: &str) -> bool {
    game.host
        .block_key(id)
        .is_some_and(|key| game.host.block_in_tag(key, LOGS) == Some(true))
}

pub(super) fn carried_of(s: &Engine) -> Stack {
    Stack {
        id: s.item.clone(),
        count: s.count as i32,
        damage: s.damage,
        extra: s.extra.clone().unwrap_or_default(),
    }
}

pub(super) fn to_stack(game: &Game<'_>, stack: &ItemStack) -> Stack {
    carried_of(&game.stack(stack))
}

pub(super) fn engine_of(s: &Stack) -> Engine {
    Engine {
        item: s.id.clone(),
        count: s.count as u32,
        damage: s.damage,
        extra: (!s.extra.is_empty()).then(|| s.extra.clone()),
    }
}

fn same(a: &Stack, b: &Stack) -> bool {
    a.id == b.id && a.damage == b.damage && a.extra == b.extra
}

fn face(side: Side) -> Direction {
    match side {
        Side::Down => Direction::Down,
        Side::Up => Direction::Up,
        Side::North => Direction::North,
        Side::South => Direction::South,
        Side::West => Direction::West,
        Side::East => Direction::East,
    }
}

pub(super) fn face_of(golem: &Golem, at: Pos) -> Direction {
    let side = golem
        .markers
        .iter()
        .find(|m| m.pos == at)
        .map_or(Side::Up, |m| m.side);
    face(side)
}

pub(super) fn run(
    host: &mut dyn ServerHost,
    golem: &mut Golem,
    here: Pos,
    job: Job,
) -> Option<Pos> {
    let (at, reach) = match &job {
        Job::PickUp(at)
        | Job::Harvest(at)
        | Job::Fell(at)
        | Job::Attack(at)
        | Job::Drain(at)
        | Job::Fish(at) => (*at, 2),
        Job::Use(at) => (*at, 16),
        Job::PutInto(at) | Job::TakeFrom(at, _) => (*at, 25),
        _ => return None,
    };
    if !near(here, at, reach) {
        return Some(at);
    }
    let butcher = matches!(golem.core, Some(Core::Butcher));
    let essentia = matches!(golem.core, Some(Core::Essentia));
    let liquid = matches!(golem.core, Some(Core::Liquid));
    let mut game = Game::new(host)?;
    match job {
        Job::PickUp(at) => pick_up(&mut game, golem, at),
        Job::PutInto(at) if liquid => liquid::put(&mut game, golem, at),
        Job::PutInto(at) if essentia => essentia::put(&mut game, golem, at),
        Job::PutInto(at) => put_into(&mut game, golem, at),
        Job::TakeFrom(at, kind) => take_from(&mut game, golem, at, &kind),
        Job::Drain(at) if essentia => essentia::gather(&mut game, golem, at),
        Job::Drain(at) => liquid::gather(&mut game, golem, at),
        Job::Use(at) => use_item::click(&mut game, golem, at),
        Job::Fish(at) => fish::run(&mut game, golem, at),
        Job::Harvest(at) => harvest(&mut game, at),
        Job::Fell(at) => fell(&mut game, at),
        Job::Attack(at) if butcher => hunt::attack(&mut game, golem, at),
        Job::Attack(at) => attack(&mut game, golem, at),
        _ => {}
    }
    None
}

pub(super) fn room_for(golem: &Golem, add: &Stack) -> Option<i32> {
    let held = match golem.carried.as_ref() {
        None => 0,
        Some(s) if same(s, add) => s.count,
        Some(_) => return None,
    };
    let room = golem.carry_limit() - held;
    (room > 0).then(|| room.min(add.count))
}

pub(super) fn absorb(golem: &mut Golem, add: Stack) {
    match golem.carried.as_mut() {
        Some(held) => held.count += add.count,
        None => golem.carried = Some(add),
    }
}

fn pick_up(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let found = game
        .level
        .entities_in(
            &*game.host,
            at.map(f64::from),
            at.map(|v| f64::from(v) + 1.0),
        )
        .unwrap_or_default();
    for entity in found {
        let Some(item) = game.host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*game.host) else {
            continue;
        };
        let picked = to_stack(game, &stack);
        let Some(take) = room_for(golem, &picked) else {
            continue;
        };
        absorb(
            golem,
            Stack {
                count: take,
                ..picked.clone()
            },
        );
        entity.discard(game.host);
        let left = picked.count - take;
        if left > 0 {
            game.pop_resource(
                at,
                engine_of(&Stack {
                    count: left,
                    ..picked
                }),
            );
        }
        return;
    }
}

fn put_into(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let Some(carried) = golem.carried.clone() else {
        return;
    };
    let side = face_of(golem, at);
    let left = game.native_insert_item(at, side, engine_of(&carried));
    golem.carried = left.map(|s| carried_of(&s)).filter(|s| s.count > 0);
}

fn take_from(game: &mut Game<'_>, golem: &mut Golem, at: Pos, kind: &str) {
    let side = face_of(golem, at);
    let Some(views) = game.native_container_slots(at, side) else {
        return;
    };
    for view in views {
        let Some(found) = view.stack.as_ref().map(carried_of) else {
            continue;
        };
        if found.id != kind {
            continue;
        }
        let Some(take) = room_for(golem, &found) else {
            return;
        };
        let got = game.native_extract_item(at, side, view.slot, take as u32);
        if got > 0 {
            absorb(
                golem,
                Stack {
                    count: got as i32,
                    ..found
                },
            );
        }
        return;
    }
}

fn harvest(game: &mut Game<'_>, at: Pos) {
    let id = game.native_block(at);
    if !ripe(game, at, &id) {
        return;
    }
    let drops = game.block_drops(at);
    if game.native_set_block_property(at, "age", "0") {
        for drop in drops {
            game.pop_resource(at, drop);
        }
    }
}

fn fell(game: &mut Game<'_>, at: Pos) {
    let id = game.native_block(at);
    if !is_log(game, &id) {
        return;
    }
    let drops = game.block_drops(at);
    if game
        .level
        .destroy_block(game.host, at, false, None, false)
        .is_ok()
    {
        for drop in drops {
            game.pop_resource(at, drop);
        }
    }
}

fn attack(game: &mut Game<'_>, golem: &Golem, at: Pos) {
    let found = game
        .level
        .entities_in(
            &*game.host,
            at.map(f64::from),
            at.map(|v| f64::from(v) + 1.0),
        )
        .unwrap_or_default();
    for entity in found {
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        if living.player(&*game.host).is_some() {
            continue;
        }
        let kind = entity
            .kind(&*game.host)
            .map(|k| k.id(&*game.host))
            .unwrap_or_default();
        if game.host.entity_type_in_tag(&kind, UNDEAD) {
            entity.hurt(game.host, HURT, golem.attack_damage() as f32, None, None);
            return;
        }
    }
}
