//! The multiblock farm on the engine. The plain block inside its lowest corner runs the whole;
//! every part keeps where that is.

use super::machines::{PipeRules, pipe_items, save_slots};
use super::old_farms::Field;
use super::power::{ENERGY, Store, energy};
use super::{circuits, held, loose};
use fo::circuits::{Board, Socket};
use fo::farm::controller::{
    CAN, Climate, Farm, GEARBOX, Gearbox, PRODUCTS, Part, SLOTS, TANK, Trouble, factors, shape,
};
use fo::farm::logic::Way;
use fo::genetics::climate::{self, Humidity, Temperature};
use fo::machines::recipes;
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_core::util::XorShift64;
use rekkit_hooks::page::Page;
use rekkit_hooks::power::MJ;
use rekkit_hooks::rf::RF;
use rekkit_hooks::{Entity, Game, machine};
use std::sync::atomic::{AtomicU8, Ordering};

type Pos = [i32; 3];

const HOME: &str = "home";
const PARTS: &str = "parts";
const TEXTURE: &str = "texture";
const WIDTH: f32 = 216.0;
const HEIGHT: f32 = 220.0;

/// What a formed farm is made of: its size and its gearboxes, hatches and control blocks.
type Parts = ([i32; 2], [Vec<Pos>; 3]);

pub fn register(r: &mut dyn Registrar) {
    for part in Part::ALL {
        let name = part.name();
        let id = format!("forestry:{name}");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, FarmBlock(part)) {
            log::error!("{id}: {error:?}");
        }
        match part {
            Part::Basic => {
                let block = r.block_key(&id);
                r.block_container(
                    &block,
                    ModContainer {
                        slots: SLOTS,
                        menu: Some(id.as_str().into()),
                        inputs: (0..PRODUCTS.start).chain(PRODUCTS.end..SLOTS).collect(),
                        outputs: PRODUCTS.collect(),
                        faces: std::array::from_fn(|_| (0..SLOTS).collect()),
                    },
                );
                r.menu_part(&id, FarmSlots);
                let mut tanks = ModFluidTanks::default();
                tanks.tanks = vec![TANK as i32];
                tanks.inputs = vec![0];
                tanks.outputs = vec![0];
                tanks.faces = std::array::from_fn(|_| vec![0]);
                tanks.filters = vec![vec!["minecraft:water".into()]];
                r.block_fluids(&block, tanks);
                // Only a hatch and a valve let pipes in.
                r.block_entity_capability_before_game(&ITEMS, &entity, |host, at| {
                    pipe_items(Hatch { open: false }, host, at)
                });
                r.block_entity_capability_before_game(&FLUIDS, &entity, |_, at| {
                    let shut = at.side.is_some();
                    shut.then(|| Box::new(NoTank) as Box<dyn ResourceHandler<FluidResource>>)
                });
            }
            Part::Hatch => r.block_entity_capability(&ITEMS, &entity, |host, mut at| {
                at.pos = home(&mut Game::at(host, at.level), at.pos)?;
                pipe_items(Hatch { open: true }, host, at)
            }),
            Part::Valve => r.block_entity_capability(&FLUIDS, &entity, |host, at| {
                let home = home(&mut Game::at(host, at.level), at.pos)?;
                let tank = at.level.capability(host, &FLUIDS, home, None)?;
                Some(Box::new(Valve(tank)))
            }),
            Part::Gearbox => {
                let store = |at| Store {
                    at,
                    capacity: GEARBOX.0,
                    max_in: GEARBOX.1,
                };
                r.block_entity_capability(&MJ, &entity, move |_, at| Some(Box::new(store(at))));
                r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(store(at))));
            }
            Part::Band | Part::Control => {}
        }
    }
}

fn add([x, y, z]: Pos, [dx, dy, dz]: Pos) -> Pos {
    [x + dx, y + dy, z + dz]
}

/// Each block's own offset in the clock (`TileForestry.tickCount`).
fn turn([x, y, z]: Pos) -> i64 {
    i64::from(x * 31 + y * 17 + z * 7).rem_euclid(256)
}

/// Whether the blocks a farm run by the block at `pos` may touch are loaded.
fn loaded(game: &Game, [x, y, z]: Pos) -> bool {
    let steps = [-16, 0, 16, 20];
    let mut all = steps
        .iter()
        .flat_map(|dx| steps.map(|dz| [x + dx, y, z + dz]));
    all.all(|at| game.is_loaded(at))
}

/// The block that runs the formed farm which the block at `pos` is part of.
fn home(game: &mut Game, pos: Pos) -> Option<Pos> {
    let get = |other: &mut rekkit_hooks::game::Other| machine::get::<Pos>(&other.nbt, HOME);
    let home = game.native_with_mod_block_entity(pos, get)??;
    if !game.is_loaded(home) || game.native_block(home) != "forestry:farm_basic" {
        return None;
    }
    let get = |other: &mut rekkit_hooks::game::Other| machine::get::<Parts>(&other.nbt, PARTS);
    let ([wide, long], _) = game.native_with_mod_block_entity(home, get)??;
    let [x, y, z] = std::array::from_fn(|i| pos[i] - home[i] + 1);
    let inside = (0..wide).contains(&x) && (0..4).contains(&y) && (0..long).contains(&z);
    inside.then_some(home)
}

/// Tells every part of a whole farm where its controller is, and dresses the band.
fn form(game: &mut Game, pos: Pos, size: [i32; 2], entity: &mut Entity) -> Parts {
    let low = pos.map(|v| v - 1);
    let mut found: [Vec<Pos>; 3] = Default::default();
    let cells =
        (0..size[0]).flat_map(|x| (0..4).flat_map(move |y| (0..size[1]).map(move |z| [x, y, z])));
    for cell in cells {
        let at = add(low, cell);
        let part = Part::of(&game.native_block(at));
        match part {
            Some(Part::Gearbox) => found[0].push(at),
            Some(Part::Hatch) => found[1].push(at),
            Some(Part::Control) => found[2].push(at),
            // A block that once ran a farm may still hold items: it is not swapped.
            Some(Part::Basic)
                if cell[1] == 2 && game.item_slots(at).iter().all(Option::is_none) =>
            {
                swap(game, at, "forestry:farm_band");
            }
            _ => {}
        }
        if at != pos {
            game.native_with_mod_block_entity(at, |other| {
                machine::put(&mut other.nbt, HOME, &pos);
            });
        }
    }
    machine::put(&mut entity.nbt, HOME, &pos);
    (size, found)
}

/// Another plain part of the same brick.
fn swap(game: &mut Game, at: Pos, block: &str) {
    let texture = game.native_block_property(at, TEXTURE);
    let texture = texture.as_deref().unwrap_or("stone_bricks");
    game.set_block_with(at, block, &[(TEXTURE, texture)]);
}

/// The sides that redstone at a control block stops: at its top or its foot all of them.
fn stopped(game: &Game, controls: &[Pos]) -> [bool; 4] {
    let mut stopped = [false; 4];
    for &at in controls {
        let ends = game.signal(add(at, [0, 1, 0]), Side::Up)
            || game.signal(add(at, [0, -1, 0]), Side::Down);
        for way in Way::ALL {
            let side = match way {
                Way::North => Side::North,
                Way::East => Side::East,
                Way::South => Side::South,
                Way::West => Side::West,
            };
            stopped[way as usize] |= ends || game.signal(add(at, way.step(1)), side);
        }
    }
    stopped
}

/// One stack of products goes into what stands under a hatch (`TileFarmHatch`).
fn hand_out(game: &mut Game, hatch: Pos, farm: &mut Farm) {
    let below = add(hatch, [0, -1, 0]);
    if Part::of(&game.native_block(below)).is_some() {
        return;
    }
    for slot in &mut farm.slots[PRODUCTS] {
        let Some(stack) = slot else {
            continue;
        };
        let left = game.native_insert_item(below, Direction::Up, loose(stack));
        let left = left.map_or(0, |left| left.count);
        if left < stack.count {
            stack.count = left;
            if left == 0 {
                *slot = None;
            }
            return;
        }
    }
}

/// Empties a full can of water into the tank.
fn drain(farm: &mut Farm) {
    let Some(can) = &mut farm.slots[CAN] else {
        return;
    };
    let Some((fluid, empty)) = recipes::contents(&can.item_id) else {
        return;
    };
    if fluid.fluid_id != "minecraft:water" || farm.water + fluid.amount_mb > TANK {
        return;
    }
    // A stack keeps its place; only the last one leaves its empty container.
    can.count -= 1;
    farm.water += fluid.amount_mb;
    if can.count == 0 {
        farm.slots[CAN] = empty.map(|item| Held::new(&item, 1));
    }
}

fn run(game: &mut Game, pos: Pos, entity: &mut Entity, (size, found): &Parts) {
    let mut farm: Farm = machine::load(&entity.nbt).unwrap_or_default();
    farm.low = pos.map(|v| v - 1);
    farm.size = *size;
    farm.board = circuits::board(&entity.nbt);
    let slots = entity.items.iter();
    farm.slots = slots
        .map(|item| item.as_ref().map(|item| held(game, item)))
        .collect();
    farm.slots.resize(SLOTS, None);
    let before = farm.slots.clone();
    farm.water = machine::tank(&entity.nbt, 0, TANK).amount_mb();

    let clock = game.game_time();
    if (clock + turn(pos)) % 20 == 0 {
        drain(&mut farm);
    }
    let biome = game.level.biome_at(&*game.host, pos);
    let (temperature, humidity) = biome.map_or((0.5, 0.5), |id| climate::of_biome(&id));
    let climate = Climate {
        temperature,
        humidity,
    };
    let [gears, hatches, controls] = found;
    let mut powered = false;
    for &gear in gears {
        let ready = game.native_with_mod_block_entity(gear, |other| {
            let mut rf = energy(&other.nbt);
            powered |= rf > 0;
            let mut state: Gearbox = machine::load(&other.nbt).unwrap_or_default();
            let ready = state.tick(&mut rf, clock + turn(gear));
            other.nbt.insert(ENERGY.into(), Tag::Int(rf));
            machine::store(&mut other.nbt, &state);
            ready
        });
        if ready != Some(true) {
            continue;
        }
        let stopped = stopped(game, controls);
        let seed = clock.unsigned_abs() ^ (turn(gear).unsigned_abs() << 32) ^ 0x5DEE_CE66;
        let mut field = Field {
            game: &mut *game,
            random: super::rolls(seed),
        };
        let worked = farm.work(&mut field, climate, stopped);
        game.native_with_mod_block_entity(gear, |other| {
            let mut state: Gearbox = machine::load(&other.nbt).unwrap_or_default();
            state.done(worked);
            machine::store(&mut other.nbt, &state);
        });
    }
    farm.tick(game.native_weather().0 > 0.2, powered);
    for &hatch in hatches {
        if (clock + turn(hatch)) % 40 == 0 {
            hand_out(game, hatch, &mut farm);
        }
    }

    entity.data = shown(&farm, climate);
    save_slots(game, entity, &before, &farm.slots);
    let mut tank = FluidTank::new(TANK);
    if farm.water > 0 {
        tank.fill(FluidStack::new("minecraft:water", farm.water), true);
    }
    machine::set_tanks(&mut entity.nbt, &[&tank]);
    machine::store(&mut entity.nbt, &farm);
}

/// The numbers of the screen: the tank, the fertilizer, the climate, the hydration, the troubles.
fn shown(farm: &Farm, climate: Climate) -> Vec<i32> {
    const FULL: i32 = 1200;
    let percent = |part: f32| (part * 100.0).round() as i32;
    let [heat, humid, rain] = factors(climate, farm.dry());
    let troubles = Trouble::ALL.iter().enumerate();
    let troubles = troubles.filter(|(_, trouble)| farm.troubles.contains(trouble));
    let mut numbers = vec![
        (farm.water * 58 / TANK) as i32,
        (farm.fertilizer * 16 / FULL).clamp(0, 16),
        percent(climate.temperature),
        percent(climate.humidity),
        percent(heat),
        percent(humid),
        percent(rain),
        (farm.dry() as f32 / 2400.0).round() as i32,
        troubles.map(|(i, _)| 1 << i).sum(),
    ];
    numbers.extend(Board::codes(farm.board.as_ref()));
    numbers
}

fn tick(game: &mut Game, pos: Pos, entity: &mut Entity, part: Part) {
    let due = (game.game_time() + turn(pos)) % 20 == 0;
    if part == Part::Band && due {
        let home_loaded =
            machine::get::<Pos>(&entity.nbt, HOME).is_none_or(|at| game.is_loaded(at));
        if home_loaded && home(game, pos).is_none() {
            swap(game, pos, "forestry:farm_basic");
        }
        return;
    }
    if part != Part::Basic || !loaded(game, pos) {
        return;
    }
    let mut parts: Option<Parts> = machine::get(&entity.nbt, PARTS);
    if due {
        let low = pos.map(|v| v - 1);
        let size = shape(low, &|at| Part::of(&game.native_block(at)));
        match size {
            Some(size) => {
                let found = form(game, pos, size, entity);
                machine::put(&mut entity.nbt, PARTS, &found);
                parts = Some(found);
            }
            None => {
                entity.nbt.remove(&PARTS.into());
                parts = None;
            }
        }
    }
    if let Some(parts) = parts {
        run(game, pos, entity, &parts);
    }
}

struct FarmBlock(Part);

#[mod_api::horizon_part]
impl BlockPart for FarmBlock {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        let home = home(&mut game, event.click.pos)?;
        game.open_menu(home, player)
            .then_some(InteractionResult::Success)
    }

    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        event.connected = self.0 == Part::Control;
    }
}

/// Where the socket and the icons of the four sides are.
const SOCKET: [f32; 2] = [69.0, 40.0];
const SIDES: [(Way, [f32; 2]); 4] = [
    (Way::North, [69.0, 22.0]),
    (Way::South, [69.0, 58.0]),
    (Way::West, [51.0, 40.0]),
    (Way::East, [87.0, 40.0]),
];

fn over([x, y]: [f32; 2], [left, top]: [f32; 2], [w, h]: [f32; 2]) -> bool {
    (left..left + w).contains(&x) && (top..top + h).contains(&y)
}

#[mod_api::horizon_part]
impl BlockEntityPart for FarmBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = matches!(self.0, Part::Basic | Part::Band);
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(board) = event.entity.nbt.get(&circuits::BOARD.into()) {
            sent.insert(circuits::BOARD.into(), board.clone());
        }
        Some(sent)
    }

    /// The board in the socket falls out with the block that runs the farm.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(circuits::fallen(&event.entity.nbt));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let block = |[x, y]: [f32; 2], across: usize, count: usize| {
            (0..count).map(move |i| {
                let (row, column) = ((i / across) as f32, (i % across) as f32);
                Some([x + 18.0 * column, y + 18.0 * row])
            })
        };
        let slots = block([123.0, 22.0], 2, 6)
            .chain(block([164.0, 22.0], 2, 6))
            .chain(block([123.0, 86.0], 2, 4))
            .chain(block([164.0, 86.0], 2, 4))
            .chain([Some([63.0, 95.0]), Some([15.0, 95.0])]);
        Some(Screen {
            width: WIDTH,
            height: HEIGHT,
            slots: slots.collect(),
            inventory_x: 28.0,
            inventory_y: 138.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if let Some(tab) = tab_at(event.data, event.at).filter(|_| !event.right) {
            tab.toggle();
            return Some(100);
        }
        over(event.at, SOCKET, [16.0, 16.0]).then_some(0)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id == 0 {
            circuits::click(host, event, Socket::Farm);
        }
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(tab) = tab_at(event.data, event.at) {
            event.lines.push(tab.tooltip);
        }
        let farm = Farm::with(board_of(event.data));
        for (way, at) in SIDES {
            if over(event.at, at, [16.0, 16.0]) {
                event.lines.push(farm.logics()[way as usize].name().into());
            }
        }
        if over(event.at, SOCKET, [16.0, 16.0])
            && let Some(board) = &farm.board
        {
            event.lines.extend(circuits::lines(board));
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let value = |i: usize| event.data.get(i).copied().unwrap_or(0) as f32;
        let (water, fertilizer) = (value(0), value(1));
        let farm = Farm::with(board_of(event.data));
        let sheet = "forestry:gui/farm";
        let mut page = Page::new(event.draw, event.origin, sheet, [WIDTH, HEIGHT]);
        page.title("Farm", WIDTH, 6.0);
        page.fluid("minecraft:water", [15.0, 19.0 + 58.0], water);
        page.part([15.0, 19.0], [216.0, 18.0], [16.0, 60.0]);
        page.part(
            [81.0, 111.0 - fertilizer],
            [216.0, 17.0 - fertilizer],
            [4.0, fertilizer],
        );
        let icon = [0.0, 0.0, 16.0, 16.0];
        for (way, at) in SIDES {
            page.sprite(farm.logics()[way as usize].icon(), icon, at, None);
        }
        for tab in tabs(event.data) {
            tab.draw(&mut page);
        }
        if let Some(board) = &farm.board {
            circuits::draw(host, event.draw, event.origin, board, SOCKET);
        }
    }
}

/// The board in the socket, from the numbers of `shown`.
fn board_of(data: &[i32]) -> Option<Board> {
    Board::of_codes(data.get(9..15)?)
}

/// How big a tab is while it only shows its picture.
const CLOSED: [f32; 2] = [24.0, 24.0];

/// Which tab of a screen is open: the farm's have 1 to 7, the soldering iron's 8 to 10.
static OPEN: AtomicU8 = AtomicU8::new(0);

/// A tab beside the screen: a picture, or opened up its numbers.
pub struct Tab {
    id: u8,
    at: [f32; 2],
    size: [f32; 2],
    rgb: u32,
    icon: &'static str,
    title: &'static str,
    /// (from the left, label, number).
    lines: Vec<(f32, &'static str, String)>,
    pub tooltip: String,
}

/// `ClimateLedger` and `FarmLedger` at the right, an `ErrorLedger` for each trouble at the left.
fn tabs(data: &[i32]) -> Vec<Tab> {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let percent = |i: usize| format!("{} %", value(i));
    let part = |i: usize| value(i) as f32 / 100.0;
    let (heat, wet) = (Temperature::of(part(2)), Humidity::of(part(3)));
    let open = OPEN.load(Ordering::Relaxed);
    let size = |id: u8, size: [f32; 2]| if open == id { size } else { CLOSED };
    let climate = Tab {
        id: 1,
        at: [WIDTH, 8.0],
        size: size(1, [124.0, 72.0]),
        rgb: 0x35_A4FF,
        icon: match heat {
            Temperature::None => "forestry:item/habitat_ocean",
            Temperature::Icy => "forestry:item/habitat_snow",
            Temperature::Cold => "forestry:item/habitat_taiga",
            Temperature::Normal => "forestry:item/habitat_plains",
            Temperature::Warm => "forestry:item/habitat_jungle",
            Temperature::Hot => "forestry:item/habitat_desert",
            Temperature::Hellish => "forestry:item/habitat_nether",
        },
        title: "Climate",
        lines: vec![
            (22.0, "Temperature:", format!("{heat:?} {}", percent(2))),
            (22.0, "Humidity:", format!("{wet:?} {}", percent(3))),
        ],
        tooltip: format!("T: {heat:?} / H: {wet:?}"),
    };
    let overall = (part(4) * part(5) * part(6) * 100.0).round();
    let days = value(7) as f32 / 10.0;
    let farm = Tab {
        id: 2,
        at: [WIDTH, 8.0 + climate.size[1]],
        size: size(2, [124.0, 119.0]),
        rgb: 0x2C_A22C,
        icon: "minecraft:item/water_bucket",
        title: "Hydration",
        lines: vec![
            (10.0, "Heat:", percent(4)),
            (10.0, "Humidity:", percent(5)),
            (10.0, "Rainfall:", format!("{} ({days} d)", percent(6))),
            (10.0, "Overall:", format!("{overall} %")),
        ],
        tooltip: format!("{overall} % Hydration"),
    };
    let troubles = Trouble::ALL.into_iter().enumerate();
    let found = troubles.filter(|(i, _)| value(8) >> i & 1 != 0);
    let mut tabs = vec![climate, farm];
    tabs.extend(error_tabs(found.map(|(i, trouble)| {
        let icon = match trouble {
            Trouble::Power => "forestry:item/error_power",
            Trouble::Space => "forestry:item/error_space",
            Trouble::Fertilizer => "forestry:item/error_fertilizer",
            Trouble::Farmland => "forestry:item/error_farmland",
            Trouble::Water => "forestry:item/error_liquid",
        };
        (3 + i as u8, icon, trouble.text())
    })));
    tabs
}

/// An `ErrorLedger` for each (tab, icon, text), one under the other at a screen's left.
pub fn error_tabs(errors: impl Iterator<Item = (u8, &'static str, &'static str)>) -> Vec<Tab> {
    let open = OPEN.load(Ordering::Relaxed);
    let mut top = 8.0;
    errors
        .map(|(id, icon, title)| {
            let size = if open == id { [124.0, 30.0] } else { CLOSED };
            let at = [-size[0], top];
            top += size[1];
            Tab {
                id,
                at,
                size,
                rgb: 0xFF_3535,
                icon,
                title,
                lines: Vec::new(),
                tooltip: title.into(),
            }
        })
        .collect()
}

fn tab_at(data: &[i32], at: [f32; 2]) -> Option<Tab> {
    tabs(data).into_iter().find(|tab| tab.holds(at))
}

impl Tab {
    pub fn holds(&self, at: [f32; 2]) -> bool {
        over(at, self.at, self.size)
    }

    /// A click opens the tab, or closes it again.
    pub fn toggle(&self) {
        let was = OPEN.load(Ordering::Relaxed);
        OPEN.store(if was == self.id { 0 } else { self.id }, Ordering::Relaxed);
    }

    pub fn draw(&self, page: &mut Page) {
        let ([x, y], [w, h]) = (self.at, self.size);
        super::screens::tab(page, self.at, self.size, self.rgb);
        page.sprite(self.icon, [0.0, 0.0, 16.0, 16.0], [x + 3.0, y + 4.0], None);
        if w <= 24.0 || h <= 24.0 {
            return;
        }
        let mut shadowed = |text: &str, [x, y]: [f32; 2], rgb: u32| {
            page.text(text, [x + 1.0, y + 1.0], (rgb & 0xFC_FCFC) >> 2);
            page.text(text, [x, y], rgb);
        };
        shadowed(self.title, [x + 22.0, y + 8.0], 0xE1_C92F);
        for (i, (left, label, _)) in self.lines.iter().enumerate() {
            shadowed(label, [x + left, y + 20.0 + i as f32 * 24.0], 0xAA_AFB8);
        }
        for (i, (left, _, value)) in self.lines.iter().enumerate() {
            page.text(value, [x + left, y + 32.0 + i as f32 * 24.0], 0);
        }
    }
}

/// What a player may put in each slot: what the board's logics use.
struct FarmSlots;

/// The tags alone, for the slot rules: nothing else of the world counts there.
struct Tags<'a>(&'a dyn Host);

impl fo::farm::World for Tags<'_> {
    fn block(&self, _: Pos) -> String {
        String::new()
    }
    fn property(&self, _: Pos, _: &str) -> Option<String> {
        None
    }
    fn tagged(&self, _: Pos, _: &str) -> bool {
        false
    }
    fn item_tagged(&self, item: &str, tag: &str) -> bool {
        let tags = self.0.tags();
        let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
        let item = rekkit_hooks::game::known_key(item);
        item.zip(key)
            .and_then(|(item, key)| tags.is_in_tag(item, key))
            == Some(true)
    }
    fn max_stack(&self, _: &str) -> u32 {
        64
    }
    fn unbreakable(&self, _: Pos) -> bool {
        true
    }
    fn set(&mut self, _: Pos, _: &str, _: &[(&str, &str)]) -> bool {
        false
    }
    fn destroy(&mut self, _: Pos) {}
    fn drops(&mut self, _: Pos) -> Vec<Held> {
        Vec::new()
    }
    fn spawn(&mut self, _: Pos, _: Held) {}
    fn loose(&self, _: Pos, _: Pos) -> Vec<(u64, Held)> {
        Vec::new()
    }
    fn pick_up(&mut self, _: u64) -> bool {
        false
    }
    fn random(&mut self, _: u32) -> u32 {
        0
    }
    fn top(&self) -> i32 {
        0
    }
}

#[mod_api::horizon_part]
impl MenuPart for FarmSlots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let player = event.context.player.and_then(|id| host.player(id));
        let level = player.and_then(|player| player.level(host));
        let entity = level
            .zip(event.context.pos)
            .and_then(|(level, pos)| host.block_entity(level, pos)?.data(host));
        let farm = Farm::with(entity.and_then(|nbt| circuits::board(&nbt)));
        let key = event.stack.item();
        let id = key.id(host).to_string();
        rekkit_hooks::game::remember(&id, key);
        event.may_place &= farm.accepts(&Tags(host), event.slot, &id);
    }
}

/// The farm's slots as pipes see them: only a hatch lets them in.
struct Hatch {
    open: bool,
}

impl PipeRules for Hatch {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        if !self.open {
            return false;
        }
        let mut game = Game::at(host, at.level);
        let board = game.native_with_mod_block_entity(at.pos, |other| circuits::board(&other.nbt));
        let farm = Farm::with(board.flatten());
        let id = game.item_id(item);
        let field = Field {
            game: &mut game,
            random: XorShift64::new(1),
        };
        farm.accepts(&field, slot, &id)
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, slot: usize, _: ItemKey) -> bool {
        self.open && PRODUCTS.contains(&slot)
    }
}

/// The farm's tank behind a valve.
struct Valve(Capability<dyn ResourceHandler<FluidResource>>);

impl ResourceHandler<FluidResource> for Valve {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.0.size(host)
    }
    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        self.0.resource(host, index)
    }
    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.0.amount(host, index)
    }
    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> u32 {
        self.0.capacity(host, index, resource)
    }
    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        self.0.insert(host, tx, index, resource, amount)
    }
    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        self.0.extract(host, tx, index, resource, amount)
    }
}

/// A side of a farm block that is no valve: nothing flows there.
struct NoTank;

impl ResourceHandler<FluidResource> for NoTank {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        0
    }
    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        None
    }
    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        0
    }
    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        0
    }
    fn insert(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
}
