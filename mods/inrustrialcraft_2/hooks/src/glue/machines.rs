//! The machines that work on one item at a time (`TileEntityElectricMachine`): electric furnace,
//! macerator, extractor, compressor and recycler.

use super::fields::FieldWorld;
use super::{eu, kit};
use ic2::Stack as Item;
use ic2::field::{Liquid, World};
use ic2::machine::electric::{self, Machine, Work};
use ic2::machine::upgrades::{self, Counts, Rates};
use ic2::machine::{INPUT, Kind, OUTPUT, POWER, SLOT_COUNT, Sound, UPGRADES, recipes};
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, Stack, bridge, machine};

const KINDS: [(&str, Kind); 5] = [
    ("electric_furnace", Kind::ElectricFurnace),
    ("macerator", Kind::Macerator),
    ("extractor", Kind::Extractor),
    ("compressor", Kind::Compressor),
    ("recycler", Kind::Recycler),
];
const SCRAP: &str = "inrustrialcraft_2:scrap";

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in KINDS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, eu::everywhere);
        kit::container(r, name, SLOT_COUNT, [&[POWER], &[INPUT], &[OUTPUT]]);
    }
}

/// Whether slot `slot` takes the item.
pub fn takes(slot: usize, id: &str) -> bool {
    match slot {
        INPUT => true,
        POWER => kit::is_battery(id),
        slot if UPGRADES.contains(&slot) => {
            id.starts_with("inrustrialcraft_2:") && id.ends_with("_upgrade")
        }
        _ => false,
    }
}

struct MachineBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for MachineBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, self.0)
        });
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        kit::hum(host, event.pos, active, hum(self.0));
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot as usize == OUTPUT).then_some(false)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(kit::screen(&[
            [56.0, 17.0],
            [56.0, 53.0],
            [116.0, 35.0],
            [152.0, 8.0],
            [152.0, 26.0],
            [152.0, 44.0],
            [152.0, 62.0],
        ]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let texture = match self.0 {
            Kind::ElectricFurnace => "inrustrialcraft_2:gui/gui_elec_furnace",
            Kind::Macerator => "inrustrialcraft_2:gui/gui_macerator",
            Kind::Extractor => "inrustrialcraft_2:gui/gui_extractor",
            Kind::Compressor => "inrustrialcraft_2:gui/gui_compressor",
            Kind::Recycler => "inrustrialcraft_2:gui/gui_recycler",
        };
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (energy, progress) = (at(0), at(1));
        let mut page = Page::new(event.draw, event.origin, texture, kit::SIZE);
        kit::bolt(&mut page, [56.0, 36.0], energy);
        if progress > 0 {
            page.part([79.0, 34.0], [176.0, 14.0], [progress as f32 + 1.0, 16.0]);
        }
        kit::labels(&mut page, self.0.name());
    }
}

const fn hum(kind: Kind) -> &'static str {
    match kind {
        Kind::ElectricFurnace => "machines.electro_furnace.electro_furnace_loop",
        Kind::Macerator => "machines.macerator_op",
        Kind::Extractor => "machines.extractor_op",
        Kind::Compressor => "machines.compressor_op",
        Kind::Recycler => "machines.recycler_op",
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state = machine::load::<Machine>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    let rates = upgrades::rates(kind, upgrades_in(game, entity));
    if state.length != rates.length {
        state.apply_rates(kind, &rates);
    }
    let mut slots = Slots {
        game,
        pos,
        entity,
        kind,
        rates,
    };
    let done = state.tick(kind, &mut buffer, &rates, &mut slots);
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    if done.sound == Some(Sound::Interrupt) {
        kit::sound(game, pos, "machines.interrupt_one");
    }
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = vec![
        kit::scaled(buffer.energy, buffer.capacity, 14),
        kit::scaled(state.progress, rates.length, 24),
    ];
}

fn upgrades_in(game: &Game, entity: &Entity) -> Counts {
    let mut counts = Counts::default();
    for item in entity.items.get(UPGRADES).into_iter().flatten().flatten() {
        let kind = match game.item_id(item.item()).as_str() {
            "inrustrialcraft_2:overclocker_upgrade" => &mut counts.overclockers,
            "inrustrialcraft_2:transformer_upgrade" => &mut counts.transformers,
            "inrustrialcraft_2:energy_storage_upgrade" => &mut counts.storage,
            _ => continue,
        };
        *kind += item.count();
    }
    counts
}

struct Slots<'a, 'b> {
    game: &'a mut Game<'b>,
    pos: [i32; 3],
    entity: &'a mut Entity,
    kind: Kind,
    rates: Rates,
}

impl Slots<'_, '_> {
    fn output(&self) -> Option<Item> {
        let item = self.entity.items.get(OUTPUT)?.as_ref()?;
        Some(kit::seen(self.game, item))
    }

    /// What the item in the input becomes, and how many of it that takes.
    fn result(&self) -> Option<(Stack, u32)> {
        let input = self.entity.items.get(INPUT)?.as_ref()?;
        match self.kind {
            Kind::ElectricFurnace => {
                let one = Stack {
                    count: 1,
                    ..self.game.stack(input)
                };
                Some((self.game.smelt(&one)?, 1))
            }
            Kind::Recycler => Some((kit::made(SCRAP, 1), 1)),
            _ => {
                let id = self.game.item_id(input.item());
                let tagged = |tag: &str| kit::tagged(self.game, input.item(), tag);
                let recipe = recipes::find(self.kind, &id, input.count(), &tagged)?;
                let made = kit::made(&recipe.output, recipe.output_count);
                Some((made, recipe.input_count))
            }
        }
    }
}

impl Slots<'_, '_> {
    /// `TileEntityCompressor#getValidPump`: a charged pump over still water, below or beside.
    fn water_pump(&mut self) -> Option<[i32; 3]> {
        if self.kind != Kind::Compressor {
            return None;
        }
        let [x, y, z] = self.pos;
        let world = FieldWorld::new(self.game);
        [
            [x, y - 1, z],
            [x + 1, y, z],
            [x - 1, y, z],
            [x, y, z + 1],
            [x, y, z - 1],
        ]
        .into_iter()
        .find(|&at| {
            world.pump(at).is_some_and(|pump| pump.is_ready())
                && world
                    .liquid([at[0], at[1] - 1, at[2]])
                    .is_some_and(|fluid| fluid.source && fluid.kind == Liquid::Water)
        })
    }

    /// The water under the pump becomes a snowball.
    fn press_snow(&mut self, pump_at: [i32; 3]) {
        let mut world = FieldWorld::new(self.game);
        if let Some(mut pump) = world.pump(pump_at) {
            pump.charge = 0;
            world.set_pump(pump_at, pump);
        }
        let [x, y, z] = pump_at;
        self.game.set_block([x, y - 1, z], "minecraft:air");
        self.put_out(&kit::made(electric::SNOW_ID, 1));
    }

    fn put_out(&mut self, made: &Stack) {
        let mut output = self.output();
        electric::add_output(&mut output, &bridge::stack(made));
        let output = output.map(|stack| bridge::engine_stack(&stack));
        self.entity.items[OUTPUT] = output.and_then(|stack| self.game.engine(&stack));
    }
}

impl Work for Slots<'_, '_> {
    fn can_operate(&mut self) -> bool {
        match self.result() {
            Some((made, _)) => electric::output_fits(self.output().as_ref(), &bridge::stack(&made)),
            None => {
                electric::pump_output_fits(self.output().as_ref()) && self.water_pump().is_some()
            }
        }
    }

    fn operate(&mut self) {
        let Some((made, count)) = self.result() else {
            if let Some(pump) = self.water_pump() {
                self.press_snow(pump);
            }
            return;
        };
        let Some(input) = self.entity.items[INPUT].take() else {
            return;
        };
        let id = self.game.item_id(input.item());
        self.entity.items[INPUT] = match self.game.host.item_crafting_remainder(&input) {
            Some(left) if input.count() == 1 => Some(left),
            _ => kit::less(self.game, &input, count),
        };
        if self.kind == Kind::Recycler {
            let roll = kit::roll(self.game, electric::RECYCLE_CHANCE);
            if !electric::recycler_yields_scrap(roll, recipes::never_scrap(&id)) {
                return;
            }
        }
        self.put_out(&made);
    }

    fn refill(&mut self, room: i32, tier: i32) -> i32 {
        let Some(slot) = self.entity.items.get_mut(POWER) else {
            return 0;
        };
        kit::discharge(
            self.game,
            slot,
            room,
            tier,
            kit::single_use(self.rates.capacity),
        )
    }
}
