//! The 1.4.7 planters and harvesters on the engine: `fo::farm::old` tends, this is its world.

use super::machines::{PipeRules, pipe_items};
use super::power::{ENERGY, Store, energy};
use super::{Held, engine_stack, held, stack_size};
use fo::farm::old::{self, Harvester, Planter, Power, Swung, Tended};
use fo::farm::{Pos, World};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::page::Page;
use rekkit_hooks::power::MJ;
use rekkit_hooks::rf::RF;
use rekkit_hooks::{Entity, Game, Stack, game, machine};

/// The saved names the block entities have.
const CLEARED: &str = "IsCleared";
const FINISHED: &str = "IsFinished";
const TENDED: &str = "tended";
const SWUNG: &str = "swung";
/// The blocks round a machine, and the side of each that faces it.
const AROUND: [(Pos, Direction); 6] = [
    ([0, -1, 0], Direction::Up),
    ([0, 1, 0], Direction::Down),
    ([0, 0, -1], Direction::South),
    ([0, 0, 1], Direction::North),
    ([-1, 0, 0], Direction::East),
    ([1, 0, 0], Direction::West),
];

pub fn register(r: &mut dyn Registrar) {
    let planters = Planter::ALL.map(Tender::Planter);
    for kind in planters
        .into_iter()
        .chain(Harvester::ALL.map(Tender::Harvester))
    {
        let id = format!("forestry:{}", kind.name());
        let entity = r
            .block_entity_type(kind.name())
            .blocks(&[kind.name()])
            .build();
        if let Err(error) = r.block_entity_part(&entity, kind) {
            log::error!("{id}: {error:?}");
        }
        let block = r.block_key(&id);
        let slots = kind.slots();
        let (menu, inputs) = match kind {
            Tender::Planter(planter) => {
                r.menu_part(&id, SlotRules(planter));
                (Some(id.as_str().into()), (0..old::WASTE.start).collect())
            }
            Tender::Harvester(_) => (None, Vec::new()),
        };
        r.block_container(
            &block,
            ModContainer {
                slots,
                menu,
                inputs,
                outputs: (0..slots).collect(),
                faces: std::array::from_fn(|_| (0..slots).collect()),
            },
        );
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            pipe_items(kind, host, at)
        });
        let store = move |at| Store {
            at,
            capacity: kind.power().capacity,
            max_in: kind.power().max_in,
        };
        r.block_entity_capability(&MJ, &entity, move |_, at| Some(Box::new(store(at))));
        r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(store(at))));
    }
}

/// The world as the farm rules see it.
pub(super) struct Field<'a, 'b> {
    pub game: &'a mut Game<'b>,
    pub random: XorShift64,
}

impl Field<'_, '_> {
    fn known(&self, stack: Stack) -> Held {
        Held {
            max_stack_size: self.max_stack(&stack.item),
            item_id: stack.item,
            count: stack.count,
            damage: stack.damage as u16,
            extra: stack.extra,
        }
    }
}

fn item_tagged(host: &dyn ServerHost, item: Option<ItemKey>, tag: &str) -> bool {
    let tags = host.tags();
    let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    item.zip(key)
        .and_then(|(item, key)| tags.is_in_tag(item, key))
        == Some(true)
}

impl World for Field<'_, '_> {
    fn block(&self, at: Pos) -> String {
        self.game.native_block(at)
    }

    fn property(&self, at: Pos, key: &str) -> Option<String> {
        self.game.native_block_property(at, key)
    }

    fn tagged(&self, at: Pos, tag: &str) -> bool {
        let block = self.game.level.block(&*self.game.host, at);
        block.and_then(|block| self.game.host.block_in_tag(block, tag)) == Some(true)
    }

    fn item_tagged(&self, item: &str, tag: &str) -> bool {
        item_tagged(self.game.host, self.game.key(item), tag)
    }

    fn max_stack(&self, item: &str) -> u32 {
        stack_size(self.game.host, self.game.key(item))
    }

    fn unbreakable(&self, at: Pos) -> bool {
        let state = self.game.level.block_state(&*self.game.host, at);
        let hard = state.and_then(|state| self.game.host.block_states().destroy_speed(state));
        hard.is_some_and(|hard| hard < 0.0)
    }

    fn set(&mut self, at: Pos, block: &str, properties: &[(&str, &str)]) -> bool {
        self.game.set_block_with(at, block, properties)
    }

    fn destroy(&mut self, at: Pos) {
        let level = self.game.level;
        if let Err(error) = level.destroy_block(self.game.host, at, false, None, false) {
            log::error!("a farm could not take a block: {error:?}");
        }
    }

    fn drops(&mut self, at: Pos) -> Vec<Held> {
        let drops = self.game.block_drops(at);
        drops.into_iter().map(|stack| self.known(stack)).collect()
    }

    fn spawn(&mut self, at: Pos, stack: Held) {
        if let Some(stack) = engine_stack(self.game, &stack) {
            let level = self.game.level;
            let _ = level.pop_resource(self.game.host, at, stack);
        }
    }

    fn loose(&self, low: Pos, high: Pos) -> Vec<(u64, Held)> {
        let host: &dyn ServerHost = &*self.game.host;
        let corner = |at: Pos| at.map(f64::from);
        let found = self.game.level.entities_in(host, corner(low), corner(high));
        let items = found.into_iter().flatten().filter_map(|entity| {
            let stack = host.item_entity(entity)?.stack(host)?;
            Some((u64::from(entity.id()), held(self.game, &stack)))
        });
        items.collect()
    }

    fn pick_up(&mut self, id: u64) -> bool {
        let id = u32::try_from(id).ok();
        let entity = id.and_then(|id| self.game.host.entity(id));
        let Some(entity) = entity else {
            return false;
        };
        entity.discard(self.game.host);
        true
    }

    fn random(&mut self, below: u32) -> u32 {
        ((self.random.next_u64() >> 33) % u64::from(below.max(1))) as u32
    }

    fn top(&self) -> i32 {
        let (bottom, height) = self.game.native_world_height();
        bottom + height - 1
    }
}

/// A planter or a harvester: the block, its entity and its slot rules.
#[derive(Clone, Copy)]
enum Tender {
    Planter(Planter),
    Harvester(Harvester),
}

impl Tender {
    fn name(self) -> &'static str {
        match self {
            Self::Planter(planter) => planter.name(),
            Self::Harvester(harvester) => harvester.name(),
        }
    }

    fn power(self) -> Power {
        match self {
            Self::Planter(_) => Planter::POWER,
            Self::Harvester(_) => Harvester::POWER,
        }
    }

    fn slots(self) -> usize {
        match self {
            Self::Planter(_) => old::WASTE.end,
            Self::Harvester(_) => old::WINDFALL.end,
        }
    }

    /// The slots it empties into what stands beside it.
    fn outputs(self) -> std::ops::Range<usize> {
        match self {
            Self::Planter(_) => old::WASTE,
            Self::Harvester(_) => 0..old::WINDFALL.end,
        }
    }

    fn work(self, field: &mut Field, pos: Pos, slots: &mut [Option<Held>], nbt: &mut Compound) {
        let flag = |nbt: &Compound, key: &str| matches!(nbt.get(&key.into()), Some(Tag::Byte(1)));
        match self {
            Self::Planter(planter) => {
                let mut cleared = flag(nbt, CLEARED);
                let mut tended: Tended = machine::get(nbt, TENDED).unwrap_or_default();
                planter.work(field, pos, slots, &mut cleared, &mut tended);
                nbt.insert(CLEARED.into(), Tag::Byte(cleared.into()));
                machine::put(nbt, TENDED, &tended);
            }
            Self::Harvester(harvester) => {
                let mut finished = flag(nbt, FINISHED);
                let mut swung: Swung = machine::get(nbt, SWUNG).unwrap_or_default();
                harvester.work(field, pos, slots, &mut finished, &mut swung);
                nbt.insert(FINISHED.into(), Tag::Byte(finished.into()));
                machine::put(nbt, SWUNG, &swung);
            }
        }
    }
}

/// `dumpStash`: into the inventories round it, never a planter's.
fn dump(game: &mut Game, pos: Pos, slots: &mut [Option<Held>]) {
    for slot in slots {
        for ([x, y, z], side) in AROUND {
            let Some(stack) = slot.as_mut() else {
                break;
            };
            let next = [pos[0] + x, pos[1] + y, pos[2] + z];
            if game.native_block(next).starts_with("forestry:planter_") {
                continue;
            }
            let moving = Stack {
                item: stack.item_id.clone(),
                count: stack.count,
                damage: u32::from(stack.damage),
                extra: stack.extra.clone(),
            };
            stack.count = game
                .native_insert_item(next, side, moving)
                .map_or(0, |left| left.count);
            if stack.count == 0 {
                *slot = None;
            }
        }
    }
}

/// One turn, every few ticks and only with the power for it (`TileMachine.doWork`).
fn tick(game: &mut Game, pos: Pos, entity: &mut Entity, kind: Tender) {
    let stored = energy(&entity.nbt);
    let cost = kind.power().work;
    if game.game_time() % old::EVERY != 0 || stored < cost {
        return;
    }
    let mut slots: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| held(game, item)))
        .collect();
    slots.resize(kind.slots(), None);
    let before = slots.clone();
    let [x, y, z] = pos.map(|v| u64::from(v as u32));
    let seed = game.game_time().unsigned_abs() ^ x << 40 ^ y << 20 ^ z;
    let mut field = Field {
        game: &mut *game,
        random: super::rolls(seed),
    };
    kind.work(&mut field, pos, &mut slots, &mut entity.nbt);
    dump(game, pos, &mut slots[kind.outputs()]);
    entity.nbt.insert(ENERGY.into(), Tag::Int(stored - cost));
    for (slot, (was, now)) in before.iter().zip(&slots).enumerate() {
        if let Some(item) = entity.items.get_mut(slot)
            && was != now
        {
            *item = now.as_ref().and_then(|now| engine_stack(game, now));
        }
    }
}

impl PipeRules for Tender {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        let Self::Planter(planter) = *self else {
            return false;
        };
        let sapling = item_tagged(host, Some(item), "minecraft:saplings");
        let id = Game::at(host, at.level).item_id(item);
        let reached = side_of(at).is_some_and(|side| Planter::side(side).contains(&slot));
        reached && planter.takes(slot, &id, sapling)
    }

    fn gives(&self, _: &mut dyn ServerHost, at: &BlockSide, slot: usize, _: ItemKey) -> bool {
        match *self {
            Self::Planter(_) => old::WASTE.contains(&slot),
            Self::Harvester(harvester) => {
                side_of(at).is_some_and(|side| harvester.gives(side, slot))
            }
        }
    }
}

fn side_of(at: &BlockSide) -> Option<rekkit_core::side::Direction> {
    let all = rekkit_core::side::Direction::ALL;
    all.into_iter().find(|&d| Some(game::face(d)) == at.side)
}

struct SlotRules(Planter);

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let tags = host.tags();
        let item = event.stack.item();
        let saplings = Identifier::parse("minecraft:saplings").ok();
        let saplings = saplings.and_then(|id| tags.key(&id));
        let sapling = saplings.and_then(|key| tags.is_in_tag(item, key)) == Some(true);
        let id = item.id(host).to_string();
        event.may_place &= self.0.takes(event.slot, &id, sapling);
    }
}

/// The places of the slots on each `Gui*`, by the block's own slot numbers.
fn places(planter: Planter) -> Vec<Option<[f32; 2]>> {
    const ALL: [[f32; 2]; 12] = [
        [19.0, 35.0],
        [19.0, 53.0],
        [37.0, 35.0],
        [37.0, 53.0],
        [71.0, 35.0],
        [71.0, 53.0],
        [89.0, 35.0],
        [89.0, 53.0],
        [123.0, 35.0],
        [123.0, 53.0],
        [141.0, 35.0],
        [141.0, 53.0],
    ];
    const FEW: [[f32; 2]; 8] = [
        [34.0, 35.0],
        [34.0, 53.0],
        [52.0, 35.0],
        [52.0, 53.0],
        [107.0, 35.0],
        [107.0, 53.0],
        [125.0, 35.0],
        [125.0, 53.0],
    ];
    let shown = planter.shown();
    let at: &[[f32; 2]] = if shown.len() == FEW.len() { &FEW } else { &ALL };
    let mut slots = vec![None; shown.last().map_or(0, |last| last + 1)];
    for (slot, &place) in shown.into_iter().zip(at) {
        slots[slot] = Some(place);
    }
    slots
}

fn sheet(planter: Planter) -> &'static str {
    match planter {
        Planter::Saplings => "forestry:gui/planter_saplings",
        Planter::Seeds => "forestry:gui/planter_seeds",
        Planter::Rubber => "forestry:gui/planter_rubber",
        Planter::Herbaceous => "forestry:gui/planter_herbaceous",
        Planter::Bog => "forestry:gui/planter_bog",
        Planter::Mushroom => "forestry:gui/planter_mushroom",
        Planter::Netherwarts => "forestry:gui/planter_netherwarts",
    }
}

#[mod_api::horizon_part]
impl BlockPart for Tender {
    /// A harvester has no screen.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if matches!(self, Self::Harvester(_)) {
            return None;
        }
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Tender {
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
        tick(&mut game, event.pos, &mut entity, *self);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let Self::Planter(planter) = *self else {
            return None;
        };
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: places(planter),
            inventory_x: 8.0,
            inventory_y: 84.0,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Self::Planter(planter) = *self {
            Page::new(event.draw, event.origin, sheet(planter), [176.0, 166.0]);
        }
    }
}
