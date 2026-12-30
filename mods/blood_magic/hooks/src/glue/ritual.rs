use std::sync::Mutex;

use super::config;
use blood_magic::network::SoulNetwork;
use blood_magic::ritual::imperfect;
use blood_magic::ritual::wards::{in_ward, is_warded, spawn_answer};
use blood_magic::ritual::{
    self, BreakMethod, Flood, LAYOUT_PERIOD, Reagent, Start, Stone, activate, crystal_power, find,
    run_stone,
};
use blood_magic::world::{Act, Class, Owner, View, World};
use mod_api::*;
use rekkit_hooks::{Game, machine};

use super::{acts, network, ritual_items};

const MASTER: &str = "blood_magic:master_ritual_stone";
const IMPERFECT: &str = "blood_magic:imperfect_ritual_stone";

fn message(start: Start) -> &'static str {
    match start {
        Start::NoRitual => "Nothing appears to have happened...",
        Start::Stopped => "Something stopped you in your tracks...",
        Start::CrystalTooLow => "Your crystal vibrates pathetically.",
        Start::NoEssence => "You feel a pull, but you are too weak to push any further.",
        Start::Resisted | Start::MissingJar => "The ritual appears to actively resist you!",
        Start::Started => "A rush of energy flows through the ritual!",
    }
}

fn with_world<R>(
    game: &mut Game<'_>,
    changed: bool,
    f: impl FnOnce(&mut World<'_>, &mut SoulNetwork) -> R,
) -> Option<(R, Vec<Act>)> {
    let mut net = network::take()?;
    let now = game.game_time();
    let (out, acts) = acts::with_budget(now, |budget| {
        let mut view = acts::view(&mut *game.host, game.level);
        let mut world = World::new(&mut view, budget, now as u64);
        let out = f(&mut world, &mut net);
        (out, world.finish())
    });
    network::put_back(net, changed);
    let (own, left): (Vec<Act>, Vec<Act>) = acts::carry_out(&mut *game.host, game.level, acts)
        .into_iter()
        .partition(|act| matches!(act, Act::Reagent { .. } | Act::Stop { .. }));
    if !left.is_empty() {
        log::error!("{} ritual acts were not carried out", left.len());
    }
    Some((out, own))
}

static WARDS: Mutex<Vec<(String, [i32; 3], bool)>> = Mutex::new(Vec::new());

pub(super) fn ward(dimension: String, pos: [i32; 3], veil: bool) {
    let ward = (dimension, pos, veil);
    if let Ok(mut wards) = WARDS.lock()
        && !wards.contains(&ward)
    {
        wards.push(ward);
    }
}

pub fn stopped() {
    if let Ok(mut wards) = WARDS.lock() {
        wards.clear();
    }
    if let Ok(mut floods) = FLOODS.lock() {
        floods.clear();
    }
}

static FLOODS: Mutex<Vec<(String, [i32; 3], Flood)>> = Mutex::new(Vec::new());

fn warded(host: &dyn Host, level: LevelRef, near: &[(String, [i32; 3], bool)], veil: bool) -> bool {
    let ritual = if veil {
        "ritual_veil_of_evil"
    } else {
        "ritual_spawn_ward"
    };
    near.iter().filter(|ward| ward.2 == veil).any(|ward| {
        let runs = host
            .block_entity(level, ward.1)
            .and_then(|entity| entity.data(host))
            .and_then(|nbt| load_stone(&nbt))
            .is_some_and(|stone| stone.active && stone.ritual.as_deref() == Some(ritual));
        if !runs && let Ok(mut wards) = WARDS.lock() {
            wards.retain(|other| other != ward);
        }
        runs
    })
}

pub fn spawn_check(
    host: &dyn Host,
    level: LevelRef,
    kind: &str,
    reason: SpawnReason,
    at: [f64; 3],
    result: &mut SpawnCheck,
) {

    if !matches!(
        reason,
        SpawnReason::Natural | SpawnReason::ChunkGeneration | SpawnReason::Spawner
    ) {
        return;
    }
    let dimension = level.dimension_id();

    let near: Vec<(String, [i32; 3], bool)> = match WARDS.lock() {
        Ok(wards) => wards
            .iter()
            .filter(|(dim, pos, _)| in_ward(*pos, at) && dimension == dim.as_str())
            .cloned()
            .collect(),
        Err(_) => return,
    };
    if near.is_empty() {
        return;
    }
    let monster = host
        .entity_type_keys()
        .into_iter()
        .find(|key| key.id(host) == kind)
        .and_then(|key| key.category(host))
        == Some(MobCategory::Monster);
    if !is_warded(kind, monster) {
        return;
    }
    let before = match result {
        SpawnCheck::Succeed => Some(true),
        SpawnCheck::Default => None,
        SpawnCheck::Fail => Some(false),
        _ => return,
    };
    let answer = spawn_answer(
        before,
        warded(host, level, &near, false),
        warded(host, level, &near, true),
        kind,
    );
    *result = match answer {
        Some(true) => SpawnCheck::Succeed,
        None => SpawnCheck::Default,
        Some(false) => SpawnCheck::Fail,
    };
}

fn break_stone(game: &mut Game<'_>, pos: [i32; 3], mut stone: Stone, method: BreakMethod) {
    let config = config::get();
    with_world(game, true, |world, net| {
        ritual::broken(world, pos, &mut stone, net, method, &config)
    });
}

const REAGENTS: &str = "Reagents";
const FILLED: &str = "Filled";

fn reagents_in(nbt: &Compound, key: &str) -> Option<Vec<Reagent>> {
    let Some(Tag::List(list)) = nbt.get(&key.into()) else {
        return None;
    };
    let held = list.iter().filter_map(|tag| {
        let Tag::Compound(held) = tag else {
            return None;
        };
        let (Some(Tag::String(id)), Some(Tag::Int(amount))) =
            (held.get(&"id".into()), held.get(&"amount".into()))
        else {
            return None;
        };
        Some(Reagent {
            id: id.to_string_lossy(),
            amount: *amount,
        })
    });
    Some(held.collect())
}

fn put_reagents(nbt: &mut Compound, key: &str, reagents: &[Reagent]) {
    let list = reagents.iter().map(|reagent| {
        let mut held = Compound::default();
        held.insert("id".into(), Tag::String((&*reagent.id).into()));
        held.insert("amount".into(), Tag::Int(reagent.amount));
        Tag::Compound(held)
    });
    nbt.insert(key.into(), Tag::List(list.collect()));
}

pub(super) fn load_stone(nbt: &Compound) -> Option<Stone> {
    let mut stone = machine::load::<Stone>(nbt)?;
    if let Some(reagents) = reagents_in(nbt, REAGENTS) {
        stone.reagents = reagents;
    }
    if let Some(filled) = reagents_in(nbt, FILLED) {
        stone.filled = filled;
    }
    Some(stone)
}

fn store_stone(nbt: &mut Compound, stone: &Stone) {
    machine::store(nbt, stone);
    put_reagents(nbt, REAGENTS, &stone.reagents);
    put_reagents(nbt, FILLED, &stone.filled);
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("master_ritual_stone")
        .blocks(&["master_ritual_stone"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, MasterStoneBlock) {
        log::error!("{MASTER}: {error:?}");
    }
    let imperfect = r.block_key(IMPERFECT);
    r.block_part(imperfect, ImperfectStoneBlock);
}

struct MasterStoneBlock;

struct ImperfectStoneBlock;

fn click_stone(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    player: u128,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, held);
    if game.native_block(pos) != IMPERFECT {
        return None;
    }
    let owner = Owner(game.player()?);
    let above = game.native_block([pos[0], pos[1] + 1, pos[2]]);
    let payer = (!game.is_creative()).then_some(owner);
    let clicker = {
        let view = acts::view(&mut *game.host, game.level);
        view.bodies(
            [
                f64::from(pos[0]) - 2.0,
                f64::from(pos[1]) - 2.0,
                f64::from(pos[2]) - 2.0,
            ],
            [
                f64::from(pos[0]) + 3.0,
                f64::from(pos[1]) + 3.0,
                f64::from(pos[2]) + 3.0,
            ],
        )
        .into_iter()
        .find(|body| body.class == Class::Player && body.owner == Some(owner))
    };
    let config = config::get();
    let ((used, hurt), _) = with_world(&mut game, true, |world, net| {
        imperfect::click(world, net, &config, pos, &above, payer, clicker.as_ref())
    })?;
    if hurt > 0.0 {
        network::hurt(&mut game, hurt);
    }
    used.then_some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockPart for ImperfectStoneBlock {

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click_stone(host, event.click.pos, event.click.player, event.click.stack)
    }
}

#[mod_api::horizon_part]
impl BlockPart for MasterStoneBlock {

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let held = event.click.stack.as_ref()?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.native_block(pos) != MASTER || game.is_sneaking() {
            return None;
        }
        let crystal = crystal_power(ritual_items::crystal_meta(&game.item_id(held.item()))?);

        let owner = network::owner_of(held).map_or(Owner(0), |binding| binding.owner);
        let mut stone = game.native_with_mod_block_entity(pos, |other| {
            load_stone(&other.nbt).unwrap_or_default()
        })?;

        let config = config::get();
        let (start, _) = with_world(&mut game, true, |world, net| {
            activate(world, pos, &mut stone, owner, crystal, net, &config)
        })?;
        game.native_with_mod_block_entity(pos, |other| store_stone(&mut other.nbt, &stone));
        if start == Start::MissingJar {
            game.native_chat("A jar on one of the pillars appears to be missing...");
        }
        if start == Start::Started {
            for _ in 0..12 {
                acts::blood_particle(&mut game, pos);
            }
        }
        game.native_chat(message(start));
        Some(InteractionResult::Success)
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let pos = event.pos;
        let mut game = Game::new(host)?;
        if game.native_block(pos) == MASTER
            && let Some(Some(stone)) =
                game.native_with_mod_block_entity(pos, |other| load_stone(&other.nbt))
        {
            break_stone(&mut game, pos, stone, BreakMethod::Break);
        }
        None
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let BlockPos { x, y, z } = event.pos;
        let stone = event
            .block_entity
            .as_ref()
            .and_then(|entity| entity.data(&*host))
            .and_then(|nbt| load_stone(&nbt));
        if let (Some(stone), Some(mut game)) = (stone, Game::new(host)) {
            break_stone(&mut game, [x, y, z], stone, BreakMethod::Explosion);
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MasterStoneBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        store_stone(&mut nbt, &Stone::default());
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != MASTER {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }

        let Some(mut stone) = load_stone(&event.entity.nbt).filter(|stone| stone.active) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let tick = game.game_time() as u64;
        let powered = game.native_neighbor_signal(pos) > 0;

        let period = stone
            .ritual
            .as_deref()
            .and_then(find)
            .map_or(1, |r| r.period().max(1));
        let due = !powered && tick.is_multiple_of(period);
        if !due && !tick.is_multiple_of(LAYOUT_PERIOD) {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let dimension = game.level.dimension_id().to_string();
        stone.flood = FLOODS.lock().ok().and_then(|mut floods| {
            let at = floods.iter().position(|f| f.0 == dimension && f.1 == pos)?;
            Some(floods.swap_remove(at).2)
        });
        let config = config::get();
        let done = with_world(&mut game, due, |world, net| {
            run_stone(world, pos, &mut stone, net, powered, &config)
        });
        for act in done.map_or_else(Vec::new, |(_, own)| own) {
            match act {
                Act::Reagent {
                    pos: at,
                    id,
                    amount,
                } if at == pos => {
                    stone.drain_reagent(&id, -amount, true);
                }
                Act::Stop { pos: at } if at == pos => stone.active = false,
                _ => {}
            }
        }
        if let Some(flood) = stone.flood.take().filter(|_| stone.active)
            && let Ok(mut floods) = FLOODS.lock()
        {
            floods.push((dimension, pos, flood));
        }
        let mut nbt = event.entity.nbt.clone();
        store_stone(&mut nbt, &stone);
        if nbt == event.entity.nbt {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}
