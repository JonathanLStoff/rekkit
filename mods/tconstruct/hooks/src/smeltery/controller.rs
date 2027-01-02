use super::{CONTROLLER, MASTER, cell, facing_of, horizontal};
use ex::smeltery::{alloys, melting, structure, tank::Tank};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const SCAN_EVERY: i64 = 20;
const MOB_EVERY: i64 = 60;
const VIEW_EVERY: i64 = 10;
const VIEW_REACH: f64 = 8.0;
const PROGRESS: u32 = 0xFFFF_8000;
const SLOTS: u32 = structure::MELTING_SLOT_LIMIT;
const PAGE_SLOTS: u32 = 24;
const COLS: u32 = 3;
const PAGES: usize = SLOTS.div_ceil(PAGE_SLOTS) as usize;
const SIZE: [f32; 2] = [176.0, 246.0];
const INVENTORY_Y: f32 = 162.0;
const LIST_TOP: f32 = 18.0;
const ROW_H: f32 = 18.0;
const ROWS: usize = 6;
const FLUID_X: f32 = 68.0;
const TURN_BASE: i32 = 100;
const BABY_MB: u32 = 5;
const HEAT_EVERY: i64 = 4;
const FRAME: u32 = 0xFF8B_8B8B;
const LAVA: &str = "minecraft:lava";
const STATE: &str = "state";
const TEXTURE: &str = "tconstruct:gui/smeltery";
fn menu_id(page: u32) -> String {
    format!("tconstruct:smeltery_{page}")
}

#[derive(Default, Serialize, Deserialize)]
pub struct Saved {
    formed: bool,
    capacity: u32,
    slots: u32,
    burn: u32,
    fuel_heat: u32,
    heat: Vec<u32>,
    fluids: Vec<(String, u32)>,
    lava: Vec<[i32; 3]>,
    drains: Vec<[i32; 3]>,
    inner: [[i32; 3]; 2],
    ejected: Option<u32>,
}

impl Saved {
    fn tank(&self) -> Tank {
        Tank {
            capacity: self.capacity,
            fluids: self.fluids.clone(),
        }
    }

    fn keep(&mut self, tank: Tank) {
        self.fluids = tank.fluids;
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(CONTROLLER);
    let entity = r
        .block_entity_type("smeltery_controller")
        .blocks(&["smeltery_controller"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ControllerBlock) {
        log::error!("{CONTROLLER}: {error:?}");
    }
    for page in 0..PAGES as u32 {
        r.menu_part(&menu_id(page), PageMenu(page));
    }
    r.block_entity_capability_before_game(&FLUIDS, &entity, |_, at| Some(Box::new(Molten(at))));
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS as usize,
            menu: Some(menu_id(0)),
            inputs: Vec::new(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| Vec::new()),
        },
    );
}

static SMELTERY_VIEW: OwnerAttachmentType<Compound> = OwnerAttachmentType::new(
    "tconstruct",
    "smeltery_view",
    Compound::default,
    AttachmentCodec {
        encode: |view| Ok(view.clone()),
        decode: |view| Ok(view.clone()),
    },
);

fn view_of(game: &Game, pos: [i32; 3], state: &Saved, items: &[Option<ItemStack>]) -> Compound {
    let mut view = Compound::default();
    machine::store(&mut view, state);
    view.insert("pos".into(), Tag::IntArray(pos.to_vec()));
    let progress = (0..state.slots)
        .map(|slot| {
            let Some(melt) = meltable(game, items, slot) else {
                return 0;
            };
            let target = melting::melt_point(&melt).max(1) * melting::HEAT_SCALE;
            let heat = state.heat.get(slot as usize).copied().unwrap_or(0);
            (heat.saturating_mul(100) / target).min(100) as i32
        })
        .collect();
    view.insert("progress".into(), Tag::IntArray(progress));
    view
}

static VIEW: Mutex<Option<Compound>> = Mutex::new(None);

pub fn client_tick(host: &mut dyn ClientHost) {
    let uuid = host.local_player().map(|player| player.uuid());
    let view = uuid.and_then(|uuid| {
        SMELTERY_VIEW
            .key()
            .get_existing(host, Holder::Player(uuid))
            .ok()
            .flatten()
    });
    if let Ok(mut cached) = VIEW.lock() {
        *cached = view;
    }
}

fn client_view() -> Option<Compound> {
    VIEW.lock().ok()?.clone()
}

fn near(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> bool {
    let Some(at) = player.entity().position(host) else {
        return false;
    };
    let center = pos.map(|c| f64::from(c) + 0.5);
    let dist: f64 = at.iter().zip(center).map(|(a, b)| (a - b) * (a - b)).sum();
    dist <= VIEW_REACH * VIEW_REACH
}

fn viewer(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> bool {
    near(host, player, pos)
        && player
            .container_menu(host)
            .and_then(|menu| menu.kind(host))
            .flatten()
            .is_some_and(|id| id.starts_with("tconstruct:smeltery_"))
}

fn sweep(game: &mut Game, pos: [i32; 3], state: &Saved, items: &[Option<ItemStack>]) {
    let view = view_of(game, pos, state, items);
    let Some(players) = game.level.online_players(game.host) else {
        return;
    };
    let ours = |nbt: &Compound| nbt.get(&"pos".into()) == view.get(&"pos".into());
    for player in players {
        let uuid = player.uuid();
        let current = SMELTERY_VIEW.get_existing(game.host, uuid).ok().flatten();
        let here = player.entity().level(&*game.host) == Some(game.level);
        if here && viewer(game.host, player, pos) {
            if current.as_ref() != Some(&view) {
                let _ = SMELTERY_VIEW.set(game.host, uuid, view.clone());
            }
        } else if current.as_ref().is_some_and(ours) {
            let _ = SMELTERY_VIEW.remove(game.host, uuid);
        }
    }
}

fn scan(game: &mut Game, pos: [i32; 3], state: &mut Saved) {
    let found = facing_of(game, pos)
        .and_then(|name| horizontal(&name))
        .and_then(|(outward, _)| {
            let inward = [-outward[0], 0, -outward[2]];
            structure::scan(pos, inward, &|at| cell(&game.native_block(at)))
        });
    match found {
        Some(found) => {
            state.formed = true;
            state.capacity = found.capacity;
            state.slots = found.melting_slots.min(SLOTS);
            state.lava = found.tanks;
            state.drains = found.drains;
            state.inner = [found.inner_min, found.inner_max];
        }
        None => {
            state.formed = false;
            state.slots = 0;
        }
    }
}

fn eject(game: &mut Game, pos: [i32; 3], state: &mut Saved, items: &mut [Option<ItemStack>]) {
    if state.ejected.is_some_and(|last| state.slots >= last) {
        state.ejected = Some(state.slots);
        return;
    }
    for slot in state.slots..SLOTS {
        let Some(raw) = items.get_mut(slot as usize).and_then(Option::take) else {
            continue;
        };
        let stack = game.stack(&raw);
        game.pop_resource(pos, stack);
    }
    state.ejected = Some(state.slots);
}

fn last_page(slots: u32) -> u32 {
    slots.saturating_sub(1) / PAGE_SLOTS
}

fn places(page: u32) -> Vec<Option<[f32; 2]>> {
    (0..SLOTS)
        .map(|slot| {
            let i = slot
                .checked_sub(page * PAGE_SLOTS)
                .filter(|i| *i < PAGE_SLOTS)?;
            Some([
                8.0 + 18.0 * (i % COLS) as f32,
                8.0 + 18.0 * (i / COLS) as f32,
            ])
        })
        .collect()
}

fn page_of(host: &dyn ClientHost) -> u32 {
    host.screen_menu()
        .and_then(|menu| menu.kind(host))
        .flatten()
        .and_then(|id| id.strip_prefix("tconstruct:smeltery_")?.parse().ok())
        .unwrap_or(0)
}

fn open_page(host: &mut dyn ServerHost, player: u128, page: u32) {
    let Some(menu) = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == menu_id(page).as_str())
    else {
        return;
    };
    let Some(found) = host.player(player) else {
        return;
    };
    let _ = found.open_mod_menu(
        host,
        menu,
        Text::literal("Smeltery"),
        Vec::new(),
        None,
        MenuReplace::CloseFirst,
    );
}

fn link(game: &mut Game, pos: [i32; 3], state: &Saved) {
    for &drain in &state.drains {
        game.native_with_mod_block_entity(drain, |other| {
            machine::put(&mut other.nbt, MASTER, &pos);
        });
    }
}

fn meltable(game: &Game, items: &[Option<ItemStack>], slot: u32) -> Option<melting::Melt> {
    let raw = items.get(slot as usize)?.as_ref()?;
    melting::find(&game.stack(raw).item)
}

fn refuel(game: &mut Game, state: &mut Saved) {
    let Some(fuel) = melting::fuel(LAVA) else {
        return;
    };
    for &at in &state.lava {
        let Some((fluid, amount)) = game.drain_fluid(at, Direction::Up, fuel.drain, false) else {
            continue;
        };
        if fluid == LAVA && amount == fuel.drain {
            let _ = game.drain_fluid(at, Direction::Up, fuel.drain, true);
            state.burn = fuel.duration;
            state.fuel_heat = fuel.temperature;
            return;
        }
    }
}

fn take_items(game: &mut Game, slots: u32, found: &[EntityRef], items: &mut [Option<ItemStack>]) {
    for &entity in found {
        let Some(item) = game.host.item_entity(entity) else {
            continue;
        };
        let Some(lying) = item.stack(game.host) else {
            continue;
        };
        let stack = game.stack(&lying);
        if melting::find(&stack.item).is_none() {
            continue;
        }
        let Some(free) =
            (0..slots).find(|&slot| items.get(slot as usize).is_some_and(Option::is_none))
        else {
            return;
        };
        let Some(engine) = game.engine(&stack) else {
            continue;
        };
        items[free as usize] = Some(engine);
        entity.discard(game.host);
    }
}

fn melt_mob(id: &str) -> (&'static str, u32) {
    match id {
        "minecraft:villager" => ("tconstruct:molten_emerald", 40),
        "minecraft:enderman" => ("tconstruct:molten_ender", 125),
        "minecraft:iron_golem" => ("tconstruct:molten_iron", 40),
        "minecraft:horse" => ("tconstruct:molten_glue", 108),
        _ => ("tconstruct:molten_blood", 40),
    }
}

fn player_of(game: &mut Game, entity: EntityRef) -> Option<PlayerRef> {
    game.level
        .online_players(game.host)?
        .into_iter()
        .find(|player| player.entity() == entity)
}

fn take_mobs(game: &mut Game, state: &mut Saved, found: &[EntityRef]) {
    let mut tank = state.tank();
    for &entity in found {
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        if let Some(player) = player_of(game, entity)
            && (player.is_creative(&*game.host) == Some(true)
                || player.is_spectator(&*game.host) == Some(true))
        {
            continue;
        }
        let Some(kind) = entity.kind(game.host) else {
            continue;
        };
        let id = kind.id(game.host).to_string();
        let (fluid, full) = melt_mob(&id);
        let small = id == "minecraft:player" || living.baby(game.host) == Some(true);
        let amount = if small { BABY_MB } else { full };
        if entity.hurt(game.host, "minecraft:on_fire", 5.0, None, None) == Some(true)
            && tank.total() + amount < tank.capacity
        {
            tank.fill(fluid, amount);
        }
    }
    state.keep(tank);
}

fn intake(
    game: &mut Game,
    state: &mut Saved,
    items: &mut [Option<ItemStack>],
    take: bool,
    mobs: bool,
) {
    let [low, high] = state.inner.map(|corner| corner.map(f64::from));
    let high = high.map(|c| c + 1.0);
    let Some(found) = game.level.entities_in(game.host, low, high) else {
        return;
    };
    if take {
        take_items(game, state.slots, &found, items);
    }
    if mobs {
        take_mobs(game, state, &found);
    }
}

fn melt(game: &mut Game, state: &mut Saved, items: &mut [Option<ItemStack>]) {
    let fuel_heat = if state.burn > 0 { state.fuel_heat } else { 0 };
    let mut tank = state.tank();
    for slot in 0..state.slots {
        let i = slot as usize;
        let Some(raw) = items.get(i).and_then(Option::as_ref) else {
            state.heat[i] = 0;
            continue;
        };
        let stack = game.stack(raw);
        let Some(found) = melting::find(&stack.item) else {
            continue;
        };
        if fuel_heat == 0 {
            continue;
        }
        let start = if state.heat[i] == 0 {
            melting::START_TEMPERATURE * 10 * melting::HEAT_SCALE
        } else {
            state.heat[i]
        };
        let step = fuel_heat / 100 * melting::HEAT_SCALE;
        let heat = melting::heat_step(start, step, &found);
        let total = found.amount * stack.count;
        if melting::is_melted(heat, &found)
            && tank.total() + total <= tank.capacity
            && let Some(item) = items.get_mut(i)
        {
            *item = None;
            tank.fill(found.fluid, total);
            state.heat[i] = 0;
        } else {
            state.heat[i] = heat;
        }
    }
    alloys::step(&mut tank);
    state.keep(tank);
}

fn run(game: &mut Game, state: &mut Saved, items: &mut [Option<ItemStack>]) {
    state.heat.resize(state.slots as usize, 0);
    let wanted = (0..state.slots).any(|slot| meltable(game, items, slot).is_some());
    if state.burn == 0 && wanted {
        refuel(game, state);
    }
    if game.game_time() % HEAT_EVERY == 0 {
        melt(game, state, items);
    }
    state.burn = state.burn.saturating_sub(1);
    if state.burn == 0 {
        state.fuel_heat = 0;
    }
}

pub struct Molten(pub BlockSide);

impl Molten {
    fn read(&self, host: &mut dyn ServerHost) -> Option<Saved> {
        let mut game = Game::at(host, self.0.level);
        game.native_with_mod_block_entity(self.0.pos, |other| machine::load::<Saved>(&other.nbt))
            .flatten()
            .filter(|state| state.formed)
    }

    fn write(&self, host: &mut dyn ServerHost, change: impl FnOnce(&mut Tank)) {
        let mut game = Game::at(host, self.0.level);
        game.native_with_mod_block_entity(self.0.pos, |other| {
            let Some(mut state) = machine::load::<Saved>(&other.nbt) else {
                return;
            };
            if !state.formed {
                return;
            }
            let mut tank = state.tank();
            change(&mut tank);
            state.keep(tank);
            machine::store(&mut other.nbt, &state);
        });
    }
}

fn fluid_name(host: &mut dyn ServerHost, fluid: &FluidResource) -> Option<String> {
    fluid.fluid().key().map(|key| key.id(host))
}

impl ResourceHandler<FluidResource> for Molten {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.read(host).map_or(0, |state| state.fluids.len())
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        let state = self.read(host)?;
        let (name, _) = state.fluids.get(index)?.clone();
        let key = host.fluid_key(&name)?;
        Some(FluidResource::of(&FluidStack::new(key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.read(host)
            .and_then(|state| state.fluids.get(index).map(|fluid| fluid.1))
            .unwrap_or(0)
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        self.read(host).map_or(0, |state| {
            state.capacity.saturating_sub(state.tank().total())
        })
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(name) = fluid_name(host, fluid) else {
            return 0;
        };
        let mut went = 0;
        self.write(host, |tank| went = tank.fill(&name, amount));
        went
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        _: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(name) = self
            .read(host)
            .and_then(|state| state.fluids.get(index).map(|fluid| fluid.0.clone()))
        else {
            return 0;
        };
        let mut came = 0;
        self.write(host, |tank| {
            if let Some((_, got)) = tank.drain(Some(&name), amount) {
                came = got;
            }
        });
        came
    }
}

struct ControllerBlock;

#[mod_api::horizon_part]
impl BlockPart for ControllerBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for ControllerBlock {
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
        let pos = event.pos;
        let scanning = game.game_time() % SCAN_EVERY == 0;
        let mut nbt = event.entity.nbt.clone();
        let mut state: Saved = machine::load(&nbt).unwrap_or_default();
        if scanning {
            scan(&mut game, pos, &mut state);
            link(&mut game, pos, &state);
        }
        let items = &mut event.entity.items;
        machine::sized(items, SLOTS as usize);
        eject(&mut game, pos, &mut state, items);
        if state.formed {
            let mobs = game.game_time() % MOB_EVERY == 0;
            intake(&mut game, &mut state, items, scanning, mobs);
            run(&mut game, &mut state, items);
        }
        if game.game_time() % VIEW_EVERY == 0 {
            sweep(&mut game, pos, &state, items);
        }
        machine::store(&mut nbt, &state);
        if nbt != event.entity.nbt {
            event.entity.nbt = nbt;
            if scanning {
                game.sync(pos);
            }
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(tag) = event.entity.nbt.get(&STATE.into()) {
            sent.insert(STATE.into(), tag.clone());
        }
        Some(sent)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if event.context.id >= TURN_BASE {
            let code = (event.context.id - TURN_BASE) as u32;
            let page = code / 2;
            let state: Saved = machine::load(&event.entity.nbt).unwrap_or_default();
            let target = if code.is_multiple_of(2) {
                page.saturating_sub(1)
            } else {
                (page + 1).min(last_page(state.slots))
            };
            game.sync(event.context.pos);
            if target != page {
                open_page(game.host, event.context.player, target);
            }
            return;
        }
        let Ok(row) = usize::try_from(event.context.id) else {
            return;
        };
        let Some(player) = game.host.player(event.context.player) else {
            return;
        };
        if !viewer(game.host, player, event.context.pos) {
            return;
        }
        let mut state: Saved = machine::load(&event.entity.nbt).unwrap_or_default();
        let Some(index) = state.fluids.len().checked_sub(row + 1) else {
            return;
        };
        let mut tank = state.tank();
        if tank.move_to_bottom(index) {
            state.keep(tank);
            machine::store(&mut event.entity.nbt, &state);
            game.sync(event.context.pos);
        }
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let [x, y] = event.at;
        if (156.0..170.0).contains(&x) {
            let page = page_of(host) as i32;
            return if (18.0..34.0).contains(&y) {
                Some(TURN_BASE + 2 * page)
            } else if (52.0..68.0).contains(&y) {
                Some(TURN_BASE + 2 * page + 1)
            } else {
                None
            };
        }
        if !(FLUID_X..150.0).contains(&x) {
            return None;
        }
        let row = ((y - LIST_TOP) / ROW_H).floor();
        if row < 0.0 || row >= ROWS as f32 {
            return None;
        }
        Some(row as i32)
    }
}

struct PageMenu(u32);

#[mod_api::horizon_part]
impl MenuPart for PageMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: places(self.0),
            inventory_x: 8.0,
            inventory_y: INVENTORY_Y,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let view = client_view();
        let state: Saved = view.as_ref().and_then(machine::load).unwrap_or_default();
        let progress: Vec<i32> = match view.as_ref().and_then(|nbt| nbt.get(&"progress".into())) {
            Some(Tag::IntArray(values)) => values.clone(),
            _ => Vec::new(),
        };
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        for i in 0..PAGE_SLOTS {
            let slot = (self.0 * PAGE_SLOTS + i) as usize;
            if slot >= state.slots as usize {
                continue;
            }
            let x = 8.0 + 18.0 * (i % COLS) as f32;
            let y = 8.0 + 18.0 * (i / COLS) as f32;
            page.fill([x - 1.0, y - 1.0, 18.0, 18.0], FRAME);
            let done = progress.get(slot).copied().unwrap_or(0).clamp(0, 100);
            if done > 0 {
                page.fill([x, y + 16.0, 16.0 * done as f32 / 100.0, 2.0], PROGRESS);
            }
        }
        for (row, (fluid, amount)) in state.fluids.iter().rev().take(ROWS).enumerate() {
            let top = LIST_TOP + ROW_H * row as f32;
            page.fluid(fluid, [FLUID_X, top + 16.0], 16.0);
            page.text(
                &format!("{fluid} {amount}"),
                [FLUID_X + 18.0, top + 4.0],
                LABEL,
            );
        }
        page.text(&format!("Fuel {}", state.burn), [FLUID_X, 130.0], LABEL);
        page.button([156.0, 18.0, 14.0, 16.0], "^");
        page.button([156.0, 52.0, 14.0, 16.0], "v");
        let pages = state.slots.max(1).div_ceil(PAGE_SLOTS);
        page.text(&format!("{}/{}", self.0 + 1, pages), [150.0, 38.0], LABEL);
        page.title("Smeltery", SIZE[0], 6.0);
    }
}
