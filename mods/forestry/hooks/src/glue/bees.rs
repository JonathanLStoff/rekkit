//! The apiary and the bee house on the engine, and the bees in their items.

use super::bees_book;
use super::bees_world::{self, Around};
use super::machines::{PipeRules, pipe_items};
use super::{engine_stack, facing_toward, held};
use fo::bees::housing::{DRONE, FRAMES, Hatchery, Housing, Kind, PRODUCTS, QUEEN};
use fo::bees::{Bee, Caste, Trouble};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, component_text, machine};

const WIDTH: f32 = 176.0;
const HEIGHT: f32 = 190.0;
/// Where a bee's item keeps the bee.
const BEE: &str = "bee";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const COLOURS: &str = "minecraft:custom_model_data";
const NAME: &str = "minecraft:item_name";

pub fn register(r: &mut dyn Registrar) {
    for (kind, name) in [(Kind::Apiary, "apiary"), (Kind::BeeHouse, "bee_house")] {
        let id = format!("forestry:{name}");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, HousingBlock(kind)) {
            log::error!("{id}: {error:?}");
        }
        let mut inputs = vec![QUEEN, DRONE];
        if kind == Kind::Apiary {
            inputs.extend(FRAMES);
        }
        let block = r.block_key(&id);
        r.block_container(
            &block,
            ModContainer {
                slots: kind.slots(),
                menu: Some(id.as_str().into()),
                inputs,
                outputs: PRODUCTS.collect(),
                faces: std::array::from_fn(|_| (0..kind.slots()).collect()),
            },
        );
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            pipe_items(Doors(kind), host, at)
        });
        r.menu_part(&id, HousingSlots(kind));
    }
}

/// The species' name before the caste's.
fn title(caste: Caste, bee: &Bee) -> String {
    let caste = match caste {
        Caste::Queen => "Queen",
        Caste::Princess => "Princess",
        Caste::Drone => "Drone",
        Caste::Larvae => "Larvae",
    };
    format!("{} {caste}", bee.species().name)
}

/// The bee in an item's components.
fn bee_in(extra: Option<&str>) -> Option<Bee> {
    match component_text::read(extra?)?.get(&CUSTOM_DATA.into())? {
        Tag::Compound(data) => machine::get(data, BEE),
        _ => None,
    }
}

/// A bee's item: the bee as text, its species' colours for the model, and its name.
pub fn bee_item(caste: Caste, bee: &Bee) -> Held {
    let mut held = Held::new(caste.item(), 1);
    held.max_stack_size = if caste == Caste::Drone { 64 } else { 1 };
    let mut data = Compound::default();
    machine::put(&mut data, BEE, bee);
    let colours = bee.species().colours.map(|rgb| Tag::Int(rgb as i32));
    let mut model = Compound::default();
    model.insert("colors".into(), Tag::List(colours.to_vec()));
    let mut all = Compound::default();
    all.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    all.insert(COLOURS.into(), Tag::Compound(model));
    all.insert(NAME.into(), Tag::String(title(caste, bee).as_str().into()));
    held.extra = component_text::write(&all);
    held
}

/// The bee an item holds; an item of the creative menu or a command without one is a forest bee.
pub fn bee_of(item: &Held) -> Option<(Caste, Bee)> {
    let caste = Caste::of(&item.item_id)?;
    let bee = bee_in(item.extra.as_deref());
    Some((caste, bee.unwrap_or_else(|| Bee::of("speciesForest"))))
}

pub(super) struct Nest;

impl Hatchery for Nest {
    fn read(&self, item: &Held) -> Option<(Caste, Bee)> {
        bee_of(item)
    }

    fn write(&self, caste: Caste, bee: &Bee) -> Held {
        bee_item(caste, bee)
    }

    fn product(&self, item: &str) -> Held {
        let most = if item == "minecraft:egg" { 16 } else { 64 };
        Held::new(item, 1).with_max_stack(most)
    }
}

/// A slot's stack; a drone's components in our order, so that equal ones share a slot.
pub(super) fn slot(game: &Game, stack: &ItemStack) -> Held {
    let was = held(game, stack);
    match bee_of(&was) {
        Some((caste, bee)) if was.extra.is_some() => {
            let own = bee_item(caste, &bee);
            let same = |a: &Held, b: &Held| {
                let read = |held: &Held| held.extra.as_deref().and_then(component_text::read);
                read(a) == read(b)
            };
            if same(&own, &was) {
                Held {
                    count: was.count,
                    ..own
                }
            } else {
                was
            }
        }
        _ => was,
    }
}

pub(super) struct HousingBlock(pub Kind);

impl HousingBlock {
    /// The screen's sheet and its title.
    pub fn sheet(&self) -> (&'static str, &'static str) {
        match self.0 {
            Kind::BeeHouse => ("forestry:gui/alveary", "Bee House"),
            _ => ("forestry:gui/apiary", "Apiary"),
        }
    }
}

/// A tick of the bees in `state.slots` at `pos`.
pub(super) fn work(
    game: &mut Game,
    pos: [i32; 3],
    state: &mut Housing,
    kind: Kind,
    owner: Option<u128>,
) {
    let [x, y, z] = pos.map(|v| u64::from(v as u32));
    let mut rng = super::rolls(game.game_time().unsigned_abs() ^ x << 40 ^ y << 20 ^ z);
    let modifier = state.framed(kind);
    let hellish = bees_world::hellish(game, pos);
    let mut around = Around {
        game,
        pos,
        change: (0.0, 0.0),
        hellish,
        sky: [pos[0], pos[1] + 1, pos[2]],
        owner,
        sieves: Vec::new(),
    };
    state.tick(kind, &modifier, &mut around, &Nest, &mut rng);
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state: Housing = machine::load(&entity.nbt).unwrap_or_default();
    let items = entity.items.iter();
    state.slots = items
        .map(|item| item.as_ref().map(|item| slot(game, item)))
        .collect();
    let before = state.slots.clone();
    let owner = bees_book::owner(&entity.nbt);
    work(game, pos, &mut state, kind, owner);
    for (at, (was, now)) in before.iter().zip(&state.slots).enumerate() {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|now| {
            let made = engine_stack(game, now);
            if made.is_none() {
                log::error!("there is no item {}", now.item_id);
            }
            made
        });
        if let Some(item) = entity.items.get_mut(at) {
            *item = made;
        }
    }
    entity.data = data(&state);
    machine::store(&mut entity.nbt, &state);
}

/// The open screen's numbers: the gauge's height, its percent, and the troubles as bits.
pub(super) fn data(state: &Housing) -> Vec<i32> {
    let troubles = state
        .troubles
        .iter()
        .fold(0, |bits, t| bits | 1 << *t as i32);
    vec![state.gauge(46), state.gauge(100), troubles]
}

#[mod_api::horizon_part]
impl BlockPart for HousingBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        bees_book::claim(host, event);
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let states = level.block_states();
        Some(Some(event.state.with(&states, "facing", facing).ok()?))
    }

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
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

/// The slots of a housing's screen, in slot order; the frames' only where there are some.
pub fn places(kind: Kind) -> Vec<Option<[f32; 2]>> {
    const ALL: [[f32; 2]; 12] = [
        [29.0, 39.0],
        [29.0, 65.0],
        [116.0, 52.0],
        [137.0, 39.0],
        [137.0, 65.0],
        [116.0, 78.0],
        [95.0, 65.0],
        [95.0, 39.0],
        [116.0, 26.0],
        [66.0, 23.0],
        [66.0, 52.0],
        [66.0, 81.0],
    ];
    let places = ALL.into_iter().enumerate().take(kind.slots());
    places
        .map(|(at, place)| (kind == Kind::Apiary || !FRAMES.contains(&at)).then_some(place))
        .collect()
}

pub fn housing_screen(kind: Kind) -> Screen {
    Screen {
        width: WIDTH,
        height: HEIGHT,
        slots: places(kind),
        inventory_x: 8.0,
        inventory_y: 108.0,
        own_labels: true,
        ..Screen::default()
    }
}

/// The gauge over the sheet: how old the queen is, or how far the breeding.
pub fn draw_housing(
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    data: &[i32],
    sheet: &'static str,
    title: &str,
) {
    let number = |at: usize| data.get(at).copied().unwrap_or(0);
    let (high, percent, troubles) = (number(0) as f32, number(1), number(2));
    // `EnumTankLevel`: empty, low, medium, high, maximum.
    let level = [5, 30, 60, 90]
        .iter()
        .filter(|&&from| percent >= from)
        .count();
    let mut page = Page::new(draw, origin, sheet, [WIDTH, HEIGHT]);
    page.part(
        [20.0, 37.0 + 46.0 - high],
        [176.0 + level as f32 * 4.0, 46.0 - high],
        [4.0, high],
    );
    page.title(title, WIDTH, 6.0);
    if let Some(why) = first_trouble(troubles) {
        page.text(why, [WIDTH + 4.0, 8.0], 0xFF_5555);
    }
}

/// The original's own words for what is wrong (`errors.*.desc`), the first of them.
fn first_trouble(bits: i32) -> Option<&'static str> {
    const WORDS: [(Trouble, &str); 14] = [
        (Trouble::NoSpace, "No inventory space"),
        (Trouble::NoDrone, "No drone"),
        (Trouble::NoQueen, "No queen"),
        (Trouble::IsRaining, "Rain"),
        (Trouble::NotNight, "Not nighttime"),
        (Trouble::NotDay, "Not daytime"),
        (Trouble::NotGloomy, "Not dark enough"),
        (Trouble::NotBright, "Not bright enough"),
        (Trouble::NoSky, "Sky obstructed"),
        (Trouble::TooHot, "Too Hot"),
        (Trouble::TooCold, "Too Cold"),
        (Trouble::TooHumid, "Too Humid"),
        (Trouble::TooArid, "Too Dry"),
        (Trouble::NoFlower, "No flowers"),
    ];
    let mut words = WORDS.iter();
    words
        .find(|(trouble, _)| bits >> *trouble as i32 & 1 == 1)
        .map(|(_, words)| *words)
}

#[mod_api::horizon_part]
impl BlockEntityPart for HousingBlock {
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
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(housing_screen(self.0))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let (sheet, title) = self.sheet();
        draw_housing(event.draw, event.origin, event.data, sheet, title);
    }
}

/// What a player may put in each slot.
struct HousingSlots(Kind);

#[mod_api::horizon_part]
impl MenuPart for HousingSlots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let id = event.stack.item().id(host).to_string();
            event.may_place &= self.0.accepts(event.slot, &id);
        }
    }
}

/// What a pipe may do: products come out, and a frame goes only into an empty slot.
struct Doors(Kind);

impl PipeRules for Doors {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        let game = Game::at(host, at.level);
        let free = !FRAMES.contains(&slot) || game.item_slot(at.pos, slot as u32).is_none();
        free && self.0.accepts(slot, &game.item_id(item))
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, slot: usize, _: ItemKey) -> bool {
        PRODUCTS.contains(&slot)
    }
}
