//! What keeps energy and changes its packets: BatBox, MFE and MFSU (`TileEntityElectricBlock`) and
//! the transformers (`TileEntityTransformer`).

use super::{eu, kit, net};
use ic2::Direction;
use ic2::energy::storage::{self, Storage, fuel_value};
use ic2::energy::transformer::{self, Transformer};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};

const STORAGES: [(&str, storage::Kind); 3] = [
    ("batbox", storage::Kind::BatBox),
    ("mfe", storage::Kind::Mfe),
    ("mfsu", storage::Kind::Mfsu),
];
const TRANSFORMERS: [(&str, transformer::Kind); 3] = [
    ("lv_transformer", transformer::Kind::Lv),
    ("mv_transformer", transformer::Kind::Mv),
    ("hv_transformer", transformer::Kind::Hv),
];
const CHARGE: usize = 0;
const DISCHARGE: usize = 1;
/// The menu carries 16 bits a number, so the energy goes in two.
const HALF: i32 = 10_000;

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in STORAGES {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, StorageBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, |game, pos, side| side != kit::facing(game, pos));
        kit::container(r, name, 2, [&[DISCHARGE], &[CHARGE], &[DISCHARGE]]);
    }
    for (name, kind) in TRANSFORMERS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, TransformerBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, |game, pos, side| {
            transformer_at(game, pos).accepts(kit::facing(game, pos), side)
        });
    }
}

pub fn takes(slot: usize, id: &str) -> bool {
    match slot {
        CHARGE => kit::is_electric(id),
        _ => kit::is_battery(id),
    }
}

/// Which sides a transformer takes energy by hangs on its redstone alone.
fn transformer_at(game: &Game, pos: [i32; 3]) -> Transformer {
    Transformer {
        powered: game.native_neighbor_signal(pos) > 0,
        ..Transformer::default()
    }
}

struct StorageBlock(storage::Kind);

#[mod_api::horizon_part]
impl BlockPart for StorageBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(kit::toward_player(level, event))
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, "active") == Some("true") {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for StorageBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // EnergyNet.addTileEntity rediscovers the paths of sources when a sink appears; a cached path would miss it.
        net::changed();
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            store(game, pos, entity, self.0)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(kit::screen(&[[56.0, 17.0], [56.0, 53.0]]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let energy = at(0) * HALF + at(1);
        let capacity = self.0.capacity();
        let texture = "inrustrialcraft_2:gui/gui_electric_block";
        let mut page = Page::new(event.draw, event.origin, texture, kit::SIZE);
        if energy > 0 {
            let full = kit::scaled(energy, capacity, 24) as f32 + 1.0;
            page.part([79.0, 34.0], [176.0, 14.0], [full, 16.0]);
        }
        let title = match self.0 {
            storage::Kind::BatBox => "BatBox",
            storage::Kind::Mfe => "MFE",
            storage::Kind::Mfsu => "MFSU",
        };
        page.text("Power Level:", [79.0, 25.0], LABEL);
        page.text(&format!(" {}", energy.min(capacity)), [110.0, 35.0], LABEL);
        page.text(&format!("/{capacity}"), [110.0, 45.0], LABEL);
        let output = format!("Out: {} EU/t", self.0.output());
        page.text(&output, [85.0, 60.0], LABEL);
        page.button([152.0, 4.0, 20.0, 20.0], "");
        page.sprite(
            "minecraft:item/redstone",
            [0.0, 0.0, 16.0, 16.0],
            [154.0, 6.0],
            None,
        );
        kit::labels(&mut page, title);
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let [x, y] = event.at;
        let on_button = (152.0..172.0).contains(&x) && (4.0..24.0).contains(&y);
        on_button.then_some(0)
    }

    /// `onNetworkEvent`: the next redstone behaviour.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id != 0 {
            return;
        }
        let mut state: Storage = machine::load(&event.entity.nbt).unwrap_or_default();
        state.mode = state.mode.next();
        machine::store(&mut event.entity.nbt, &state);
        let player = event.context.player;
        if let Some(game) = Game::new(host) {
            let mut game = game.with_player(player, None);
            game.native_chat(state.mode.text());
        }
    }
}

/// `TileEntityElectricBlock#g`.
fn store(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: storage::Kind) {
    let mut state = machine::load::<Storage>(&entity.nbt).unwrap_or_default();
    state.energy = eu::load(&entity.nbt).energy;
    if let Some(slot) = entity.items.get_mut(CHARGE) {
        state.energy -= kit::charge(game, slot, state.energy, kind.tier());
    }
    let room = kind.capacity() - state.energy;
    if room > 0
        && let Some(slot) = entity.items.get_mut(DISCHARGE)
    {
        let single = |id: &str| fuel_value(id).filter(|&value| value <= room);
        state.energy += kit::discharge(game, slot, room, kind.tier(), single);
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    if state.may_emit(kind, powered) {
        let side = kit::facing(game, pos);
        let left = net::emit(game, pos, &[side], kind.output());
        state.sent(kind.output() - left);
    }
    if state.update_redstone(kind) {
        kit::set_active(game, pos, state.emits_redstone);
        game.native_update_signal_neighbors(pos);
    }
    eu::store(&mut entity.nbt, &state.buffer(kind));
    machine::store(&mut entity.nbt, &state);
    let energy = state.energy.max(0);
    entity.data = vec![energy / HALF, energy % HALF];
}

struct TransformerBlock(transformer::Kind);

#[mod_api::horizon_part]
impl BlockPart for TransformerBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(kit::toward_player(level, event))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TransformerBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // EnergyNet.addTileEntity rediscovers the paths of sources when a sink appears; a cached path would miss it.
        net::changed();
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            transform(game, pos, entity, self.0);
        });
    }
}

/// `TileEntityTransformer#g`.
fn transform(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: transformer::Kind) {
    let before = machine::load::<Transformer>(&entity.nbt).unwrap_or_default();
    let mut state = Transformer {
        energy: eu::load(&entity.nbt).energy,
        ..transformer_at(game, pos)
    };
    if state.powered != before.powered {
        net::changed();
    }
    let facing = kit::facing(game, pos);
    let sides: Vec<_> = Direction::ALL
        .into_iter()
        .filter(|&side| state.emits(facing, side))
        .collect();
    let (packet, most) = state.packets(kind);
    for _ in 0..most {
        if !state.may_emit(kind) {
            break;
        }
        let left = net::emit(game, pos, &sides, packet);
        state.sent(packet - left);
        if left == packet {
            break;
        }
    }
    eu::store(&mut entity.nbt, &state.buffer(kind));
    machine::store(&mut entity.nbt, &state);
}
