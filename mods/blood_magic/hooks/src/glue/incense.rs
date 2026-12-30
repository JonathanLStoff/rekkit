use blood_magic::altar::incense::{self, Burn};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;
use rekkit_hooks::machine;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock, PoisonError};

const CRUCIBLE: &str = "blood_magic:incense_crucible";

pub const ITEMS: [&str; 5] = [
    "blood_magic:wood_ash",
    "blood_magic:byrrus",
    "blood_magic:livens",
    "blood_magic:viridis",
    "blood_magic:purpura",
];

const RADIUS: f64 = 5.5;

pub const PLAYER_KEY: &str = "BM:CurrentIncense";

static KEYS: OnceLock<[ItemKey; 5]> = OnceLock::new();

static PARTICLES: OnceLock<[ParticleKey; 2]> = OnceLock::new();
type Seen = HashMap<[i32; 3], (usize, i32)>;

static SEEN: LazyLock<Mutex<Seen>> = LazyLock::new(Mutex::default);

const COLOURS: [[f32; 3]; 5] = [
    [0.937, 0.898, 0.82],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 1.0],
];

pub fn animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let own = host
        .block_key(CRUCIBLE)
        .and_then(|key| host.block_state_default(key));
    if own != Some(event.state) || matches!(event.random.next_int_bound(3), Ok(0)) {
        return;
    }
    let seen = {
        let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        seen.get(&event.pos).copied()
    };
    let (Some((kind, state)), Some(&[dust, flame])) = (seen, PARTICLES.get()) else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    let colour = match state {
        incense::IDLE => [0.15; 3],
        incense::FULL => [1.0; 3],
        _ => COLOURS.get(kind).copied().unwrap_or([1.0; 3]),
    };
    let mut at = |spread: f64| {
        [
            x + 0.5 + event.random.next_gaussian() / spread,
            y + 0.7,
            z + 0.5 + event.random.next_gaussian() / spread,
        ]
    };
    host.add_particle(&ParticleOptions::dust(dust, colour, 1.0), at(8.0), [0.0; 3]);
    if state == incense::BURNING {
        let flame = ParticleOptions::simple(flame);
        host.add_particle(&flame, at(32.0), [0.0, 0.02, 0.0]);
    }
}

pub fn player_incense(host: &dyn ServerHost, player: u128) -> f32 {
    let Some(data) = host.player(player).and_then(|p| p.persistent_data(host)) else {
        return 0.0;
    };
    match data.get(&PLAYER_KEY.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => 0.0,
    }
}

pub fn set_player_incense(host: &mut dyn ServerHost, player: u128, value: f32) {
    let Some(p) = host.player(player) else {
        return;
    };
    let Some(mut data) = p.persistent_data(&*host) else {
        return;
    };
    data.insert(PLAYER_KEY.into(), Tag::Float(value.to_bits()));
    let _ = p.set_persistent_data(host, data);
}

fn players_in_range(game: &Game<'_>, pos: [i32; 3]) -> Vec<u128> {
    let host: &dyn ServerHost = &*game.host;
    let centre = pos.map(|c| f64::from(c) + 0.5);
    let min = centre.map(|c| c - RADIUS);
    let max = centre.map(|c| c + RADIUS);
    game.level
        .entities_in(host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entity| host.living(entity)?.player(host))
        .map(|player| player.uuid())
        .collect()
}

fn load(nbt: &Compound) -> Burn {
    Burn {
        kind: machine::get::<i32>(nbt, "Kind").unwrap_or(0).max(0) as usize,
        ticks: machine::get::<i32>(nbt, "Ticks").unwrap_or(0),
        state: machine::get::<i32>(nbt, "State").unwrap_or(0),
    }
}

fn store(nbt: &mut Compound, burn: &Burn) {
    machine::put(nbt, "Kind", &(burn.kind as i32));
    machine::put(nbt, "Ticks", &burn.ticks);
    machine::put(nbt, "State", &burn.state);
}

struct CrucibleBlock;

#[mod_api::horizon_part]
impl BlockPart for CrucibleBlock {

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);
        if game.native_block(pos) != CRUCIBLE || game.is_sneaking() {
            return None;
        }
        let Some(held) = event.click.stack else {
            return Some(InteractionResult::Success);
        };
        if event.click.hand != Hand::Main
            || !ITEMS.contains(&game.item_id(held.item()).as_str())
            || game.item_slot(pos, 0).is_some()
        {
            return Some(InteractionResult::Success);
        }
        let one = Stack {
            count: 1,
            ..game.stack(held)
        };
        let engine = game.engine(&one)?;
        if !game.set_item_slot(pos, 0, Some(engine)) {
            return None;
        }
        if !game.consume_held() {
            game.set_item_slot(pos, 0, None);
            return None;
        }
        Some(InteractionResult::Success)
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        if load(&nbt).state == incense::BURNING {
            event.output = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CrucibleBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(KEYS.get()?.contains(&event.stack.item()))
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let burn = load(&event.entity.nbt);
        let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        seen.insert(event.pos, (burn.kind, burn.state));
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != CRUCIBLE {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let before = load(&event.entity.nbt);
        let mut burn = before;
        if burn.ticks <= 0 {
            let slot = event.entity.items.first().cloned().flatten();
            let index = slot.as_ref().and_then(|s| {
                ITEMS
                    .iter()
                    .position(|item| *item == game.item_id(s.item()))
            });
            if let (Some(lit), Some(slot)) = (index.and_then(Burn::light), slot) {
                let stack = game.stack(&slot);
                let rest = Stack {
                    count: stack.count.saturating_sub(1),
                    ..stack
                };
                if let Some(first) = event.entity.items.first_mut() {
                    *first = if rest.count > 0 {
                        game.engine(&rest)
                    } else {
                        None
                    };
                }
                burn = lit;
            }
        }

        let players = if burn.ticks > 0 {
            players_in_range(&game, pos)
        } else {
            Vec::new()
        };
        let stored: Vec<f32> = players
            .iter()
            .map(|player| player_incense(&*game.host, *player))
            .collect();
        let mut amounts = stored.clone();
        incense::tick(&mut burn, &mut amounts);
        for ((player, amount), before) in players.iter().zip(&amounts).zip(&stored) {
            if amount != before {
                set_player_incense(&mut *game.host, *player, *amount);
            }
        }

        if burn == before && machine::get::<i32>(&event.entity.nbt, "Kind").is_some() {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            store(&mut event.entity.nbt, &burn);

            if (burn.kind, burn.state) != (before.kind, before.state) {
                game.sync(pos);
            }

            if burn.state != before.state {
                super::altar::reading_changed(game.level.dimension_id().to_string(), pos);
            }
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if ITEMS.contains(&event.stack.item().id(host).as_str()) {
        let line = "Purifying incense used in a crucible";
        event
            .lines
            .push((Text::literal(line), super::network::GREY));
    }
}

pub fn register(r: &mut dyn Registrar) {
    KEYS.get_or_init(|| ITEMS.map(|id| r.item_key(id)));
    PARTICLES.get_or_init(|| ["minecraft:dust", "minecraft:flame"].map(|id| r.particle_key(id)));
    let block = r.block_key(CRUCIBLE);
    let entity = r
        .block_entity_type("incense_crucible")
        .blocks(&["incense_crucible"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, CrucibleBlock) {
        log::error!("{CRUCIBLE}: {error:?}");
    }

    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| vec![0]),
            inputs: vec![0],
            outputs: vec![0],
            menu: None,
        },
    );
}
