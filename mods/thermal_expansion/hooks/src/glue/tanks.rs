//! The five portable tanks on the engine. Each keeps its fluid in the block entity's own tank and its
//! mode (`output`, the block state: 1 pushes the fluid down) in the block state. A wrench toggles the
//! mode; buckets and fluid containers fill and drain. A broken tank keeps its fluid as an item.

use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::materials::is_wrench;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::model_box::block_box;
use rekkit_hooks::page::fluid_sprite;
use rekkit_hooks::{Entity, Game, bridge, game, machine};
use std::collections::HashMap;

/// The tank blocks, by name, and their capacity in mB (`TileTank` 30). The creative tank holds 1000 mB.
const TANKS: [(&str, u32); 5] = [
    ("tank_creative", 1_000),
    ("tank_basic", 8_000),
    ("tank_hardened", 32_000),
    ("tank_reinforced", 128_000),
    ("tank_resonant", 512_000),
];
const CREATIVE: &str = "tank_creative";
/// `TileTank.transferFluid`: the most pushed down per tick, in mB; the creative tank pushes 64000.
const PUSH: u32 = 1_000;
const CREATIVE_PUSH: u32 = 64_000;
/// The block state for the mode: "true" pushes the fluid down.
const OUTPUT: &str = "output";
/// The fluid the clients draw, as a JSON (fluid id, stage 0..=99).
const SHOWN: &str = "liquid";
/// The entries of an item's `minecraft:custom_data` that hold a broken tank's fluid.
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";

/// One tank block, of one tier.
#[derive(Clone, Copy)]
pub struct TankBlock {
    name: &'static str,
    capacity: u32,
}

impl TankBlock {
    fn item_id(&self) -> String {
        format!("thermal_expansion:{}", self.name)
    }
}

/// The fluid and mB in the tank's own storage, the creative tank's always full of its fluid.
fn read(nbt: &Compound, capacity: u32) -> (Option<String>, u32) {
    let tank = machine::tank(nbt, 0, capacity);
    (tank.fluid_id().map(str::to_string), tank.amount_mb())
}

/// Writes the fluid and mB into the tank's own storage.
fn write(nbt: &mut Compound, fluid: Option<&str>, mb: u32, capacity: u32) {
    let mut tank = FluidTank::new(capacity);
    if let (Some(fluid), 1..) = (fluid, mb) {
        tank.contents = Some(FluidStack::new(fluid, mb));
    }
    machine::set_tanks(nbt, &[&tank]);
}

/// The clients' picture: the fluid and its level in 0..=99 of the tank's capacity.
fn shown(fluid: Option<&str>, mb: u32, capacity: u32) -> Option<String> {
    let fluid = fluid.filter(|_| mb > 0)?;
    let stage = mb.min(capacity) * 99 / capacity;
    ::serde_json::to_string(&(fluid, stage)).ok()
}

/// One server tick of a tank, on its own block entity. In mode 1 it pushes its fluid into the block
/// below; the creative tank keeps its fluid full and pushes without losing any.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, name: &str, capacity: u32) {
    let creative = name == CREATIVE;
    let output = game.native_block_property(pos, OUTPUT).as_deref() == Some("true");
    let (fluid, mut mb) = read(&entity.nbt, capacity);
    if creative && fluid.is_some() {
        mb = capacity;
    }
    if output
        && let Some(held) = fluid.as_deref()
        && mb > 0
    {
        let below = [pos[0], pos[1] - 1, pos[2]];
        let rate = if creative { CREATIVE_PUSH } else { PUSH };
        let took = game.fill_fluid(below, game::face(Side::Up), held, mb.min(rate), true);
        if !creative {
            mb -= took;
        }
    }
    let fluid = fluid.filter(|_| mb > 0);
    let picture = shown(fluid.as_deref(), mb, capacity);
    write(&mut entity.nbt, fluid.as_deref(), mb, capacity);
    let old = entity.nbt.get(&SHOWN.into()).and_then(|tag| match tag {
        Tag::String(text) => Some(text.to_string_lossy()),
        _ => None,
    });
    if old != picture {
        match picture {
            Some(text) => entity
                .nbt
                .insert(SHOWN.into(), Tag::String(text.as_str().into())),
            None => entity.nbt.remove(&SHOWN.into()),
        };
        game.sync(pos);
    }
}

#[mod_api::horizon_part]
impl BlockPart for TankBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let data = bridge::custom_data(stack);
        let (Some(fluid), Some(mb)) = (data.get(FLUID), data.get(AMOUNT)) else {
            return;
        };
        let Ok(mb) = mb.parse::<u32>() else {
            return;
        };
        let (fluid, capacity) = (fluid.clone(), self.capacity);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                write(&mut entity.nbt, Some(&fluid), mb.min(capacity), capacity);
            });
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        if is_wrench(&id) {
            let pos = event.click.pos;
            let on = game.native_block_property(pos, OUTPUT).as_deref() == Some("true");
            game.native_set_block_property(pos, OUTPUT, if on { "false" } else { "true" });
            return Some(InteractionResult::Success);
        }
        drop(game);
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL
            .into_iter()
            .find(|d| d.normal() == event.click.hit.face);
        fluid_util::interact_with_fluid_handler(
            host,
            player,
            event.click.hand,
            level,
            event.click.pos,
            side,
        )
        .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TankBlock {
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
        tick(&mut game, event.pos, &mut entity, self.name, self.capacity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    /// `ItemBlockTank`: the fluid goes into the item's `custom_data`; the block's loot table is empty.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let (fluid, mb) = read(&event.entity.nbt, self.capacity);
        let id = self.item_id();
        let Some(key) = game::known_key(&id) else {
            return;
        };
        let item = game::Stack {
            item: id,
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(mut stack) = game::build(key, &item) else {
            return;
        };
        if let (Some(fluid), 1..) = (fluid, mb) {
            let entries = HashMap::from([
                (FLUID.to_string(), fluid),
                (AMOUNT.to_string(), mb.to_string()),
            ]);
            bridge::set_custom_data(&mut stack, &entries, None);
        }
        event.drops.push(stack);
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(shown) = event.entity.nbt.get(&SHOWN.into()) {
            sent.insert(SHOWN.into(), shown.clone());
        }
        Some(sent)
    }

    /// `RenderTank`: the fluid inside the frame, its height the stage the server wrote.
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::String(text)) = event.entity.nbt.get(&SHOWN.into()) else {
            return;
        };
        let Ok((fluid, stage)) = ::serde_json::from_str::<(String, u32)>(&text.to_string_lossy())
        else {
            return;
        };
        let (sprite, tint) = fluid_sprite(&fluid);
        let high = [0.865, stage as f32 / 100.0, 0.865];
        for (corners, uv) in block_box([0.135, 0.0, 0.135], high) {
            event
                .draw
                .quad(&sprite, corners, uv, tint.unwrap_or(0x00FF_FFFF));
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, capacity) in TANKS {
        let part = TankBlock { name, capacity };
        let id = part.item_id();
        let key = r.item_key(&id);
        game::remember(&id, key);
        let block = r.block_key(&id);
        let mut own = ModFluidTanks::default();
        own.tanks = vec![capacity as i32];
        own.inputs = vec![0];
        own.outputs = vec![0];
        own.faces = std::array::from_fn(|_| vec![0]);
        r.block_fluids(&block, own);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, part) {
            log::error!("thermal_expansion:{name}: {error:?}");
        }
    }
}
