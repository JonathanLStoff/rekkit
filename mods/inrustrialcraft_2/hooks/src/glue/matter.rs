//! The Mass Fabricator (`TileEntityMatter`: EU into UU-matter, scrap amplifiers) and the
//! Electrolyzer (`TileEntityElectrolyzer`: moves EU in and out of the electric block beside it).

use super::furnaces::{add_to, consume_one, fits, id_at, item_at};
use super::{eu, kit};
use ic2::energy::storage::Kind as Storage;
use ic2::machine::matter::{
    self, AMPLIFIER_SLOT, ELECTROLYZED_SLOT, ELECTROLYZER_SLOTS, Electrolyzer, ElectrolyzerWork,
    FABRICATOR_CAPACITY, FABRICATOR_MAX_INPUT, FABRICATOR_SLOTS, Fabricator, FabricatorWork,
    Neighbour, OUTPUT_SLOT, SCRAP_EU_BONUS, WATER_SLOT,
};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};

const UU_MATTER: &str = "inrustrialcraft_2:uu_matter";
const WATER: &str = "inrustrialcraft_2:water_cell";
const ELECTROLYZED: &str = "inrustrialcraft_2:electrolyzed_water_cell";
/// Scrap amplifiers and the scrap each gives (`amplifiers`).
const AMPLIFIERS: [(&str, i32); 2] = [
    ("inrustrialcraft_2:scrap", 5_000),
    ("inrustrialcraft_2:scrap_box", 45_000),
];
/// The blocks an electrolyzer looks at for its neighbour: below, above, -x, +x, -z, +z.
const NEIGHBOURS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [-1, 0, 0],
    [1, 0, 0],
    [0, 0, -1],
    [0, 0, 1],
];
/// The saved EU at the end of the last tick, to tell what the net put in since.
const SAVED: &str = "eu_saved";

/// The energy the net put in since the last tick, from the saved value.
fn saved(nbt: &Compound) -> i32 {
    match nbt.get(&SAVED.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// The Mass Fabricator's slots as its work sees them.
struct FabricatorSlots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
}

impl FabricatorWork for FabricatorSlots<'_, '_> {
    fn amplify(&mut self) -> Option<i32> {
        let id = id_at(self.game, self.entity, AMPLIFIER_SLOT)?;
        let value = AMPLIFIERS
            .iter()
            .find(|(name, _)| *name == id)
            .map(|&(_, value)| value)?;
        if let Some(slot) = self.entity.items.get_mut(AMPLIFIER_SLOT) {
            consume_one(self.game, slot);
        }
        Some(value)
    }

    fn output_room(&self) -> bool {
        fits(
            self.game,
            item_at(self.entity, OUTPUT_SLOT),
            &kit::made(UU_MATTER, 1),
        )
    }

    fn make_matter(&mut self) {
        if let Some(slot) = self.entity.items.get_mut(OUTPUT_SLOT) {
            add_to(self.game, slot, &kit::made(UU_MATTER, 1));
        }
    }
}

/// `TileEntityMatter#g`. The scrap bonus is applied here: what the net added since the last tick
/// earns 5 EU a point of the scrap it can use, and the buffer takes nothing while powered.
fn tick_fabricator(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Fabricator>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    let powered = game.native_neighbor_signal(pos) > 0;
    let arrived = (buffer.energy - saved(&entity.nbt)).max(0);
    let bonus = arrived.min(state.scrap);
    state.scrap -= bonus;
    buffer.energy += SCRAP_EU_BONUS * bonus;
    buffer.capacity = if powered {
        buffer.energy
    } else {
        FABRICATOR_CAPACITY
    };
    buffer.max_in = FABRICATOR_MAX_INPUT;
    buffer.over = 0;
    buffer.energy = buffer.energy.min(buffer.capacity);
    let mut work = FabricatorSlots { game, entity };
    let done = state.tick(&mut buffer, powered, &mut work);
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    if done.sound == Some(matter::Sound::LoopWithScrap) {
        kit::sound(game, pos, "generators.mass_fabricator.mass_fab_scrap_solo");
    }
    let gauges = vec![
        Fabricator::percent(&buffer),
        state.scrap.min(i32::from(i16::MAX)),
    ];
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.nbt.insert(SAVED.into(), Tag::Int(buffer.energy));
    entity.data = gauges;
}

/// The Electrolyzer's slots and the neighbour it found this tick.
struct ElectrolyzerSlots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
    pos: [i32; 3],
    found: Option<[i32; 3]>,
}

impl ElectrolyzerWork for ElectrolyzerSlots<'_, '_> {
    fn neighbour(&mut self) -> Option<Neighbour> {
        // shortcut: searched every tick, not every 16; upgrade if the tick cost shows.
        for offset in NEIGHBOURS {
            let at = [0, 1, 2].map(|i| self.pos[i] + offset[i]);
            let Some(kind) = Storage::from_id(&self.game.native_block(at)) else {
                continue;
            };
            let energy = self
                .game
                .native_with_mod_block_entity(at, |other| eu::load(&other.nbt).energy);
            let Some(energy) = energy else { continue };
            self.found = Some(at);
            return Some(Neighbour {
                energy,
                max_storage: kind.capacity(),
                tier: kind.tier(),
            });
        }
        self.found = None;
        None
    }

    fn set_neighbour_energy(&mut self, energy: i32) {
        let Some(at) = self.found else { return };
        self.game.native_with_mod_block_entity(at, |other| {
            let mut buffer = eu::load(&other.nbt);
            buffer.energy = energy;
            eu::store(&mut other.nbt, &buffer);
        });
    }

    fn can_drain(&self) -> bool {
        id_at(self.game, self.entity, WATER_SLOT).as_deref() == Some(WATER)
            && fits(
                self.game,
                item_at(self.entity, ELECTROLYZED_SLOT),
                &kit::made(ELECTROLYZED, 1),
            )
    }

    fn can_power(&self) -> bool {
        id_at(self.game, self.entity, ELECTROLYZED_SLOT).as_deref() == Some(ELECTROLYZED)
            && fits(
                self.game,
                item_at(self.entity, WATER_SLOT),
                &kit::made(WATER, 1),
            )
    }

    fn drained(&mut self) {
        if let Some(slot) = self.entity.items.get_mut(WATER_SLOT) {
            consume_one(self.game, slot);
        }
        if let Some(slot) = self.entity.items.get_mut(ELECTROLYZED_SLOT) {
            add_to(self.game, slot, &kit::made(ELECTROLYZED, 1));
        }
    }

    fn powered(&mut self) {
        if let Some(slot) = self.entity.items.get_mut(ELECTROLYZED_SLOT) {
            consume_one(self.game, slot);
        }
        if let Some(slot) = self.entity.items.get_mut(WATER_SLOT) {
            add_to(self.game, slot, &kit::made(WATER, 1));
        }
    }
}

/// `TileEntityElectrolyzer#g`. Its EU is its own buffer, which takes nothing from the net.
fn tick_electrolyzer(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Electrolyzer>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    // The Java has no net intake: no room, and nothing offered is an explosion.
    buffer.capacity = buffer.energy;
    buffer.max_in = i32::MAX;
    buffer.over = 0;
    let mut work = ElectrolyzerSlots {
        game,
        entity,
        pos,
        found: None,
    };
    let done = state.tick(&mut buffer, &mut work);
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    let gauges = vec![Electrolyzer::progress_scaled(&buffer)];
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = gauges;
}

/// The two blocks of this file.
#[derive(Clone, Copy)]
enum Matter {
    Fabricator,
    Electrolyzer,
}

struct MatterBlock(Matter);

#[mod_api::horizon_part]
impl BlockPart for MatterBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for MatterBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        match self.0 {
            Matter::Fabricator => kit::ticked(host, event, tick_fabricator),
            Matter::Electrolyzer => kit::ticked(host, event, tick_electrolyzer),
        }
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = matches!(self.0, Matter::Fabricator);
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        kit::hum(
            host,
            event.pos,
            active,
            "generators.mass_fabricator.mass_fab_loop",
        );
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let output = match self.0 {
            Matter::Fabricator => event.slot as usize == OUTPUT_SLOT,
            Matter::Electrolyzer => false,
        };
        output.then_some(false)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Matter::Fabricator => kit::screen(&[[114.0, 54.0], [114.0, 18.0]]),
            Matter::Electrolyzer => kit::screen(&[[53.0, 35.0], [112.0, 35.0]]),
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        match self.0 {
            Matter::Fabricator => {
                let (percent, scrap) = (at(0), at(1));
                let mut page = Page::new(
                    event.draw,
                    event.origin,
                    "inrustrialcraft_2:gui/gui_matter",
                    kit::SIZE,
                );
                page.text("Progress", [16.0, 20.0], LABEL);
                page.text(&format!("{percent}%"), [16.0, 28.0], LABEL);
                if scrap > 0 {
                    page.text("Amplifier", [16.0, 44.0], LABEL);
                    page.text(&scrap.to_string(), [16.0, 56.0], LABEL);
                }
                kit::labels(&mut page, "Mass Fabricator");
            }
            Matter::Electrolyzer => {
                let progress = at(0);
                let mut page = Page::new(
                    event.draw,
                    event.origin,
                    "inrustrialcraft_2:gui/gui_electrolyzer",
                    kit::SIZE,
                );
                if progress > 0 {
                    page.part([79.0, 34.0], [176.0, 14.0], [progress as f32 + 1.0, 16.0]);
                }
                kit::labels(&mut page, "Electrolyzer");
            }
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [
        ("mass_fabricator", Matter::Fabricator),
        ("electrolyzer", Matter::Electrolyzer),
    ] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MatterBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, eu::everywhere);
        match kind {
            Matter::Fabricator => kit::container(
                r,
                name,
                FABRICATOR_SLOTS,
                [&[AMPLIFIER_SLOT], &[OUTPUT_SLOT], &[OUTPUT_SLOT]],
            ),
            Matter::Electrolyzer => kit::container(
                r,
                name,
                ELECTROLYZER_SLOTS,
                [&[ELECTROLYZED_SLOT], &[WATER_SLOT], &[WATER_SLOT]],
            ),
        }
    }
}
