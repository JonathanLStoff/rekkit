<<<<<<< HEAD
=======
use rustbm::blasts::Source;
use rustbm::emp::{DEFAULT_RADIUS, RADIUS_MAX, blasts, capacity, full};
use rustbm::explosive::{Stage, What};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game};
use rustbm::blasts::Source;
use rustbm::emp::{DEFAULT_RADIUS, RADIUS_MAX, blasts, capacity, full};
use rustbm::explosive::{Stage, What};

use super::blast;
use super::field::{self, Field};
use super::machine;

const BLOCK: &str = "emp_tower";
const RADIUS: &str = "radius";
const MODE: &str = "mode";

const POWERED: &str = "powered";
const RADIUS_MIN: i32 = 10;
const VOLTS: f64 = 240.0;
const SIZE: [f32; 2] = [176.0, 166.0];

const TEXTURE: &str = "rustbm:gui/launcher_control_panel";
const GREY: u32 = 0xAA_AAAA;
const RED: u32 = 0xAA_0000;
const GREEN: u32 = 0x00_AA00;

const RADIUS_FIELD: Field = Field {
    rect: [72.0, 28.0, 30.0, 12.0],
    digits: 3,
    minus: false,
    range: [RADIUS_MIN, RADIUS_MAX],
};

const BUTTONS: [([f32; 4], &str); 3] = [
    ([11.0, 73.0, 50.0, 20.0], "Missiles"),
    ([63.0, 73.0, 65.0, 20.0], "Electricity"),
    ([131.0, 73.0, 35.0, 20.0], "Both"),
];
const MODES: [i32; 3] = [1, 2, 0];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Tower) {
        log::error!("rustbm:{BLOCK}: {error:?}");
    }

    machine::joins(r, &entity, capacity(RADIUS_MAX));
    machine::screen_only(r, BLOCK);
}

struct Tower;

#[mod_api::horizon_part]
impl BlockPart for Tower {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        super::launcher::refuse(level, [x, y, z], &[[x, y + 1, z]], false)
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
}

#[mod_api::horizon_part]
impl BlockEntityPart for Tower {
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
        if field::click(host, &[RADIUS_FIELD], event.at) {
            return None;
        }
        BUTTONS
            .iter()
            .position(|(rect, _)| field::inside(*rect, event.at))
            .map(|i| i as i32)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        match field::split(event.context.id) {
            Some((0, c)) => {
                let value = field::edit(stored(&event.entity.nbt), &RADIUS_FIELD, c);
                machine::set_int(&mut event.entity.nbt, RADIUS, value);
            }
            Some(_) => return,
            None => {
                let Some(&mode) = usize::try_from(event.context.id)
                    .ok()
                    .and_then(|i| MODES.get(i))
                else {
                    return;
                };
                machine::set_int(&mut event.entity.nbt, MODE, mode);
            }
        }
        if let Some(mut game) = Game::new(host) {
            game.sync(event.context.pos);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let nbt = machine::behind(host, event.pos).unwrap_or_default();
        let max = capacity(field::clamp(&RADIUS_FIELD, stored(&nbt)));
        let joules = machine::joules(&nbt);
        let mode = match machine::int(&nbt, MODE) {
            1 => "Disrupt Missiles",
            2 => "Deplete Electricity",
            _ => "Debilitate Electronics",
        };
        let (colour, status) = if machine::disabled(&nbt) {
            (RED, "Disabled")
        } else if joules < max {
            (RED, "Insufficient electricity!")
        } else {
            (GREEN, "Ready to blast!")
        };
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        page.text("EMP Tower", [65.0, 6.0], GREY);
        page.text("EMP Radius:          blocks", [12.0, 30.0], LABEL);
        field::draw(&mut page, host, 0, &RADIUS_FIELD, stored(&nbt));
        page.text("EMP Effect:", [12.0, 55.0], LABEL);
        for (rect, label) in BUTTONS {
            page.button(rect, label);
        }
        page.text(&format!("Mode: {mode}"), [12.0, 105.0], LABEL);
        page.text(&format!("Status: {status}"), [12.0, 120.0], colour);
        page.text(&format!("Voltage: {VOLTS:.1}v"), [12.0, 135.0], LABEL);
        let energy = format!("{}/{}", short(joules), short(max));
        page.text(&energy, [12.0, 150.0], LABEL);
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    machine::count_down(&mut entity.nbt);
    let radius = radius_of(&entity.nbt);
    let powered = game.native_neighbor_signal(pos) > 0;
    let was = machine::flag(&entity.nbt, POWERED);
    if powered != was {
        machine::set_flag(&mut entity.nbt, POWERED, powered);
    }
    if !(powered && !was) || !full(machine::joules(&entity.nbt), radius) {
        return;
    }
    let (signal, wave) = blasts(machine::int(&entity.nbt, MODE));
    let level = game.level;
    let dimension = level.dimension_id();
    let center = pos.map(f64::from);
    let source = Source {
        reach: radius,
        ..Source::default()
    };
    if signal {
        blast::start(dimension, What::Stage(Stage::EmpSignal), source, center);
    }
    if wave {
        blast::start(dimension, What::Stage(Stage::EmpWave), source, center);
    }
    machine::set_joules(&mut entity.nbt, 0.0);
}

fn stored(nbt: &Compound) -> i32 {
    if nbt.get(&RADIUS.into()).is_some() {
        machine::int(nbt, RADIUS)
    } else {
        DEFAULT_RADIUS
    }
}

fn radius_of(nbt: &Compound) -> i32 {
    field::clamp(&RADIUS_FIELD, stored(nbt))
}

pub(super) fn short(joules: f64) -> String {
    if joules >= 1e6 {
        format!("{:.1} MJ", joules / 1e6)
    } else if joules >= 1e3 {
        format!("{:.1} kJ", joules / 1e3)
    } else {
        format!("{joules:.1} J")
    }
}
