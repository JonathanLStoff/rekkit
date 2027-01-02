use crate::holders::{self, Held};
use crate::items::linking;
use crate::travel::{self, Link};

use ex::blocks::{crystal, linkportal, receptacle, starfissure};
use ex::linking::permissions::{self, Kind, Traveller};
use mod_api::*;
use rekkit_hooks::game::Game;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

const AIR: &str = "minecraft:air";
const SOUND_FISSURE: &str = "myst.sound.link-fissure";
const MAX_EVENT: usize = 1024;

static INSIDE: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

pub fn tend(game: &mut Game<'_>, rec: [i32; 3], holds: bool) {
    let seeds = ring_seeds(game, rec);
    let region = portal_region(game, &seeds);
    let open = holds || !ring_books(game, &region).is_empty();
    if !open {
        for cell in region {
            game.set_block(cell, AIR);
        }
        return;
    }
    fill(game, &seeds);
    for cell in portal_region(game, &seeds) {
        if !linkportal::tension(cell, &|p: [i32; 3]| solid(game, p)) {
            game.set_block(cell, AIR);
        }
    }
}

fn ring_seeds(game: &Game<'_>, rec: [i32; 3]) -> Vec<[i32; 3]> {
    linkportal::neighbours(rec)
        .into_iter()
        .filter(|&c| game.native_block(c) == crystal::ID)
        .flat_map(linkportal::neighbours)
        .collect()
}

fn portal_region(game: &Game<'_>, seeds: &[[i32; 3]]) -> Vec<[i32; 3]> {
    linkportal::region(seeds, &|p: [i32; 3]| game.native_block(p) == linkportal::ID)
}

fn solid(game: &Game<'_>, p: [i32; 3]) -> bool {
    matches!(game.native_block(p).as_str(), crystal::ID | linkportal::ID)
}

fn ring_books(game: &mut Game<'_>, region: &[[i32; 3]]) -> Vec<Held> {
    let mut out = Vec::new();
    for &cell in region {
        for c in linkportal::neighbours(cell) {
            if game.native_block(c) != crystal::ID {
                continue;
            }
            for r in linkportal::neighbours(c) {
                if game.native_block(r) == receptacle::ID
                    && let Some(held) = holders::stored(game, r)
                {
                    out.push(held);
                }
            }
        }
    }
    out
}

fn fill(game: &mut Game<'_>, seeds: &[[i32; 3]]) {
    let mut cells = BTreeMap::new();
    for &seed in seeds {
        let grown = linkportal::grow(
            &[seed],
            &|p: [i32; 3]| matches!(game.native_block(p).as_str(), AIR | linkportal::ID),
            &|p: [i32; 3]| solid(game, p),
        );
        for (cell, axis) in grown {
            cells.entry(cell).or_insert(axis);
        }
    }
    for (cell, axis) in cells {
        if game.native_block(cell) == AIR {
            game.set_block_with(cell, linkportal::ID, &[("axis", ["x", "y", "z"][axis])]);
        }
    }
}

fn book_at(host: &mut dyn ServerHost, cell: [i32; 3]) -> Option<mod_api::ItemStack> {
    let mut game = Game::new(host)?;
    let region = portal_region(&game, &[cell]);
    let held = ring_books(&mut game, &region).into_iter().next()?;
    game.engine(&held.stack())
}

pub fn step(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let cell = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    let block = Game::new(&mut *host)
        .map(|game| game.native_block(cell))
        .unwrap_or_default();
    let Ok(mut set) = INSIDE.lock() else {
        return;
    };
    if block != linkportal::ID && block != starfissure::ID {
        set.remove(&event.entity);
        return;
    }
    if set.contains(&event.entity) {
        return;
    }
    set.insert(event.entity);
    drop(set);
    if block == starfissure::ID {
        if let Some(mut game) = Game::new(&mut *host) {
            game.play_sound(SOUND_FISSURE, at, 1.0, 1.0);
        }
        let from = entity
            .level(&*host)
            .map(|level| level.dimension_id().to_string())
            .unwrap_or_default();
        if from == "minecraft:overworld" {
            let link = Link {
                dimension: "mystcraft:age_0".to_owned(),
                pos: [0.0; 3],
                yaw: 0.0,
                maintain_momentum: false,
                generate_platform: false,
                to_spawn: true,
            };
            travel::move_to(host, entity, &link);
        } else {
            travel::fall_to_spawn(host, entity);
        }
        return;
    }
    let Some(book) = book_at(&mut *host, cell) else {
        return;
    };
    let player = host
        .living(entity)
        .and_then(|living| living.player(&*host))
        .map(|player| player.uuid());
    match player {
        Some(uuid) => {
            linking::travel_from(host, uuid, &book);
        }
        None => {
            let Some(options) = linking::read_link(&book) else {
                return;
            };
            let from = entity
                .level(&*host)
                .map(|level| level.dimension_id().to_string())
                .unwrap_or_default();
            let who = Traveller {
                kind: Kind::Other,
                alive: entity.is_alive(&*host) != Some(false),
                riding: entity.is_passenger(&*host) == Some(true),
                op: false,
            };
            if permissions::check(who, &from, &options, &options.lists).is_err() {
                return;
            }
            let link = Link {
                dimension: options.dimension,
                pos: options.pos,
                yaw: options.yaw,
                maintain_momentum: options.maintain_momentum,
                generate_platform: options.generate_platform,
                to_spawn: options.age.is_some(),
            };
            let flags = travel::Flags {
                disarm: options.disarm,
                following: false,
                intra: options.intra_linking,
            };
            travel::move_with(host, entity, &link, flags, Some(travel::PORTAL_SOUND));
        }
    }
}

#[derive(Clone, Copy)]
pub struct Part {
    portal: BlockKey,
    crystal: BlockKey,
    receptacle: BlockKey,
}

fn at(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn is<L: LevelHost + ?Sized>(level: &L, pos: [i32; 3], key: BlockKey) -> bool {
    level
        .block_state(pos)
        .is_some_and(|state| state.block() == key)
}

impl Part {
    fn sweep(self, level: &mut dyn LevelWriteHost, start: [i32; 3]) {
        let region = linkportal::region(&[start], &|p: [i32; 3]| is(&*level, p, self.portal));
        let anchored = region.iter().any(|&p| {
            linkportal::neighbours(p).into_iter().any(|c| {
                is(&*level, c, self.crystal)
                    && linkportal::neighbours(c)
                        .into_iter()
                        .any(|r| is(&*level, r, self.receptacle))
            })
        });
        if !anchored {
            for p in region {
                level.remove_block(p, false);
            }
            return;
        }
        let mut work = region;
        let mut budget = MAX_EVENT;
        while let Some(p) = work.pop() {
            if budget == 0 {
                break;
            }
            budget -= 1;
            if !is(&*level, p, self.portal) {
                continue;
            }
            if linkportal::tension(p, &|q: [i32; 3]| {
                is(&*level, q, self.crystal) || is(&*level, q, self.portal)
            }) {
                continue;
            }
            level.remove_block(p, false);
            work.extend(
                linkportal::neighbours(p)
                    .into_iter()
                    .filter(|&n| is(&*level, n, self.portal)),
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = at(event.pos);
        let block = event.state.block();
        if block == self.portal {
            level.schedule_block_tick(pos, self.portal, 1);
        } else if block == self.crystal {
            for n in linkportal::neighbours(pos) {
                if is(&*level, n, self.portal) {
                    level.schedule_block_tick(n, self.portal, 1);
                }
            }
        }
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        if event.state.block() == self.portal {
            self.sweep(level, at(event.pos));
        }
        Flow::Continue
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if event.state.block() == self.portal {
            self.sweep(level, at(event.pos));
        }
        Flow::Continue
    }
}

pub fn register(r: &mut dyn Registrar) {
    let portal = r.block_key(linkportal::ID);
    let crystal = r.block_key(crystal::ID);
    let receptacle = r.block_key(receptacle::ID);
    let part = Part {
        portal,
        crystal,
        receptacle,
    };
    r.block_part(portal, part);
    r.block_part(crystal, part);
}
