use std::sync::Mutex;

<<<<<<< HEAD
=======
use rustbm::explosive::Facing;
use rustbm::radar::{Contact, REQUIRED_WATTS, Radar, SCAN_RANGE, Settings};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game};
use rustbm::explosive::Facing;
use rustbm::radar::{Contact, REQUIRED_WATTS, Radar, SCAN_RANGE, Settings};

use super::field::{self, Field};
use super::machine::{self, FILLER};
use super::missile;

mod peripheral;

const BLOCK: &str = "radar_station";

const TYPE: &str = "rustbm:radar_station";
const AIR: &str = "minecraft:air";

const CAPACITY: f64 = 30.0;
const EMP_TOWER: &str = "rustbm:emp_tower";
const HIDING: [&str; 2] = ["rustbm:laser_designator", "rustbm:signal_disrupter"];
const BUILT: &str = "built";
const SAFETY: &str = "safetyBanJing";
const ALARM: &str = "alarmBanJing";
const EMIT_ALL: &str = "emitAll";

const SPIN: &str = "spin";
const DOTS: &str = "dots";
const DOT_NAMES: &str = "dotNames";

const MAX_DOTS: usize = 200;

const Y_MIN: i32 = -64;
const Y_MAX: i32 = 320;

const STRIP: i32 = 112;

const PERIOD: i64 = 20;

const FACES: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

const SIZE: [f32; 2] = [256.0, 166.0];
const TEXTURE: &str = "rustbm:gui/radar_station";

const CENTRE: [f32; 2] = [75.0, 87.0];
const MAP: f32 = 71.0;

const RADIUS: f32 = 500.0 / MAP;

const DOT_COLOURS: [u32; 3] = [0xFF_FF2020, 0xFF_FFE030, 0xFF_FFFFFF];

const DOT_REACH: [f32; 3] = [4.0, 4.0, 2.0];
const RING: u32 = 0xFF_3C7A3C;
const SWEEP: u32 = 0xFF_40FF40;
const GREY: u32 = 0xAA_AAAA;
const GOLD: u32 = 0xFF_AA00;
const DARK_RED: u32 = 0xAA_0000;
const GREEN: u32 = 0x00_AA00;

const VOLTS: f64 = 120.0;

const SAFETY_FIELD: Field = Field {
    rect: [155.0, 83.0, 30.0, 12.0],
    digits: 3,
    minus: false,
    range: [0, 500],
};
const ALARM_FIELD: Field = Field {
    rect: [155.0, 110.0, 30.0, 12.0],
    digits: 3,
    minus: false,
    range: [0, 500],
};

static HOVER: Mutex<Option<[f32; 2]>> = Mutex::new(None);

struct Station {
    dimension: String,
    pos: [i32; 3],
    radar: Radar,
    mask: u8,
    others: Option<Vec<Contact>>,
    names: Vec<String>,
    spin: i32,
    dots: Vec<i32>,
    dot_names: String,
}

static STATIONS: Mutex<Vec<Station>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Scan) {
        log::error!("rustbm:{BLOCK}: {error:?}");
    }
    machine::joins(r, &entity, CAPACITY);
    peripheral::register(r, &entity);
    machine::screen_only(r, BLOCK);
}

pub fn forget(dimension: &str) {
    if let Ok(mut all) = STATIONS.lock() {
        all.retain(|station| station.dimension != dimension);
    }
}

struct Scan;

#[mod_api::horizon_part]
impl BlockPart for Scan {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        super::launcher::refuse(level, [x, y, z], &cells_above([x, y, z]), true)
    }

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
            let emit_all = !machine::flag(&entity.nbt, EMIT_ALL);
            machine::set_flag(&mut entity.nbt, EMIT_ALL, emit_all);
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

    fn block_signal(&self, _: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(bit) = FACES.iter().position(|face| *face == event.face) else {
            return;
        };
        if mask_at(event.dimension.key().id(), pos) & (1 << bit) != 0 {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Scan {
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
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(home) = machine::home(&event.entity.nbt) {
            drop_station(&home, pos);
        }
        machine::clear_built(&event.entity.nbt, cells_above(pos));
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = event.entity.nbt.clone();
        let (spin, dots, names) = view_at(event.pos);
        machine::set_int(&mut tag, SPIN, spin);
        tag.insert(DOTS.into(), Tag::IntArray(dots));
        tag.insert(DOT_NAMES.into(), Tag::String(names.as_str().into()));
        Some(tag)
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
        if field::click(host, &[SAFETY_FIELD, ALARM_FIELD], event.at) {
            return None;
        }
        let [x, y] = event.at;
        if (x - CENTRE[0]).abs() <= MAP
            && (y - CENTRE[1]).abs() <= MAP
            && let Ok(mut hover) = HOVER.lock()
        {
            *hover = Some(event.at);
        }
        None
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some((index, c)) = field::split(event.context.id) else {
            return;
        };
        let (key, field, default) = match index {
            0 => (SAFETY, &SAFETY_FIELD, Settings::default().safety),
            1 => (ALARM, &ALARM_FIELD, Settings::default().alarm),
            _ => return,
        };
        let value = field::edit(saved(&event.entity.nbt, key, default), field, c);
        machine::set_int(&mut event.entity.nbt, key, value);
        if let Some(mut game) = Game::new(host) {
            game.sync(event.context.pos);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let nbt = behind(host, event.pos).unwrap_or_default();
        let pos = event.pos.unwrap_or_default();
        let joules = machine::joules(&nbt);
        let (colour, status) = if machine::disabled(&nbt) {
            (DARK_RED, "Disabled!")
        } else if joules >= REQUIRED_WATTS {
            (GREEN, "Radar On!")
        } else {
            (DARK_RED, "No Electricity!")
        };
        let spin = machine::int(&nbt, SPIN) as f32 / 100.0;
        let dots = dots_of(&nbt);
        let names = match nbt.get(&DOT_NAMES.into()) {
            Some(Tag::String(text)) => text.to_string_lossy().to_string(),
            _ => String::new(),
        };
        let hover = HOVER.lock().ok().and_then(|hover| *hover);
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        ring(&mut page, MAP / 3.0, RING);
        ring(&mut page, MAP * 2.0 / 3.0, RING);
        ring(&mut page, MAP, RING);
        ray(&mut page, spin, SWEEP);

        let mut under = None;
        for (index, v) in dots.into_iter().enumerate() {
            let dx = ((v >> 12) & 0x3FF) - 512;
            let dz = ((v >> 2) & 0x3FF) - 512;
            let kind = (v & 3) as usize;
            let at = [
                CENTRE[0] + dx as f32 / RADIUS,
                CENTRE[1] - dz as f32 / RADIUS,
            ];
            page.fill([at[0], at[1], 2.0, 2.0], DOT_COLOURS[kind.min(2)]);
            if let Some(mouse) = hover {
                let reach = DOT_REACH[kind.min(2)];
                if (mouse[0] - at[0]).abs() <= reach && (mouse[1] - at[1]).abs() <= reach {
                    under.get_or_insert(index);
                }
            }
        }
        let (x, z) = match hover {
            Some(mouse) => {
                let dx = (mouse[0] - CENTRE[0]) as i32;
                let dy = (mouse[1] - CENTRE[1]) as i32;
                (
                    pos[0] + (dx as f32 * RADIUS) as i32,
                    pos[2] - (dy as f32 * RADIUS) as i32,
                )
            }
            None => (pos[0], pos[2]),
        };
        let (info, aim) = under
            .and_then(|index| names.lines().nth(index))
            .and_then(|line| line.split_once('\t'))
            .unwrap_or_default();
        page.text("Radar Station", [98.0, 6.0], GREY);
        page.text("Coordinates:", [155.0, 18.0], LABEL);
        page.text(&format!("X: {x} Z: {z}"), [155.0, 30.0], LABEL);
        page.text(info, [155.0, 42.0], GOLD);
        page.text(aim, [155.0, 54.0], DARK_RED);
        page.text("Safe Zone:", [155.0, 70.0], LABEL);
        field::draw(
            &mut page,
            host,
            0,
            &SAFETY_FIELD,
            saved(&nbt, SAFETY, Settings::default().safety),
        );
        page.text("Blocks", [190.0, 85.0], LABEL);
        page.text("Alarm Range:", [155.0, 98.0], LABEL);
        field::draw(
            &mut page,
            host,
            1,
            &ALARM_FIELD,
            saved(&nbt, ALARM, Settings::default().alarm),
        );
        page.text("Blocks", [190.0, 112.0], LABEL);
        page.text(
            &format!("{:.0} W", REQUIRED_WATTS * 20.0),
            [155.0, 128.0],
            LABEL,
        );
        page.text(&format!("{VOLTS:.0} V"), [155.0, 138.0], LABEL);
        page.text(status, [155.0, 150.0], colour);
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    if !machine::flag(&entity.nbt, BUILT) {
        if !build(game, pos) {
            return;
        }
        machine::set_flag(&mut entity.nbt, BUILT, true);
        machine::set_home(&mut entity.nbt, game.level.dimension_id());
    }
    machine::count_down(&mut entity.nbt);
    let disabled = machine::disabled(&entity.nbt);
    let watts = machine::joules(&entity.nbt);
    let powered = !disabled && watts >= REQUIRED_WATTS;
    let level = game.level;
    let mut station = take(level.dimension_id(), pos);
    station.radar.settings = settings(&entity.nbt);
    let before = station.mask;
    let due = (game.game_time() + phase(pos)).rem_euclid(PERIOD) == 0;
    if !powered {
        station.others = None;
    } else if station.others.is_none() || due {
        let (others, names) = scan_others(game, pos);
        station.others = Some(others);
        station.names = names;
    }
    let mut contacts = Vec::new();
    let mut names = Vec::new();
    if powered {
        let flying = missile::tracked(&station.dimension);
        contacts.extend(flying.iter().map(contact));
        contacts.extend_from_slice(station.others.as_deref().unwrap_or(&[]));
        names.extend(flying.iter().map(|m| missile::label(m.item)));
        names.extend_from_slice(&station.names);
    }
    if station.radar.tick(pos, watts, disabled, &contacts) {
        machine::set_joules(&mut entity.nbt, watts - REQUIRED_WATTS);
    }
    (station.dots, station.dot_names) = if powered {
        dots(&station.radar, pos, &contacts, &names)
    } else {
        Default::default()
    };
    station.spin = (station.radar.spin() * 100.0) as i32;
    station.mask = mask_of(&station.radar, pos, watts > 0.0);
    let changed = station.mask != before;
    put(station);
    if changed {
        game.native_update_signal_neighbors(pos);
    }
    if due {
        game.sync(pos);
    }
}

fn cells_above(pos: [i32; 3]) -> Vec<[i32; 3]> {
    let [x, y, z] = pos;
    (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| [x + dx, y + 1, z + dz]))
        .collect()
}

fn build(game: &mut Game, pos: [i32; 3]) -> bool {
    let cells = cells_above(pos);
    let free = cells.iter().all(|&cell| {
        let block = game.native_block(cell);
        block == AIR || block == FILLER
    });
    if !free {
        return false;
    }
    for cell in cells {
        if game.native_block(cell) == AIR {
            game.set_block(cell, FILLER);
        }
    }
    true
}

fn settings(nbt: &Compound) -> Settings {
    let mut settings = Settings {
        emit_all: machine::flag(nbt, EMIT_ALL),
        ..Settings::default()
    };
    if nbt.get(&SAFETY.into()).is_some() {
        settings.set_safety(f64::from(machine::int(nbt, SAFETY)));
    }
    if nbt.get(&ALARM.into()).is_some() {
        settings.set_alarm(f64::from(machine::int(nbt, ALARM)));
    }
    settings
}

fn saved(nbt: &Compound, key: &str, default: f64) -> i32 {
    if nbt.get(&key.into()).is_some() {
        machine::int(nbt, key)
    } else {
        default as i32
    }
}

fn missiles(dimension: &str) -> Vec<Contact> {
    missile::tracked(dimension).iter().map(contact).collect()
}

fn contact(missile: &missile::Tracked) -> Contact {
    Contact::Missile {
        at: missile.pos,
        target: missile.target,
        flying: true,
    }
}

fn scan_others(game: &mut Game, pos: [i32; 3]) -> (Vec<Contact>, Vec<String>) {
    let level = game.level;
    let mut found = Vec::new();
    for player in game.host.players().server_players() {
        let host: &dyn ServerHost = &*game.host;
        if !player
            .level(host)
            .is_some_and(|at| at.dimension() == level.dimension())
        {
            continue;
        }
        let Some(at) = player.entity().position(host) else {
            continue;
        };
        let hidden = player
            .inventory_slots(host)
            .unwrap_or_default()
            .iter()
            .any(|(_, stack)| HIDING.contains(&&*stack.item().id(host)));
        let name = player.name(host).unwrap_or_default();
        found.push((Contact::Player { at, hidden }, name));
    }
    let own = Contact::Radar {
        at: pos.map(f64::from),
        live: true,
    };
    found.push((own, "Radar Station".into()));
    for (min, max) in tile_boxes(pos) {
        for tile in level
            .block_entities(game.host, min, max)
            .unwrap_or_default()
        {
            if tile.pos == pos {
                continue;
            }
            let at = tile.pos.map(f64::from);
            let host: &dyn ServerHost = &*game.host;
            if tile.id == TYPE {
                let live = host
                    .block_entity(level, tile.pos)
                    .and_then(|entity| entity.data(host))
                    .is_some_and(|nbt| !machine::disabled(&nbt) && machine::joules(&nbt) > 0.0);
                found.push((Contact::Radar { at, live }, "Radar Station".into()));
            } else if tile.id == EMP_TOWER {
                found.push((Contact::Tower { at }, "EMP Tower".into()));
            }
        }
    }
    found.into_iter().unzip()
}

fn tile_boxes(pos: [i32; 3]) -> Vec<([i32; 3], [i32; 3])> {
    let reach = SCAN_RANGE as i32;
    let (x_hi, z_hi) = (pos[0] + reach, pos[2] + reach);
    let mut boxes = Vec::new();
    let mut x = pos[0] - reach;
    while x <= x_hi {
        let x1 = (x + STRIP - 1).min(x_hi);
        let mut z = pos[2] - reach;
        while z <= z_hi {
            let z1 = (z + STRIP - 1).min(z_hi);
            boxes.push(([x, Y_MIN, z], [x1 + 1, Y_MAX, z1 + 1]));
            z = z1 + 1;
        }
        x = x1 + 1;
    }
    boxes
}

fn phase(pos: [i32; 3]) -> i64 {
    (i64::from(pos[0]) * 7 + i64::from(pos[2]) * 13 + i64::from(pos[1])).rem_euclid(PERIOD)
}

fn facing(face: Direction) -> Facing {
    match face {
        Direction::Down => Facing::Down,
        Direction::Up => Facing::Up,
        Direction::North => Facing::North,
        Direction::South => Facing::South,
        Direction::West => Facing::West,
        Direction::East => Facing::East,
    }
}

fn mask_of(radar: &Radar, pos: [i32; 3], live: bool) -> u8 {
    FACES
        .iter()
        .enumerate()
        .filter(|(_, face)| radar.emits(pos, live, facing(**face)))
        .fold(0, |mask, (bit, _)| mask | (1 << bit))
}

fn dots(
    radar: &Radar,
    pos: [i32; 3],
    contacts: &[Contact],
    names: &[String],
) -> (Vec<i32>, String) {
    let threats = radar.threats();
    radar
        .shown()
        .iter()
        .filter_map(|&i| Some((contacts.get(i)?, names.get(i)?)))
        .take(MAX_DOTS)
        .map(|(contact, name)| {
            let (at, colour, target) = match contact {
                Contact::Missile { at, target, .. } => {
                    (at, i32::from(!threats.contains(at)), *target)
                }
                Contact::Player { at, .. } => (at, 1, None),
                Contact::Tower { at } | Contact::Radar { at, .. } => (at, 2, None),
            };
            let dx = (at[0] - f64::from(pos[0])).round() as i32;
            let dz = (at[2] - f64::from(pos[2])).round() as i32;
            let aim = target.map_or_else(String::new, |t| {
                format!("({}, {})", t[0].floor() as i32, t[2].floor() as i32)
            });
            (pack(dx, dz, colour), format!("{name}\t{aim}\n"))
        })
        .unzip()
}

fn pack(dx: i32, dz: i32, colour: i32) -> i32 {
    ((dx + 512) << 12) | ((dz + 512) << 2) | colour
}

fn view_at(pos: [i32; 3]) -> (i32, Vec<i32>, String) {
    STATIONS
        .lock()
        .ok()
        .and_then(|all| {
            all.iter()
                .find(|s| s.pos == pos)
                .map(|s| (s.spin, s.dots.clone(), s.dot_names.clone()))
        })
        .unwrap_or_default()
}

fn dots_of(nbt: &Compound) -> Vec<i32> {
    match nbt.get(&DOTS.into()) {
        Some(Tag::IntArray(values)) => values.clone(),
        _ => Vec::new(),
    }
}

fn ring(page: &mut Page<'_>, radius: f32, colour: u32) {
    for step in 0..180 {
        let angle = (step as f32 * 2.0).to_radians();
        let at = [
            CENTRE[0] + radius * angle.sin(),
            CENTRE[1] - radius * angle.cos(),
        ];
        page.fill([at[0], at[1], 1.0, 1.0], colour);
    }
}

fn ray(page: &mut Page<'_>, degrees: f32, colour: u32) {
    let angle = degrees.to_radians();
    for step in 1..=MAP as i32 {
        let r = step as f32;
        let at = [CENTRE[0] + r * angle.sin(), CENTRE[1] - r * angle.cos()];
        page.fill([at[0], at[1], 1.0, 1.0], colour);
    }
}

fn mask_at(dimension: &str, pos: [i32; 3]) -> u8 {
    STATIONS.lock().map_or(0, |all| {
        all.iter()
            .find(|s| s.pos == pos && s.dimension == dimension)
            .map_or(0, |s| s.mask)
    })
}

fn take(dimension: &str, pos: [i32; 3]) -> Station {
    let found = STATIONS.lock().ok().and_then(|mut all| {
        let index = all
            .iter()
            .position(|s| s.pos == pos && s.dimension == dimension)?;
        Some(all.swap_remove(index))
    });
    found.unwrap_or_else(|| Station {
        dimension: dimension.to_string(),
        pos,
        radar: Radar::default(),
        mask: 0,
        others: None,
        names: Vec::new(),
        spin: 0,
        dots: Vec::new(),
        dot_names: String::new(),
    })
}

fn put(station: Station) {
    if let Ok(mut all) = STATIONS.lock() {
        all.push(station);
    }
}

fn drop_station(dimension: &str, pos: [i32; 3]) {
    if let Ok(mut all) = STATIONS.lock() {
        all.retain(|s| s.pos != pos || s.dimension != dimension);
    }
}

fn behind(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Compound> {
    let level = host.client_session().client_level()?;
    host.block_entity(level, pos?)?.data(host)
}
