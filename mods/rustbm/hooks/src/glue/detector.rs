<<<<<<< HEAD
=======
use rustbm::detector::{DEFAULT_RANGE, Detector, Living, Mode, REQUIRED_WATTS, Who};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game};
use rustbm::detector::{DEFAULT_RANGE, Detector, Living, Mode, REQUIRED_WATTS, Who};

use super::field::{self, Field};
use super::{disrupter, machine};

const BLOCK: &str = "proximity_detector";

const CAPACITY: f64 = 16.0;

const PERIOD: i64 = 20;

const BODY: [f64; 3] = [0.6, 1.8, 0.6];
const FREQUENCY: &str = "frequency";
const MODE: &str = "mode";
const INVERTED: &str = "inverted";
const MIN: &str = "min";
const MAX: &str = "max";
const DETECTED: &str = "detected";

const POWERED: &str = "powered";
const SIZE: [f32; 2] = [176.0, 166.0];
const MODE_BUTTON: i32 = 0;
const MODE_NAMES: [&str; 3] = ["All", "Players", "Mobs"];

static FIELDS: [Field; 7] = [
    Field {
        rect: [75.0, 50.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [75.0, 67.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [75.0, 82.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [130.0, 50.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [130.0, 67.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [130.0, 82.0, 20.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 30],
    },
    Field {
        rect: [75.0, 100.0, 40.0, 12.0],
        digits: 4,
        minus: false,
        range: [0, 9999],
    },
];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Detection) {
        log::error!("rustbm:{BLOCK}: {error:?}");
    }
    machine::joins(r, &entity, CAPACITY);
    machine::screen_only(r, BLOCK);
}

struct Detection;

#[mod_api::horizon_part]
impl BlockPart for Detection {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?;
        let id = game.item_id(held.item());
        if !machine::is_wrench(&id) {
            return None;
        }
        game.native_with_mod_block_entity(event.click.pos, |entity| {
            let inverted = !machine::flag(&entity.nbt, INVERTED);
            machine::set_flag(&mut entity.nbt, INVERTED, inverted);
        })?;
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, POWERED) == Some("true") {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Detection {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let before = machine::joules(&entity.nbt);
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }

        if machine::joules(&entity.nbt) != before && game.game_time().rem_euclid(10) == 0 {
            game.sync(event.pos);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![machine::HIDDEN],
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        field::click(host, &FIELDS, event.at);
        let [x, y] = event.at;
        let [bx, by, bw, bh] = [73.0, 115.0, 45.0, 20.0];
        let inside = (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y);
        inside.then_some(MODE_BUTTON)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if let Some((index, c)) = field::split(event.context.id) {
            let Some(field) = FIELDS.get(index) else {
                return;
            };
            let typed = field::edit(current(&event.entity.nbt, index), field, c);
            set_value(&mut event.entity.nbt, index, field::clamp(field, typed));
            if let Some(mut game) = Game::new(host) {
                game.sync(event.context.pos);
            }
            return;
        }
        if event.context.id != MODE_BUTTON {
            return;
        }
        let mode = (machine::int(&event.entity.nbt, MODE) + 1) % 3;
        machine::set_int(&mut event.entity.nbt, MODE, mode);
        if let Some(mut game) = Game::new(host) {
            game.sync(event.context.pos);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let nbt = machine::behind(host, event.pos).unwrap_or_default();
        let mut page = Page::new_half(event.draw, event.origin, "rustbm:gui/gui_empty", SIZE);
        page.text("Proximity Detector", [48.0, 6.0], LABEL);
        page.text("Detection Range", [12.0, 25.0], LABEL);
        page.text("Min", [75.0, 40.0], LABEL);
        page.text("Max", [130.0, 40.0], LABEL);
        for (i, label) in ["X-Coord:", "Y-Coord:", "Z-Coord:"].into_iter().enumerate() {
            page.text(label, [15.0, [51.0, 68.0, 83.0][i]], LABEL);
        }
        for (index, field) in FIELDS.iter().enumerate() {
            field::draw(&mut page, host, index, field, current(&nbt, index));
        }
        page.text("Frequency:", [15.0, 102.0], LABEL);
        let inverted = if machine::flag(&nbt, INVERTED) {
            "Exclude"
        } else {
            "Include"
        };
        page.text(inverted, [120.0, 102.0], LABEL);
        page.text("Target:", [15.0, 120.0], LABEL);
        let mode = usize::try_from(machine::int(&nbt, MODE))
            .unwrap_or(0)
            .min(2);
        page.button([73.0, 115.0, 45.0, 20.0], MODE_NAMES[mode]);
        let status = match at(9) {
            0 => "Disabled",
            1 => "Insufficient electricity!",
            _ => "On",
        };
        page.text(status, [12.0, 138.0], LABEL);
        let watts = machine::display(REQUIRED_WATTS * 20.0, machine::WATT, false);
        let volts = machine::display(machine::VOLTAGE, machine::VOLT, false);
        page.text(&format!("{watts} {volts}"), [12.0, 150.0], LABEL);
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    machine::count_down(&mut entity.nbt);
    if game.game_time().rem_euclid(PERIOD) != 0 || !game.is_loaded(pos) {
        return;
    }
    let disabled = machine::disabled(&entity.nbt);
    let detector = settings(&entity.nbt);
    let watts = machine::joules(&entity.nbt);
    let bodies = if !disabled && watts >= REQUIRED_WATTS {
        bodies(game, pos, &detector)
    } else {
        Vec::new()
    };
    let powered = detector.powered(pos, watts, disabled, &bodies);
    if !disabled {
        machine::set_joules(&mut entity.nbt, 0.0);
    }
    if powered != machine::flag(&entity.nbt, DETECTED) {
        machine::set_flag(&mut entity.nbt, DETECTED, powered);
        let state = if powered { "true" } else { "false" };
        game.native_set_block_property(pos, POWERED, state);
        game.native_update_signal_neighbors(pos);
    }
}

fn current(nbt: &Compound, index: usize) -> i32 {
    match index {
        0..=2 => machine::ivec3(nbt, MIN, DEFAULT_RANGE)[index],
        3..=5 => machine::ivec3(nbt, MAX, DEFAULT_RANGE)[index - 3],
        _ => machine::int(nbt, FREQUENCY),
    }
}

fn set_value(nbt: &mut Compound, index: usize, value: i32) {
    let key = match index {
        0..=2 => MIN,
        3..=5 => MAX,
        _ => return machine::set_int(nbt, FREQUENCY, value),
    };
    let mut range = machine::ivec3(nbt, key, DEFAULT_RANGE);
    range[index % 3] = value;
    nbt.insert(key.into(), Tag::IntArray(range.to_vec()));
}

fn settings(nbt: &Compound) -> Detector {
    Detector {
        frequency: u16::try_from(machine::int(nbt, FREQUENCY)).unwrap_or(0),
        mode: Mode::from_id(u8::try_from(machine::int(nbt, MODE)).unwrap_or(0)),
        inverted: machine::flag(nbt, INVERTED),
        min: machine::ivec3(nbt, MIN, DEFAULT_RANGE),
        max: machine::ivec3(nbt, MAX, DEFAULT_RANGE),
    }
}

fn bodies(game: &mut Game, pos: [i32; 3], detector: &Detector) -> Vec<Living> {
    let lo = [0, 1, 2].map(|a| f64::from(pos[a] - detector.min[a]));
    let hi = [0, 1, 2].map(|a| f64::from(pos[a] + detector.max[a]) + 1.0);
    let level = game.level;
    let found = level.entities_in(game.host, lo, hi).unwrap_or_default();
    let host: &dyn ServerHost = &*game.host;
    found
        .into_iter()
        .filter_map(|entity| {
            let living = host.living(entity)?;
            let at = entity.position(host)?;
            let size = entity
                .bounding_box(host)
                .map_or(BODY, |[lo, hi]| std::array::from_fn(|a| hi[a] - lo[a]));
            let min = [at[0] - size[0] / 2.0, at[1], at[2] - size[2] / 2.0];
            let max = [min[0] + size[0], min[1] + size[1], min[2] + size[2]];
            let who = match living.player(host) {
                Some(player) => Who::Player {
                    disrupters: disrupter::carried(host, player),
                },
                None => Who::Mob,
            };
            Some(Living { min, max, who })
        })
        .collect()
}
