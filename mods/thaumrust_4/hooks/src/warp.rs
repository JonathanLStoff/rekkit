use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::*;
use rekkit_hooks::{Game, Stack};
use tc::save::Knowledge;
use tc::trees::Dice;
use tc::warp::{self, Event, PERIOD, PRIMALS};

use crate::creature;
use crate::effects;
use crate::gear;
use crate::knowledge::{self, Rolls};

static TIMERS: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

const GEAR: [(&str, i32); 8] = [
    ("thaumrust_4:void_metal_helmet", 1),
    ("thaumrust_4:void_metal_chestplate", 1),
    ("thaumrust_4:void_metal_leggings", 1),
    ("thaumrust_4:void_metal_boots", 1),
    ("thaumrust_4:void_robe_hood", 2),
    ("thaumrust_4:void_robe_robe", 2),
    ("thaumrust_4:void_robe_leggings", 2),
    ("thaumrust_4:crimson_blade", 2),
];

const TIERS: [(u8, i32, &str, i32); 3] = [
    (1, 10, "BATHSALTS", 0),
    (2, 25, "ELDRITCHMINOR", 10),
    (4, 50, "ELDRITCHMAJOR", 20),
];

fn gear_warp(host: &mut dyn ServerHost, player: u128) -> i32 {
    let mut stacks: Vec<Stack> = gear::worn(&*host, player);
    if let Some(mut game) = Game::new(host).map(|g| g.with_player(player, None)) {
        stacks.extend(game.main_hand());
        stacks.extend((36..=40).filter_map(|slot| game.slot(slot)));
    }
    stacks
        .iter()
        .filter_map(|s| GEAR.iter().find(|(id, _)| s.item == *id).map(|(_, w)| *w))
        .sum()
}

pub fn grant(know: &mut Knowledge, value: i32) {
    tc::warp::from_research(&mut know.warp, value);
    tiers(know, &mut Rolls);
}

fn tiers(know: &mut Knowledge, dice: &mut Rolls) {
    let actual = warp::actual(&know.warp);
    for (bit, min, key, points) in TIERS {
        if actual <= min || know.warp.stages & bit != 0 {
            continue;
        }
        know.warp.stages |= bit;
        know.research.insert(key.to_owned());
        for _ in 0..points {
            let primal = PRIMALS[dice.below(PRIMALS.len() as u32) as usize];
            *know.pools.entry(primal.to_owned()).or_insert(0) += 1;
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    {
        let mut timers = TIMERS.lock().unwrap_or_else(|e| e.into_inner());
        let timer = timers.entry(uuid).or_insert(0);
        *timer += 1;
        if *timer < PERIOD {
            return;
        }
        *timer = 0;
    }
    if effects::warded(&*host, player) {
        return;
    }
    let gear = gear_warp(host, uuid);
    let mut dice = Rolls;
    let roll = dice.below(100) as i32;
    let fired = knowledge::change(host, uuid, |know| {
        let mut counter = know.warp.counter;
        let mut total = warp::total(&know.warp) + gear;
        let fire = warp::fires(counter, total, roll);
        tiers(know, &mut dice);
        warp::decay_temporary(&mut know.warp);
        if !fire {
            return None;
        }
        warp::spend(&mut counter, &mut total);
        know.warp.counter = counter;
        let eff = dice.below(total.max(1) as u32) as i32;
        let event = warp::event(eff, total);
        match &event {
            Event::Pool(n) => {
                for _ in 0..*n {
                    let primal = PRIMALS[dice.below(PRIMALS.len() as u32) as usize];
                    *know.pools.entry(primal.to_owned()).or_insert(0) += 1;
                }
            }
            Event::StickyDown => know.warp.normal = (know.warp.normal - 1).max(0),
            _ => {}
        }
        Some(event)
    })
    .flatten();
    match fired {
        Some(Event::Pool(_)) => notify(host, player, 3),
        Some(Event::StickyDown) => notify(host, player, 14),
        Some(Event::Whisper(key)) => notify(host, player, key),
        Some(Event::Potion {
            effect,
            ticks,
            level,
        }) => {
            if let Some(key) = potion_text(effect) {
                notify(host, player, key);
            }
            let shown = !(effect == "thaumrust_4:visual_exhaustion" && ticks == 6000);
            if let (Some(key), Some(living)) =
                (host.effect_key(effect), host.living(player.entity()))
            {
                living.add_effect(
                    host,
                    &ActiveEffect::new(key, ticks, level, false, shown, true),
                );
            }
        }
        Some(Event::Mist(n)) => {
            summon(
                host,
                &mut dice,
                player,
                (creature::GUARDIAN, n, false),
                (4, 4),
            );
        }
        Some(Event::MindSpiders(n)) => {
            notify(host, player, 7);
            summon(
                host,
                &mut dice,
                player,
                (creature::MIND_SPIDER, n, false),
                (7, 18),
            );
        }
        Some(Event::SpiderAttack(n)) => {
            summon(
                host,
                &mut dice,
                player,
                (creature::MIND_SPIDER, n, false),
                (7, 18),
            );
        }
        _ => {}
    }
}

fn notify(host: &mut dyn ServerHost, player: PlayerRef, key: u8) {
    let _ = player.tell(
        host,
        Text::translate(format!("warp.text.{key}"), Vec::new()),
    );
}

fn potion_text(effect: &str) -> Option<u8> {
    Some(match effect {
        "thaumrust_4:visual_exhaustion" => 1,
        "thaumrust_4:unhunger" => 2,
        "thaumrust_4:death_gaze" => 4,
        "thaumrust_4:sun_scorned" => 5,
        "minecraft:weakness" => 9,
        "minecraft:slowness" => 10,
        "thaumrust_4:thaumarhia" => 15,
        _ => return None,
    })
}

fn free_ground(host: &mut dyn ServerHost, spot: [f64; 3]) -> bool {
    let pos = spot.map(|v| v.floor() as i32);
    let below = [pos[0], pos[1] - 1, pos[2]];
    let above = [pos[0], pos[1] + 1, pos[2]];
    let Some(game) = Game::new(host) else {
        return false;
    };
    game.is_loaded(pos)
        && game.native_block(pos) == "minecraft:air"
        && game.native_block(above) == "minecraft:air"
        && !matches!(
            game.native_block(below).as_str(),
            "minecraft:air" | "minecraft:water" | "minecraft:lava"
        )
}

fn summon(
    host: &mut dyn ServerHost,
    dice: &mut Rolls,
    player: PlayerRef,
    (kind, count, harmless): (&str, i32, bool),
    (near, span): (u32, u32),
) {
    let entity = player.entity();
    let (Some(at), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    for _ in 0..count.max(0) {
        let reach = f64::from(near + dice.below(span.max(1)));
        let angle = f64::from(dice.below(360)).to_radians();
        let spot = [
            at[0] + reach * angle.cos(),
            at[1],
            at[2] + reach * angle.sin(),
        ];
        if !free_ground(host, spot) {
            continue;
        }
        if harmless {
            creature::mind::arm();
        }
        let _ = level.spawn_mob(host, kind, spot, SpawnReason::Event);
        creature::mind::settle();
    }
}
